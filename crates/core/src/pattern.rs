//! Free-form filename patterns such as `name_surname_medical_condition_dd-mm-yyyy`.
//!
//! The LLM receives the pattern and returns a *stem* that follows it, leaving date tokens
//! literally in place. Code (never the LLM) substitutes the dates, sanitizes the stem and appends
//! an extension derived from the sniffed file type.

use crate::sanitize::safe_stem;
use std::collections::HashSet;

pub const MAX_PATTERN_LEN: usize = 100;
pub const MAX_STEM_CHARS: usize = 120;
pub const DEFAULT_PATTERN: &str = "name_surname_document_dd-mm-yyyy";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Option<Date> {
        if !(1900..=2100).contains(&year) || !(1..=12).contains(&month) || day == 0 {
            return None;
        }
        let leap =
            (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
        let dim = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => {
                if leap {
                    29
                } else {
                    28
                }
            }
        };
        (day <= dim).then_some(Date { year, month, day })
    }

    /// Strict `YYYY-MM-DD` parser used for the LLM's `document_date` field.
    pub fn parse_iso(s: &str) -> Option<Date> {
        let s = s.trim();
        let mut it = s.split('-');
        let (y, m, d) = (it.next()?, it.next()?, it.next()?);
        if it.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
            return None;
        }
        Date::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DateTok {
    Day,
    Month,
    Year4,
    Year2,
}

fn date_token(word: &str) -> Option<DateTok> {
    match word.to_ascii_lowercase().as_str() {
        "dd" => Some(DateTok::Day),
        "mm" => Some(DateTok::Month),
        "yyyy" | "yyy" => Some(DateTok::Year4),
        "yy" => Some(DateTok::Year2),
        _ => None,
    }
}

/// Validate a user supplied pattern. Returns the trimmed pattern.
pub fn validate_pattern(p: &str) -> Result<String, &'static str> {
    let p = p.trim();
    if p.is_empty() {
        return Err("pattern is empty");
    }
    if p.chars().count() > MAX_PATTERN_LEN {
        return Err("pattern is too long");
    }
    if !p
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ' '))
    {
        return Err("pattern may only contain letters, digits, spaces, '_', '-' and '.'");
    }
    if !p.chars().any(|c| c.is_alphanumeric()) {
        return Err("pattern needs at least one word");
    }
    Ok(p.to_string())
}

pub fn has_date_tokens(pattern: &str) -> bool {
    words(pattern).any(|w| date_token(w).is_some())
}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}

/// Substitute date tokens inside `stem` (the LLM output) and sanitize. `doc_date` is the date found
/// in the document; `fallback` (today) is used when none was found.
pub fn render_stem(stem: &str, doc_date: Option<Date>, fallback: Date) -> String {
    let date = doc_date.unwrap_or(fallback);
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.is_empty() {
            return;
        }
        match date_token(word) {
            Some(DateTok::Day) => out.push_str(&format!("{:02}", date.day)),
            Some(DateTok::Month) => out.push_str(&format!("{:02}", date.month)),
            Some(DateTok::Year4) => out.push_str(&format!("{:04}", date.year)),
            Some(DateTok::Year2) => out.push_str(&format!("{:02}", date.year % 100)),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in stem.chars() {
        if c.is_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    safe_stem(&out, MAX_STEM_CHARS)
}

/// Build the final filename and make it unique among `used` (case-insensitive).
pub fn final_filename(stem: &str, ext: &str, used: &mut HashSet<String>) -> String {
    let mut name = format!("{stem}.{ext}");
    let mut n = 2;
    while used.contains(&name.to_lowercase()) {
        name = format!("{stem}_{n}.{ext}");
        n += 1;
    }
    used.insert(name.to_lowercase());
    name
}

/// Stem used when the model gives no usable answer: every non-date word becomes `unknown`.
pub fn fallback_stem(pattern: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            if date_token(word).is_some() {
                out.push_str(word);
            } else {
                out.push_str("unknown");
            }
            word.clear();
        }
    };
    for c in pattern.chars() {
        if c.is_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// Prompt-safe description of the pattern for the LLM (already validated, so only safe chars).
pub fn describe_for_llm(pattern: &str) -> String {
    pattern.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: Date = Date {
        year: 2026,
        month: 3,
        day: 7,
    };

    #[test]
    fn user_example_pattern() {
        let p = validate_pattern("name_surname_medical_condition_dd-mm-yyy").unwrap();
        assert!(has_date_tokens(&p));
        let s = render_stem(
            "John_Smith_diabetes_type2_dd-mm-yyyy",
            Some(Date::new(2025, 12, 31).unwrap()),
            D,
        );
        assert_eq!(s, "John_Smith_diabetes_type2_31-12-2025");
    }

    #[test]
    fn fallback_date_and_yy() {
        assert_eq!(render_stem("a_dd.mm.yy", None, D), "a_07.03.26");
    }

    #[test]
    fn llm_cannot_inject_path_or_headers() {
        let s = render_stem("../../x\r\nBcc: a@b.com_dd-mm-yyyy", None, D);
        assert!(
            !s.contains('/')
                && !s.contains('\r')
                && !s.contains('@')
                && !s.contains("..")
                && !s.starts_with('.')
        );
    }

    #[test]
    fn pattern_validation() {
        assert!(validate_pattern("").is_err());
        assert!(validate_pattern("a/b").is_err());
        assert!(validate_pattern("___").is_err());
        assert!(validate_pattern(&"a".repeat(101)).is_err());
        assert!(validate_pattern("  Name Surname dd-mm-yyyy ").is_ok());
        assert!(validate_pattern("name\nsurname").is_err());
    }

    #[test]
    fn fallback() {
        assert_eq!(
            fallback_stem("name_surname_dd-mm-yyyy"),
            "unknown_unknown_dd-mm-yyyy"
        );
        assert_eq!(
            render_stem(&fallback_stem("name_dd-mm-yyyy"), None, D),
            "unknown_07-03-2026"
        );
    }

    #[test]
    fn dates() {
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2025, 2, 29).is_none());
        assert!(Date::parse_iso("2025-12-31").is_some());
        assert!(Date::parse_iso("31-12-2025").is_none());
        assert!(Date::parse_iso("2025-13-01").is_none());
        assert!(Date::parse_iso("1800-01-01").is_none());
    }

    #[test]
    fn uniqueness() {
        let mut used = HashSet::new();
        assert_eq!(final_filename("a", "pdf", &mut used), "a.pdf");
        assert_eq!(final_filename("a", "pdf", &mut used), "a_2.pdf");
        assert_eq!(
            final_filename("A", "PDF".to_lowercase().as_str(), &mut used),
            "A_3.pdf"
        );
    }
}
