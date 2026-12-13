//! Inbound email pipeline. Everything happens in memory inside one invocation; nothing derived from
//! the message (subject, body, attachments, OCR text, summary) is stored anywhere.

use crate::{ai, db::Db, mailer, util};
use emailsnap_core::{
    addr, gate, inject, pattern, prompts,
    sanitize::{clean_summary, html_escape},
};
use mail_parser::{MessageParser, MimeHeaders};
use std::collections::HashSet;
use worker::*;

const MAX_ATTACHMENTS: usize = 5;
const MAX_TOTAL_ATTACHMENT_BYTES: usize = 12 * 1024 * 1024;
const MAX_OCR_IMAGE_BYTES: usize = 4 * 1024 * 1024;
const MAX_OCR_CHARS: usize = 20_000;
const MIN_PDF_TEXT_CHARS: usize = 30;
const AUTHSERV: &str = "mx.cloudflare.net";

struct Doc {
    name: String,
    mime: &'static str,
    ext: &'static str,
    bytes: Vec<u8>,
    text: String,
}

enum Skipped {
    Rejected(usize, &'static str),
}

pub async fn handle(message: ForwardableEmailMessage, env: Env) -> Result<()> {
    let max_bytes = env
        .var("MAX_EMAIL_BYTES")
        .ok()
        .and_then(|v| v.to_string().parse::<f64>().ok())
        .unwrap_or(15.0 * 1024.0 * 1024.0);
    if message.raw_size() > max_bytes {
        message.set_reject("Message too large");
        return Ok(());
    }
    match process(&message, &env).await {
        Ok(()) => Ok(()),
        Err(e) => {
            // Never log content; the error text from our own layers carries none.
            util::log_meta("process_error", &e.to_string());
            message.set_reject("Temporary processing error, please retry later");
            Ok(())
        }
    }
}

async fn process(message: &ForwardableEmailMessage, env: &Env) -> Result<()> {
    let raw = message.raw_bytes().await?;

    // 1. Authenticate the sender with Cloudflare's own (first) Authentication-Results field.
    let verdict = addr::first_auth_results(&raw).map(|v| addr::parse_auth_results(&v, AUTHSERV));
    if !verdict.map(|v| v.sender_authenticated()).unwrap_or(false) {
        message.set_reject("Sender authentication failed (DMARC)");
        return Ok(());
    }

    let Some(parsed) = MessageParser::default().parse(&raw) else {
        message.set_reject("Unreadable message");
        return Ok(());
    };

    // 2. Match the DMARC-aligned From address to a verified sender.
    let from = parsed
        .from()
        .and_then(|a| a.first())
        .and_then(|a| a.address())
        .and_then(addr::normalize);
    let Some(from) = from else {
        message.set_reject("Invalid sender");
        return Ok(());
    };
    let db = Db::new(env)?;
    let Some(uid) = db.sender_owner(&from).await? else {
        message.set_reject("Unknown sender. Register and verify this address in EmailSnap first.");
        return Ok(());
    };

    // 3. Loop and abuse guards. Silent drop for automated mail.
    let low = |name: &'static str| {
        parsed
            .header_raw(name)
            .map(|v| v.trim().to_ascii_lowercase())
    };
    if addr::is_automated_address(&from)
        || addr::is_auto_generated(
            low("Auto-Submitted").as_deref(),
            low("Precedence").as_deref(),
            parsed.header_raw("List-Id").is_some(),
        )
    {
        return Ok(());
    }
    let limit = util::monthly_limit(env);
    if db.bump_usage(&uid, &util::month_key()).await? > limit {
        message.set_reject(
            "Free plan limit reached (10 emails per month). Please try again next month.",
        );
        return Ok(());
    }
    let settings = db.settings(&uid).await?;
    let (pat, include_summary) = settings
        .map(|s| (s.pattern, s.include_summary))
        .unwrap_or((pattern::DEFAULT_PATTERN.into(), true));

