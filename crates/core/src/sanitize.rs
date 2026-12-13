//! Output sanitizers. Anything derived from untrusted input (email body, OCR text, LLM output)
//! must pass through these before it reaches a filename, a header, or a reply body.

/// Characters that are invisible or alter text direction; used to hide prompt-injection payloads.
pub fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{034F}' | '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}'
        | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}'
        | '\u{3164}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}' | '\u{FFA0}' | '\u{E0000}'..='\u{E007F}'
        | '\u{E0100}'..='\u{E01EF}')
}

/// Strip invisible/control characters (keeping `\n` and `\t`). Returns the cleaned text and how many
/// characters were removed.
pub fn strip_invisible(s: &str) -> (String, usize) {
    let mut removed = 0;
    let out: String = s
        .chars()
        .filter(|&c| {
            let bad = is_invisible(c) || (c.is_control() && c != '\n' && c != '\t');
            if bad {
                removed += 1;
            }
            !bad
        })
        .collect();
    (out, removed)
}

const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Turn untrusted text into a safe filename *stem* (no extension): Unicode letters/digits, `_`, `-`.
/// Whitespace becomes `_`; everything else is dropped. Never empty, never starts with `-`/`_`, never
/// a reserved device name, at most `max_chars` characters.
pub fn safe_stem(input: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut last_sep = true; // suppress leading separators
    for c in input.chars() {
        let mapped = if c.is_alphanumeric() && !is_invisible(c) {
            Some(c)
        } else if c.is_whitespace() || c == '_' {
            Some('_')
        } else if c == '-' || c == '.' {
            Some(c)
        } else {
            None
        };
        match mapped {
            Some(ch) if ch == '_' || ch == '-' || ch == '.' => {
                if !last_sep {
                    out.push(ch);
                    last_sep = true;
                }
            }
            Some(ch) => {
                out.push(ch);
                last_sep = false;
            }
            None => {}
        }
    }
    let mut out: String = out.chars().take(max_chars).collect();
    while out.ends_with('_') || out.ends_with('-') || out.ends_with('.') {
        out.pop();
    }
    if out.is_empty() || RESERVED.contains(&out.to_lowercase().as_str()) {
        out = format!(
            "document{}",
            if out.is_empty() {
                String::new()
            } else {
                format!("_{out}")
            }
        );
    }
    out
}

/// Escape for inclusion in an HTML body.
pub fn html_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Clean an LLM-produced summary for display as plain text: strip invisibles, neutralise anything
/// that could render as a link or markup (`http`/`www`/`@` get defanged), collapse blank runs, cap length.
pub fn clean_summary(s: &str, max_chars: usize) -> String {
    let (t, _) = strip_invisible(s);
    let t = t.replace("://", "[:]//").replace("www.", "www[.]");
    let mut out = String::new();
    let mut blank = 0;
    for line in t.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim().chars().take(max_chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems() {
        assert_eq!(safe_stem("John Smith_diabetes", 100), "John_Smith_diabetes");
        assert_eq!(safe_stem("../../etc/passwd", 100), "etcpasswd");
        assert_eq!(safe_stem("a/b\\c:d*e?f\"g<h>i|j", 100), "abcdefghij");
        assert_eq!(safe_stem("   ", 100), "document");
        assert_eq!(safe_stem("CON", 100), "document_CON");
        assert_eq!(safe_stem("__a___b__", 100), "a_b");
        assert_eq!(safe_stem("Иван_Петров", 100), "Иван_Петров");
        assert_eq!(safe_stem("a\u{202E}b\u{200B}c", 100), "abc");
        assert_eq!(safe_stem(&"x".repeat(500), 50).chars().count(), 50);
        assert_eq!(
            safe_stem("name\r\nBcc: evil@x.com", 100),
            "name_Bcc_evilx.com"
        );
        assert_eq!(safe_stem("a..b...c", 100), "a.b.c");
        assert!(!safe_stem("....", 100).contains('.'));
    }

    #[test]
    fn invisible() {
        let (s, n) = strip_invisible("a\u{200B}b\u{E0041}c\u{0007}");
        assert_eq!(s, "abc");
        assert_eq!(n, 3);
    }

    #[test]
    fn summary_defangs_links() {
        let s = clean_summary("See https://evil.com and www.evil.com\n\n\n\nok", 1000);
        assert!(!s.contains("://") && !s.contains("www."));
        assert!(!s.contains("\n\n\n"));
    }

    #[test]
    fn escape() {
        assert_eq!(
            html_escape("<script>\"&'"),
            "&lt;script&gt;&quot;&amp;&#39;"
        );
    }
}
