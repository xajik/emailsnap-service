//! Email address normalisation and authentication-result parsing.

/// Normalise and validate a single mailbox address. Rejects anything that is not a plain
/// `local@domain` (no display names, no lists, no quoting, no control characters).
pub fn normalize(input: &str) -> Option<String> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() || s.len() > 254 {
        return None;
    }
    if s.chars()
        .any(|c| c.is_control() || c.is_whitespace() || "<>,;\"'\\()[]:".contains(c))
    {
        return None;
    }
    let (local, domain) = s.split_once('@')?;
    if local.is_empty() || local.len() > 64 || domain.contains('@') {
        return None;
    }
    if !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return None;
    }
    if !domain
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
    {
        return None;
    }
    if !s.is_ascii() {
        return None;
    }
    Some(s)
}

/// True when the address looks like an automated / non-human mailbox we must never reply to.
pub fn is_automated_address(addr: &str) -> bool {
    let local = addr.split('@').next().unwrap_or("");
    [
        "no-reply",
        "noreply",
        "do-not-reply",
        "donotreply",
        "mailer-daemon",
        "postmaster",
        "bounce",
    ]
    .iter()
    .any(|p| local.starts_with(p))
}

/// Decide whether the message is auto-generated (loop protection). Takes lower-cased header values.
pub fn is_auto_generated(
    auto_submitted: Option<&str>,
    precedence: Option<&str>,
    has_list_id: bool,
) -> bool {
    if has_list_id {
        return true;
    }
    if let Some(a) = auto_submitted {
        if !a.trim().eq_ignore_ascii_case("no") {
            return true;
        }
    }
    if let Some(p) = precedence {
        let p = p.trim().to_ascii_lowercase();
        if p == "bulk" || p == "junk" || p == "list" {
            return true;
        }
    }
    false
}

/// Extract the first `Authentication-Results` header *field* (unfolded) from the raw message bytes.
///
/// Cloudflare Email Routing prepends its own field, so only the topmost one is trustworthy; a sender
/// can add further fields below it. `Headers.get()` merges repeated fields and must not be used.
pub fn first_auth_results(raw: &[u8]) -> Option<String> {
    let end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .or_else(|| raw.windows(2).position(|w| w == b"\n\n"))
        .unwrap_or(raw.len().min(65_536));
    let head = String::from_utf8_lossy(&raw[..end.min(65_536)]);
    let mut current: Option<String> = None;
    for line in head.split('\n') {
        let line = line.trim_end_matches('\r');
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(c) = current.as_mut() {
                c.push(' ');
                c.push_str(line.trim());
            }
            continue;
        }
        if let Some(c) = current.take() {
            return Some(c);
        }
        if line.len() > 22
            && line[..22].eq_ignore_ascii_case("authentication-results")
            && line.as_bytes()[22] == b':'
        {
            current = Some(line[23..].trim().to_string());
        }
    }
    current
}

/// Result of inspecting an `Authentication-Results` field.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct AuthVerdict {
    pub from_trusted_server: bool,
    pub spf_pass: bool,
    pub dkim_pass: bool,
    pub dmarc_pass: bool,
}

/// Parse a single `Authentication-Results` field value (RFC 8601, simplified). The authserv-id (first
/// token) must equal `trusted_authserv` or nothing is trusted.
pub fn parse_auth_results(value: &str, trusted_authserv: &str) -> AuthVerdict {
    let mut parts = value.split(';');
    let authserv = parts
        .next()
        .unwrap_or("")
        .split_whitespace()
        .next()
        .unwrap_or("");
    let trusted = authserv.eq_ignore_ascii_case(trusted_authserv);
    let mut v = AuthVerdict {
        from_trusted_server: trusted,
        spf_pass: false,
        dkim_pass: false,
        dmarc_pass: false,
    };
    if !trusted {
        return v;
    }
    for res in parts {
        let first = res
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match first.as_str() {
            "spf=pass" => v.spf_pass = true,
            "dkim=pass" => v.dkim_pass = true,
            "dmarc=pass" => v.dmarc_pass = true,
            _ => {}
        }
    }
    v
}