    let inbox = env.var("INBOX_ADDRESS")?.to_string();
    let reply_to_id = parsed.message_id().and_then(mailer::safe_message_id);
    let subject = {
        let s = util::header_safe(parsed.subject().unwrap_or(""), 120);
        if s.is_empty() {
            "your documents".to_string()
        } else {
            s
        }
    };
    let reply = |text: String, html: String, attachments: Vec<(String, String, Vec<u8>)>| {
        mailer::Outgoing {
            from_name: "EmailSnap".into(),
            from_addr: inbox.clone(),
            to: from.clone(),
            subject: format!("Re: {subject}"),
            text,
            html,
            in_reply_to: reply_to_id.clone(),
            attachments,
        }
    };

    // 4. Collect attachments through the allowlist gate.
    let limits = gate::Limits::default();
    let mut docs: Vec<Doc> = Vec::new();
    let mut skipped: Vec<Skipped> = Vec::new();
    let mut total = 0usize;
    let mut seen = 0usize;
    for part in parsed.attachments() {
        let is_inline_asset = part.content_id().is_some()
            && part
                .content_disposition()
                .map(|d| d.is_inline())
                .unwrap_or(false);
        if is_inline_asset || part.is_message() {
            continue;
        }
        seen += 1;
        if seen > MAX_ATTACHMENTS {
            skipped.push(Skipped::Rejected(
                seen,
                "only the first 5 attachments are processed",
            ));
            continue;
        }
        let bytes = part.contents();
        total += bytes.len();
        if total > MAX_TOTAL_ATTACHMENT_BYTES {
            skipped.push(Skipped::Rejected(
                seen,
                "the total size of attachments is too large",
            ));
            continue;
        }
        let declared = part.content_type().map(|c| match c.subtype() {
            Some(sub) => format!("{}/{}", c.ctype(), sub),
            None => c.ctype().to_string(),
        });
        match gate::check(bytes, declared.as_deref(), &limits) {
            Ok(kind) => docs.push(Doc {
                name: String::new(),
                mime: kind.mime(),
                ext: kind.ext(),
                bytes: bytes.to_vec(),
                text: String::new(),
            }),
            Err(r) => {
                // Fixed reason tag only (never file content), so rejections can be diagnosed.
                util::log_meta("attachment_rejected", &format!("{r:?}"));
                skipped.push(Skipped::Rejected(seen, r.user_message()));
            }
        }
    }

    if docs.is_empty() {
        let (t, h) = render_body(&[], &skipped, None, skipped.is_empty());
        mailer::send(env, reply(t, h, vec![])).await?;
        return Ok(());
    }

    // 5. Extract text (PDF text layer, else OCR through Workers AI vision).
    let models = ai::Models::from_env(env);
    for d in docs.iter_mut() {
        d.text = extract_text(env, &models, d).await;
    }

    // 6. Injection screening: deterministic heuristics, then a model classifier. Fail closed.
    let body_text: String = parsed
        .body_text(0)
        .map(|b| b.to_string())
        .unwrap_or_default();
    let texts: Vec<String> = docs.iter().map(|d| d.text.clone()).collect();
    let mut flagged =
        inject::scan(&body_text).flagged || texts.iter().any(|t| inject::scan(t).flagged);
    let boundary = prompts::boundary(util::random_bytes::<8>()?);
    if !flagged {
        let verdict = ai::chat(
            env,
            &models.text,
            prompts::CLASSIFIER_SYSTEM,
            &prompts::classifier_input(&boundary, &body_text, &texts),
            8,
        )
        .await;
        flagged = !matches!(verdict, Ok(ref a) if prompts::parse_classifier(a));
    }
    if flagged {
        let msg = "Your email was not processed because its content looked like an attempt to manipulate the AI assistant. Nothing was stored.";
        mailer::send(
            env,
            reply(msg.into(), format!("<p>{}</p>", html_escape(msg)), vec![]),
        )
        .await?;
        return Ok(());
    }

    // 7. Analysis: filename suggestions + summary. Output is parsed strictly, then sanitized.
    let user = prompts::analysis_input(&boundary, &pat, include_summary, &body_text, &texts);
    let analysis = ai::chat(env, &models.text, prompts::ANALYSIS_SYSTEM, &user, 700)
        .await
        .ok()
        .and_then(|a| prompts::parse_analysis(&a, docs.len()));

