//! Authenticated JSON API used by the web app. Every route except `/api/health` requires a valid
//! Firebase ID token.

use crate::{db::Db, mailer, util};
use emailsnap_core::{addr, codes, jwt, pattern};
use serde::Deserialize;
use serde_json::json;
use worker::*;

const MAX_SENDERS: usize = 5;
const CODE_TTL: i64 = 600;
const CODE_COOLDOWN: i64 = 60;
const MAX_ATTEMPTS: i64 = 5;
const MAX_CODES_PER_DAY: i64 = 10;
const MAX_BODY: usize = 4096;

fn var(env: &Env, k: &str) -> Result<String> {
    Ok(env.var(k)?.to_string())
}

pub async fn handle(mut req: Request, env: Env) -> Result<Response> {
    let url = req.url()?;
    let path = url.path().to_string();
    if !path.starts_with("/api/") {
        return util::error(404, "not found");
    }
    if path == "/api/health" {
        return util::json(200, &json!({ "ok": true }));
    }

    let method = req.method();
    // Browsers attach Origin on cross-site writes; refuse anything not from our own host.
    if method != Method::Get {
        if let Some(origin) = req.headers().get("Origin")? {
            let own = format!("{}://{}", url.scheme(), url.host_str().unwrap_or(""));
            let own_port = url.port().map(|p| format!("{own}:{p}"));
            if origin != own && Some(&origin) != own_port.as_ref() {
                return util::error(403, "cross-origin request refused");
            }
        }
    }

    let ip = req
        .headers()
        .get("CF-Connecting-IP")?
        .unwrap_or_else(|| "unknown".into());
    if let Ok(limiter) = env.rate_limiter("API_LIMITER") {
        if !limiter.limit(format!("ip:{ip}")).await?.success {
            return util::error(429, "too many requests");
        }
    }

    let Some(token) = req
        .headers()
        .get("Authorization")?
        .and_then(|h| h.strip_prefix("Bearer ").map(|t| t.trim().to_string()))
    else {
        return util::error(401, "missing bearer token");
    };
    let project = var(&env, "FIREBASE_PROJECT_ID")?;
    let claims = match verify_token(&token, &project).await {
        Ok(c) => c,
        Err(_) => return util::error(401, "invalid token"),
    };
    let uid = claims.uid.clone();
    if let Ok(limiter) = env.rate_limiter("API_LIMITER") {
        if !limiter.limit(format!("uid:{uid}")).await?.success {
            return util::error(429, "too many requests");
        }
    }

    let db = Db::new(&env)?;
    let now = util::now_secs();
    db.ensure_user(&uid, now, pattern::DEFAULT_PATTERN).await?;

    let inbox = var(&env, "INBOX_ADDRESS")?;
    match (method, path.as_str()) {
        (Method::Get, "/api/me") => {
            let st = db.settings(&uid).await?;
            let (pat, inc) = st
                .map(|s| (s.pattern, s.include_summary))
                .unwrap_or((pattern::DEFAULT_PATTERN.into(), true));
            let senders: Vec<String> = db
                .senders(&uid)
                .await?
                .into_iter()
                .map(|r| r.email)
                .collect();
            let limit = util::monthly_limit(&env);
            let used = db.usage(&uid, &util::month_key()).await?.min(limit);
            util::json(
                200,
                &json!({ "uid": uid, "email": claims.email, "inbox_address": inbox, "usage": { "used": used, "limit": limit }, "pattern": pat, "include_summary": inc, "senders": senders, "default_pattern": pattern::DEFAULT_PATTERN }),
            )
        }
        (Method::Delete, "/api/me") => {
            db.delete_user(&uid).await?;
            util::json(200, &json!({ "deleted": true }))
        }
        (Method::Put, "/api/settings") => {
            #[derive(Deserialize)]
            struct Body {
                pattern: String,
                include_summary: bool,
            }
            let Some(b) = read_json::<Body>(&mut req).await else {
                return util::error(400, "invalid body");
            };
            let pat = match pattern::validate_pattern(&b.pattern) {
                Ok(p) => p,
                Err(e) => return util::error(400, e),
            };
            db.put_settings(&uid, &pat, b.include_summary, now).await?;
            util::json(
                200,
                &json!({ "pattern": pat, "include_summary": b.include_summary }),
            )
        }
        (Method::Post, "/api/senders") => {
            #[derive(Deserialize)]
            struct Body {
                email: String,
            }
            let Some(b) = read_json::<Body>(&mut req).await else {
                return util::error(400, "invalid body");
            };
            let Some(email) = addr::normalize(&b.email) else {
                return util::error(400, "invalid email address");
            };
            if addr::is_automated_address(&email) || email == inbox.to_lowercase() {
                return util::error(400, "this address cannot be used");
            }
            if db.senders(&uid).await?.len() >= MAX_SENDERS {
                return util::error(409, "sender limit reached");
            }
            match db.sender_owner(&email).await? {
                Some(owner) if owner == uid => return util::error(409, "already verified"),
                // Do not reveal that another account owns the address.
                Some(_) => return util::json(200, &json!({ "sent": true })),
                None => {}
            }
            db.purge_codes(now).await?;
            if let Some(c) = db.code(&uid, &email).await? {
                if now - c.created_at < CODE_COOLDOWN {
                    return util::error(429, "please wait a minute before requesting another code");
                }
            }
            if db
                .bump_usage(&uid, &format!("code:{}", util::day_key()))
                .await?
                > MAX_CODES_PER_DAY
            {
                return util::error(429, "daily verification limit reached");
            }
            let key = var_secret(&env, "CODE_HMAC_KEY")?;
            let code = codes::code_from_random(util::random_bytes::<4>()?);
            let hash = codes::hash_code(key.as_bytes(), &uid, &email, &code);
            db.put_code(&uid, &email, &hash, now, CODE_TTL).await?;
            mailer::send(
                &env,
                mailer::Outgoing {
                    from_name: "EmailSnap".into(),
                    from_addr: var(&env, "NOREPLY_ADDRESS")?,
                    to: email,
                    subject: "Your EmailSnap verification code".into(),
                    text: format!("Your EmailSnap verification code is {code}.\n\nIt expires in 10 minutes. If you did not request it, ignore this message."),
                    html: format!("<p>Your EmailSnap verification code is <b>{code}</b>.</p><p>It expires in 10 minutes. If you did not request it, ignore this message.</p>"),
                    in_reply_to: None,
                    attachments: vec![],
                },
            )
            .await?;
            util::json(200, &json!({ "sent": true }))
        }
        (Method::Post, "/api/senders/verify") => {
            #[derive(Deserialize)]
            struct Body {
                email: String,
                code: String,
            }
            let Some(b) = read_json::<Body>(&mut req).await else {
                return util::error(400, "invalid body");
            };
            let Some(email) = addr::normalize(&b.email) else {
                return util::error(400, "invalid email address");
            };
            let code = b.code.trim().to_string();
            if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
                return util::error(400, "invalid code");
            }
            let Some(row) = db.code(&uid, &email).await? else {
                return util::error(400, "invalid or expired code");
            };
            if row.expires_at < now || row.attempts >= MAX_ATTEMPTS {
                return util::error(400, "invalid or expired code");
            }
            let key = var_secret(&env, "CODE_HMAC_KEY")?;
            if !codes::verify_code(key.as_bytes(), &uid, &email, &code, &row.code_hash) {
                db.bump_attempts(&uid, &email).await?;
                return util::error(400, "invalid or expired code");
            }
            if db.confirm_sender(&uid, &email, now).await.is_err() {
                return util::error(409, "this address could not be added");
            }
            util::json(200, &json!({ "verified": true, "email": email }))
        }
        (Method::Delete, p) if p.starts_with("/api/senders/") => {
            let raw = p.trim_start_matches("/api/senders/");
            let decoded = js_sys::decode_uri_component(raw)
                .ok()
                .and_then(|s| s.as_string())
                .unwrap_or_default();
            let Some(email) = addr::normalize(&decoded) else {
                return util::error(400, "invalid email address");
            };
            db.delete_sender(&uid, &email).await?;
            util::json(200, &json!({ "deleted": true }))
        }
        _ => util::error(404, "not found"),
    }
}

