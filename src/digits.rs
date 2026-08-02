//! Per-character digit normalization (ASCII, Arabic-Indic, PUA).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DigitError {
    #[error("unmapped digit character U+{0:04X} in {1:?}")]
    Unmapped(u32, String),
    #[error("empty digit string")]
    Empty,
}

/// Map one character to an ASCII digit if it is a known digit form.
fn map_digit_char(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        // Arabic-Indic
        '\u{0660}'..='\u{0669}' => Some(char::from_u32(b'0' as u32 + (c as u32 - 0x0660)).unwrap()),
        // Eastern Arabic-Indic
        '\u{06F0}'..='\u{06F9}' => Some(char::from_u32(b'0' as u32 + (c as u32 - 0x06F0)).unwrap()),
        // PDF private-use digits observed on Taqwim (U+F030..U+F039)
        '\u{F030}'..='\u{F039}' => Some(char::from_u32(b'0' as u32 + (c as u32 - 0xF030)).unwrap()),
        _ => None,
    }
}

/// Normalize a digit token that may mix ASCII / Arabic-Indic / PUA.
pub fn normalize_digits(token: &str) -> Result<String, DigitError> {
    let token = token.trim();
    if token.is_empty() {
        return Err(DigitError::Empty);
    }
    let mut out = String::with_capacity(token.len());
    for c in token.chars() {
        if c.is_whitespace() {
            continue;
        }
        match map_digit_char(c) {
            Some(d) => out.push(d),
            None => return Err(DigitError::Unmapped(c as u32, token.to_string())),
        }
    }
    if out.is_empty() {
        return Err(DigitError::Empty);
    }
    Ok(out)
}

pub fn parse_u32_digits(token: &str) -> Result<u32, DigitError> {
    let s = normalize_digits(token)?;
    s.parse::<u32>()
        .map_err(|_| DigitError::Unmapped(0, token.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii() {
        assert_eq!(normalize_digits("15").unwrap(), "15");
    }

    #[test]
    fn pua_pair() {
        // U+F032 U+F036 => "26"
        let s = "\u{F032}\u{F036}";
        assert_eq!(normalize_digits(s).unwrap(), "26");
    }

    #[test]
    fn mixed_pua_ascii() {
        // U+F032 + '7' => "27"
        let s = "\u{F032}7";
        assert_eq!(normalize_digits(s).unwrap(), "27");
        assert_eq!(parse_u32_digits(s).unwrap(), 27);
    }

    #[test]
    fn arabic_indic() {
        // U+0661 U+0665 => "15"
        let s = "\u{0661}\u{0665}";
        assert_eq!(normalize_digits(s).unwrap(), "15");
        assert_eq!(parse_u32_digits(s).unwrap(), 15);
    }

    #[test]
    fn eastern_arabic_indic() {
        let s = "\u{06F2}\u{06F0}";
        assert_eq!(normalize_digits(s).unwrap(), "20");
    }

    #[test]
    fn empty_and_whitespace() {
        assert!(matches!(normalize_digits(""), Err(DigitError::Empty)));
        assert!(matches!(normalize_digits("   "), Err(DigitError::Empty)));
    }

    #[test]
    fn unmapped_letter() {
        let err = normalize_digits("1a").unwrap_err();
        assert!(matches!(err, DigitError::Unmapped(_, _)));
    }

    #[test]
    fn trims_and_skips_internal_spaces() {
        assert_eq!(normalize_digits(" 1 5 ").unwrap(), "15");
    }
}