    let today = util::today();
    let mut used = HashSet::new();
    let mut attachments = Vec::new();
    let mut names = Vec::new();
    for (i, d) in docs.iter_mut().enumerate() {
        let sugg = analysis
            .as_ref()
            .and_then(|a| a.files.iter().find(|f| f.index == i));
        let stem_src = sugg
            .map(|f| f.stem.clone())
            .unwrap_or_else(|| pattern::fallback_stem(&pat));
        let doc_date = sugg
            .and_then(|f| f.document_date.as_deref())
            .and_then(pattern::Date::parse_iso);
        let stem = pattern::render_stem(&stem_src, doc_date, today);
        d.name = pattern::final_filename(&stem, d.ext, &mut used);
        names.push(d.name.clone());
        attachments.push((
            d.name.clone(),
            d.mime.to_string(),
            std::mem::take(&mut d.bytes),
        ));
    }
    let summary = if include_summary {
        analysis
            .as_ref()
            .map(|a| clean_summary(&a.summary, 1500))
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    let (t, h) = render_body(&names, &skipped, summary.as_deref(), false);
    mailer::send(env, reply(t, h, attachments)).await?;
    Ok(())
}

async fn extract_text(env: &Env, models: &ai::Models, d: &Doc) -> String {
    let mut text = String::new();
    if d.mime == "application/pdf" {
        text = gate::pdf_text(&d.bytes, MAX_OCR_CHARS).unwrap_or_default();
        if text.trim().chars().count() < MIN_PDF_TEXT_CHARS {
            text.clear();
            for img in gate::pdf_jpeg_images(&d.bytes, 3, MAX_OCR_IMAGE_BYTES) {
                if let Ok(t) = ai::ocr_image(env, &models.vision, &img, "image/jpeg").await {
                    text.push_str(&t);
                    text.push('\n');
                }
            }
        }
    } else if d.bytes.len() <= MAX_OCR_IMAGE_BYTES {
        text = ai::ocr_image(env, &models.vision, &d.bytes, d.mime)
            .await
            .unwrap_or_default();
    }
    text.chars().take(MAX_OCR_CHARS).collect()
}

fn render_body(
    names: &[String],
    skipped: &[Skipped],
    summary: Option<&str>,
    nothing_found: bool,
) -> (String, String) {
    let mut t = String::new();
    let mut h = String::new();
    if names.is_empty() {
        let m = if nothing_found {
            "No attachment was found in your email. Attach a PDF, PNG, JPEG, WebP or TIFF file and send it again."
        } else {
            "None of the attachments in your email could be processed."
        };
        t.push_str(m);
        t.push('\n');
        h.push_str(&format!("<p>{}</p>", html_escape(m)));
    } else {
        t.push_str("Your renamed file(s) are attached:\n");
        h.push_str("<p>Your renamed file(s) are attached:</p><ul>");
        for n in names {
            t.push_str(&format!("  - {n}\n"));
            h.push_str(&format!("<li>{}</li>", html_escape(n)));
        }
        h.push_str("</ul>");
    }
    for Skipped::Rejected(i, why) in skipped {
        t.push_str(&format!("\nAttachment {i} was skipped: {why}.\n"));
        h.push_str(&format!(
            "<p>Attachment {i} was skipped: {}.</p>",
            html_escape(why)
        ));
    }
    if let Some(s) = summary {
        t.push_str(&format!("\nSummary\n-------\n{s}\n"));
        h.push_str(&format!(
            "<h3>Summary</h3><p style=\"white-space:pre-wrap\">{}</p>",
            html_escape(s)
        ));
    }
    let foot = "Your email and attachments were processed in memory and have not been stored.";
    t.push_str(&format!("\n--\n{foot}\n"));
    h.push_str(&format!(
        "<hr><p style=\"color:#666;font-size:12px\">{}</p>",
        html_escape(foot)
    ));
    (t, h)
}