fn var_secret(env: &Env, k: &str) -> Result<String> {
    Ok(env.secret(k)?.to_string())
}

async fn read_json<T: serde::de::DeserializeOwned>(req: &mut Request) -> Option<T> {
    let text = req.text().await.ok()?;
    if text.len() > MAX_BODY {
        return None;
    }
    serde_json::from_str(&text).ok()
}

/// Fetch Google's signing keys (cached for an hour) and verify the token; refetch once if the key id
/// is unknown (key rotation).
async fn verify_token(token: &str, project: &str) -> std::result::Result<jwt::Claims, ()> {
    let now = util::now_secs();
    for force in [false, true] {
        let jwks = jwks(force).await.map_err(|_| ())?;
        match jwt::verify(token, &jwks, project, now) {
            Ok(c) => return Ok(c),
            Err(jwt::AuthError::UnknownKey) if !force => continue,
            Err(_) => return Err(()),
        }
    }
    Err(())
}

async fn jwks(force: bool) -> Result<String> {
    let cache = Cache::default();
    if !force {
        if let Some(mut r) = cache.get(jwt::JWKS_URL, false).await? {
            return r.text().await;
        }
    }
    let mut r = Fetch::Url(jwt::JWKS_URL.parse()?).send().await?;
    let body = r.text().await?;
    if r.status_code() != 200 {
        return Err(Error::RustError("jwks fetch failed".into()));
    }
    let mut resp = Response::ok(body.clone())?;
    resp.headers_mut()
        .set("Cache-Control", "public, max-age=3600")?;
    cache.put(jwt::JWKS_URL, resp).await?;
    Ok(body)
}
