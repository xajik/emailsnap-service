//! Workers AI wrappers. Models run inside Cloudflare; prompts and outputs are never logged.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use worker::*;

pub struct Models {
    pub text: String,
    pub vision: String,
}

impl Models {
    pub fn from_env(env: &Env) -> Models {
        let get = |k: &str, d: &str| {
            env.var(k)
                .map(|v| v.to_string())
                .unwrap_or_else(|_| d.to_string())
        };
        Models {
            text: get("MODEL_TEXT", "@cf/meta/llama-3.3-70b-instruct-fp8-fast"),
            vision: get("MODEL_VISION", "@cf/meta/llama-4-scout-17b-16e-instruct"),
        }
    }
}

fn extract(v: &Value) -> Option<String> {
    if let Some(s) = v.get("response").and_then(|r| r.as_str()) {
        return Some(s.to_string());
    }
    if let Some(r) = v.get("response").filter(|r| !r.is_null()) {
        return Some(r.to_string());
    }
    v.pointer("/choices/0/message/content")
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
}

pub async fn chat(
    env: &Env,
    model: &str,
    system: &str,
    user: &str,
    max_tokens: u32,
) -> Result<String> {
    let ai = env.ai("AI")?;
    let input = json!({
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}],
        "max_tokens": max_tokens,
        "temperature": 0,
    });
    let out: Value = ai.run(model, input).await?;
    extract(&out).ok_or_else(|| Error::RustError("empty model response".into()))
}

/// OCR an image with a vision model.
pub async fn ocr_image(env: &Env, model: &str, bytes: &[u8], mime: &str) -> Result<String> {
    let ai = env.ai("AI")?;
    let url = format!("data:{mime};base64,{}", STANDARD.encode(bytes));
    let input = json!({
        "messages": [
            {"role": "system", "content": emailsnap_core::prompts::OCR_SYSTEM},
            {"role": "user", "content": [
                {"type": "text", "text": "Transcribe all text in this image."},
                {"type": "image_url", "image_url": {"url": url}},
            ]},
        ],
        "max_tokens": 2048,
        "temperature": 0,
    });
    let out: Value = ai.run(model, input).await?;
    extract(&out).ok_or_else(|| Error::RustError("empty ocr response".into()))
}
