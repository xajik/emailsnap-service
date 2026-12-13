//! One-time verification codes. Only an HMAC of (email, code) is ever stored.

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Derive a 6-digit code from 4 random bytes (rejection-free; bias is negligible for a 10-minute,
/// 5-attempt code).
pub fn code_from_random(bytes: [u8; 4]) -> String {
    format!("{:06}", u32::from_le_bytes(bytes) % 1_000_000)
}

fn mac(secret: &[u8], uid: &str, email: &str, code: &str) -> HmacSha256 {
    let mut m = HmacSha256::new_from_slice(secret).expect("hmac accepts any key length");
    m.update(uid.as_bytes());
    m.update(&[0]);
    m.update(email.as_bytes());
    m.update(&[0]);
    m.update(code.as_bytes());
    m
}

pub fn hash_code(secret: &[u8], uid: &str, email: &str, code: &str) -> String {
    mac(secret, uid, email, code)
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Constant-time verification of a submitted code against a stored hash.
pub fn verify_code(secret: &[u8], uid: &str, email: &str, code: &str, stored_hex: &str) -> bool {
    let Some(stored) = decode_hex(stored_hex) else {
        return false;
    };
    mac(secret, uid, email, code).verify_slice(&stored).is_ok()
}

fn decode_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let h = hash_code(b"k", "uid1", "a@b.com", "123456");
        assert!(verify_code(b"k", "uid1", "a@b.com", "123456", &h));
        assert!(!verify_code(b"k", "uid1", "a@b.com", "123457", &h));
        assert!(!verify_code(b"k", "uid2", "a@b.com", "123456", &h));
        assert!(!verify_code(b"k2", "uid1", "a@b.com", "123456", &h));
        assert!(!verify_code(b"k", "uid1", "a@b.com", "123456", "zz"));
    }

    #[test]
    fn six_digits() {
        assert_eq!(code_from_random([0, 0, 0, 0]), "000000");
        assert_eq!(code_from_random([255; 4]).len(), 6);
    }
}
