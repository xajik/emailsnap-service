use emailsnap_core::pattern::Date;
use serde::Serialize;
use wasm_bindgen::JsCast;
use worker::*;

pub fn now_secs() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

pub fn today() -> Date {
    let d = js_sys::Date::new_0();
    Date::new(
        d.get_utc_full_year() as u16,
        d.get_utc_month() as u8 + 1,
        d.get_utc_date() as u8,
    )
    .unwrap_or(Date {
        year: 2026,
        month: 1,
        day: 1,
    })
}

pub fn day_key() -> String {
    let t = today();
    format!("{:04}-{:02}-{:02}", t.year, t.month, t.day)
}

/// Cryptographically secure random bytes from the runtime (`crypto.getRandomValues`).
pub fn random_bytes<const N: usize>() -> Result<[u8; N]> {
    let mut buf = [0u8; N];
    let crypto = js_sys::Reflect::get(&js_sys::global(), &"crypto".into())
        .map_err(|_| Error::RustError("no crypto".into()))?;
    let f = js_sys::Reflect::get(&crypto, &"getRandomValues".into())
        .map_err(|_| Error::RustError("no getRandomValues".into()))?;
    let f: js_sys::Function = f
        .dyn_into()
        .map_err(|_| Error::RustError("getRandomValues not a function".into()))?;
    let arr = js_sys::Uint8Array::new_with_length(N as u32);
    f.call1(&crypto, &arr)
        .map_err(|_| Error::RustError("getRandomValues failed".into()))?;
    arr.copy_to(&mut buf);
    Ok(buf)
}

pub fn secure_headers(mut resp: Response) -> Response {
    let h = resp.headers_mut();
    let _ = h.set("Cache-Control", "no-store");
    let _ = h.set("X-Content-Type-Options", "nosniff");
    let _ = h.set("Referrer-Policy", "no-referrer");
    let _ = h.set(
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    );
    resp
}

pub fn json<T: Serialize>(status: u16, body: &T) -> Result<Response> {
    Ok(secure_headers(
        Response::from_json(body)?.with_status(status),
    ))
}

pub fn error(status: u16, msg: &str) -> Result<Response> {
    json(status, &serde_json::json!({ "error": msg }))
}

/// Strip control and invisible characters and clip, for text placed in headers.
pub fn header_safe(s: &str, max: usize) -> String {
    let (clean, _) = emailsnap_core::sanitize::strip_invisible(s);
    clean
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Metadata-only logging: never pass email content here.
pub fn log_meta(event: &str, detail: &str) {
    console_log!(
        "{}",
        serde_json::json!({ "event": event, "detail": detail })
    );
}

/// Calendar month key (UTC), e.g. `2026-12`, used for the free-plan counter.
pub fn month_key() -> String {
    let t = today();
    format!("{:04}-{:02}", t.year, t.month)
}

/// Free plan: emails processed per calendar month.
pub fn monthly_limit(env: &Env) -> i64 {
    env.var("MONTHLY_LIMIT")
        .ok()
        .and_then(|v| v.to_string().parse::<i64>().ok())
        .unwrap_or(10)
}
