//! Time row parsing: glue collapse, 8 columns, 24h format.

use regex::Regex;
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TimeError {
    #[error("expected 8 time tokens, got {0}: {1}")]
    BadCount(usize, String),
    #[error("invalid time token {0}")]
    BadToken(String),
}

/// One prayer time as hour + minute (pre-24h rules applied later per column).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hmm {
    pub hour: u8,
    pub minute: u8,
}

impl Hmm {
    pub fn total_minutes(self) -> i32 {
        self.hour as i32 * 60 + self.minute as i32
    }

    pub fn format_24h(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// Collapse self-duplicated cells: `5.065.06` → `5.06`, `6.346.34` → `6.34`.
/// (No regex backrefs — `regex` crate does not support them.)
pub fn collapse_duplicate_times(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        // Try parse H.MM starting at i
        if let Some((tok, end)) = take_hmm(bytes, i) {
            out.push_str(tok);
            // If immediately repeated same token, skip the duplicate
            if let Some((tok2, end2)) = take_hmm(bytes, end) {
                if tok2 == tok {
                    i = end2;
                    continue;
                }
            }
            i = end;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

/// Parse `\d{1,2}.\d{2}` at `start`; returns (slice, end_index).
fn take_hmm(bytes: &[u8], start: usize) -> Option<(&str, usize)> {
    let mut i = start;
    if i >= bytes.len() || !bytes[i].is_ascii_digit() {
        return None;
    }
    i += 1;
    if i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    i += 1;
    if i + 1 >= bytes.len() || !bytes[i].is_ascii_digit() || !bytes[i + 1].is_ascii_digit() {
        return None;
    }
    i += 2;
    let tok = std::str::from_utf8(&bytes[start..i]).ok()?;
    Some((tok, i))
}

fn parse_hmm(tok: &str) -> Result<Hmm, TimeError> {
    let parts: Vec<&str> = tok.split('.').collect();
    if parts.len() != 2 {
        return Err(TimeError::BadToken(tok.to_string()));
    }
    let hour: u8 = parts[0]
        .parse()
        .map_err(|_| TimeError::BadToken(tok.to_string()))?;
    let minute: u8 = parts[1]
        .parse()
        .map_err(|_| TimeError::BadToken(tok.to_string()))?;
    if minute >= 60 || hour > 23 {
        return Err(TimeError::BadToken(tok.to_string()));
    }
    Ok(Hmm { hour, minute })
}

/// Parse a line into exactly 8 H.MM times after glue collapse.
pub fn parse_time_row(line: &str) -> Result<[Hmm; 8], TimeError> {
    let collapsed = collapse_duplicate_times(line.trim());
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\d{1,2}\.\d{2}").unwrap());
    let tokens: Vec<&str> = re.find_iter(&collapsed).map(|m| m.as_str()).collect();
    if tokens.len() != 8 {
        return Err(TimeError::BadCount(tokens.len(), line.to_string()));
    }
    let mut out = [Hmm { hour: 0, minute: 0 }; 8];
    for (i, t) in tokens.iter().enumerate() {
        out[i] = parse_hmm(t)?;
    }
    Ok(out)
}

/// Convert column-indexed raw times to 24h display strings.
/// 0–3 morning, 4 Zohor as-is, 5–7 afternoon: +12 if hour < 12.
pub fn to_24h_strings(times: &[Hmm; 8]) -> [String; 8] {
    let mut out: [String; 8] = Default::default();
    for (i, t) in times.iter().enumerate() {
        let mut h = t.hour;
        if i >= 5 && h < 12 {
            h += 12;
        }
        out[i] = Hmm {
            hour: h,
            minute: t.minute,
        }
        .format_24h();
    }
    out
}

/// Collect all 8-token time rows from page text (no dedupe).
pub fn collect_time_rows(text: &str) -> Result<Vec<[Hmm; 8]>, TimeError> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // Fast reject: need several dots
        if line.matches('.').count() < 7 {
            continue;
        }
        match parse_time_row(line) {
            Ok(row) => rows.push(row),
            Err(TimeError::BadCount(_, _)) => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapse_feb_glue() {
        let s = "5.065.06 5.16 6.35 6.57 12.35 3.54 6.346.34 7.44";
        let row = parse_time_row(s).unwrap();
        assert_eq!(row[0], Hmm { hour: 5, minute: 6 });
        assert_eq!(
            row[6],
            Hmm {
                hour: 6,
                minute: 34
            }
        );
    }

    #[test]
    fn july_first_24h() {
        let row = parse_time_row("4.37 4.47 6.12 6.36 12.25 3.51 6.36 7.52").unwrap();
        let s = to_24h_strings(&row);
        assert_eq!(s[0], "04:37");
        assert_eq!(s[1], "04:47");
        assert_eq!(s[2], "06:12");
        assert_eq!(s[3], "06:36");
        assert_eq!(s[4], "12:25");
        assert_eq!(s[5], "15:51");
        assert_eq!(s[6], "18:36");
        assert_eq!(s[7], "19:52");
    }
}