impl AuthVerdict {
    /// DMARC pass means SPF or DKIM passed *and* aligned with the header `From` domain, which is the
    /// address we match accounts on. SPF/DKIM alone do not give that guarantee.
    pub fn sender_authenticated(&self) -> bool {
        self.from_trusted_server && self.dmarc_pass
    }
}

/// Pull the plain address out of a `From` header value such as `Name <a@b.com>`.
pub fn address_from_header(value: &str) -> Option<String> {
    let inner = match (value.rfind('<'), value.rfind('>')) {
        (Some(a), Some(b)) if a < b => &value[a + 1..b],
        (None, None) => value,
        _ => return None,
    };
    normalize(inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes() {
        assert_eq!(
            normalize("  Foo@Example.COM "),
            Some("foo@example.com".into())
        );
        for bad in [
            "a@b",
            "a b@c.com",
            "<a@b.com>",
            "a@b.com, c@d.com",
            "a@@b.com",
            "@b.com",
            "a@b..com",
            "a@b.com\r\nBcc: x@y.com",
            "ü@b.com",
            "",
        ] {
            assert_eq!(normalize(bad), None, "{bad}");
        }
    }

    #[test]
    fn automated() {
        assert!(is_automated_address("no-reply@x.com"));
        assert!(is_automated_address("mailer-daemon@x.com"));
        assert!(!is_automated_address("alice@x.com"));
        assert!(is_auto_generated(Some("auto-replied"), None, false));
        assert!(!is_auto_generated(Some("no"), None, false));
        assert!(is_auto_generated(None, Some("Bulk"), false));
        assert!(is_auto_generated(None, None, true));
        assert!(!is_auto_generated(None, None, false));
    }

    #[test]
    fn auth_results() {
        let ok = "mx.cloudflare.net; spf=pass smtp.mailfrom=a.com; dkim=pass header.d=a.com; dmarc=pass header.from=a.com";
        assert!(parse_auth_results(ok, "mx.cloudflare.net").sender_authenticated());
        // right server, DMARC not passing
        assert!(!parse_auth_results(
            "mx.cloudflare.net; spf=pass; dkim=pass; dmarc=fail",
            "mx.cloudflare.net"
        )
        .sender_authenticated());
        assert!(!parse_auth_results(
            "mx.cloudflare.net; spf=pass; dkim=pass; dmarc=none",
            "mx.cloudflare.net"
        )
        .sender_authenticated());
        // forged header from another server id
        assert!(
            !parse_auth_results("evil.example; dmarc=pass", "mx.cloudflare.net")
                .sender_authenticated()
        );
        assert!(!parse_auth_results("", "mx.cloudflare.net").sender_authenticated());
        assert!(
            !parse_auth_results("mx.cloudflare.net; dmarc=passthrough", "mx.cloudflare.net")
                .sender_authenticated()
        );
    }

    #[test]
    fn first_field_only() {
        let raw = b"Authentication-Results: mx.cloudflare.net;
 spf=pass; dmarc=fail
Received: x
Authentication-Results: mx.cloudflare.net; dmarc=pass
From: a@b.com

body Authentication-Results: x";
        let f = first_auth_results(raw).unwrap();
        assert!(f.contains("dmarc=fail") && !f.contains("dmarc=pass"));
        assert!(first_auth_results(
            b"From: a@b.com

Authentication-Results: mx.cloudflare.net; dmarc=pass"
        )
        .is_none());
        // a forged field placed after other headers is ignored only if a trusted one came first;
        // when the first field is forged, the trusted-server check fails.
        let forged = b"Authentication-Results: evil; dmarc=pass
Authentication-Results: mx.cloudflare.net; dmarc=fail

";
        assert!(
            !parse_auth_results(&first_auth_results(forged).unwrap(), "mx.cloudflare.net")
                .sender_authenticated()
        );
    }

    #[test]
    fn from_header() {
        assert_eq!(
            address_from_header("Alice <Alice@Example.com>"),
            Some("alice@example.com".into())
        );
        assert_eq!(
            address_from_header("alice@example.com"),
            Some("alice@example.com".into())
        );
        assert_eq!(
            address_from_header("\"a@evil.com\" <b@good.com>"),
            Some("b@good.com".into())
        );
        assert_eq!(address_from_header("a@b.com, c@d.com"), None);
        assert_eq!(address_from_header("<>"), None);
    }
}
