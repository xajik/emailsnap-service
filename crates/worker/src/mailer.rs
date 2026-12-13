//! Outbound mail through the `send_email` binding.

use js_sys::{JsString, Object, Reflect, Uint8Array};
use wasm_bindgen::JsCast;
use worker::*;

pub struct Outgoing {
    pub from_name: String,
    pub from_addr: String,
    pub to: String,
    pub subject: String,
    pub text: String,
    pub html: String,
    pub in_reply_to: Option<String>,
    pub attachments: Vec<(String, String, Vec<u8>)>, // filename, mime, bytes
}

/// A Message-ID is only echoed back into headers when it is a plain `<token>`.
pub fn safe_message_id(id: &str) -> Option<String> {
    let id = id.trim().trim_start_matches('<').trim_end_matches('>');
    if id.is_empty()
        || id.len() > 200
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._%+-@=~$".contains(c))
    {
        return None;
    }
    Some(format!("<{id}>"))
}

pub async fn send(env: &Env, m: Outgoing) -> Result<()> {
    let binding = env.send_email("EMAIL")?;
    let from = EmailAddress::new(&m.from_name, &m.from_addr);
    let b = SendEmailBuilder::new_with_email_address_and_str(&from, &m.to, &m.subject);
    b.set_text(&m.text);
    b.set_html(&m.html);
    if let Some(id) = &m.in_reply_to {
        let headers: Object<JsString> = Object::new().unchecked_into();
        for k in ["In-Reply-To", "References"] {
            Reflect::set(&headers, &k.into(), &id.as_str().into())
                .map_err(|_| Error::RustError("headers".into()))?;
        }
        b.set_headers(&headers);
    }
    if !m.attachments.is_empty() {
        let list: Vec<EmailAttachment> = m
            .attachments
            .iter()
            .map(|(name, mime, bytes)| {
                let arr = Uint8Array::from(bytes.as_slice());
                EmailAttachment::new_attachment_with_typed_array(name, mime, &arr)
            })
            .collect();
        b.set_attachments(&list);
    }
    binding
        .send_with_builder(&b)
        .await
        .map_err(|e| Error::RustError(format!("send failed: {e:?}")))?;
    Ok(())
}
