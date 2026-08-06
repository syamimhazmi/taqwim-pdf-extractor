//! Time row parsing: glue collapse, 8 columns, 24h conversion.

use regex::Regex;
use std::borrow::Cow;
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TimeError {
    #[error("expected 8 time tokens, got {0}: {1}")]
    BadCount(usize, String),
    #[error("invalid time token {0}")]
    BadToken(String),
}

/// One prayer time as hour + minute (raw PDF or 24h-normalized).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hmm {
    pub hour: u8,
    pub minute: u8,
}

impl Hmm {
    pub const fn new(hour: u8, minute: u8) -> Self {
        Self { hour, minute }
    }

    pub fn total_minutes(self) -> i32 {
        self.hour as i32 * 60 + self.minute as i32
    }

    pub fn format_24h(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Add or subtract minutes, wrapping within a 24-hour day.
    pub fn offset_minutes(self, delta_minutes: i32) -> Self {
        let day = 24 * 60;
        let mut m = (self.total_minutes() + delta_minutes) % day;
        if m < 0 {
            m += day;
        }
        Hmm {
            hour: (m / 60) as u8,
            minute: (m % 60) as u8,
        }
    }
}

/// Collapse self-duplicated cells: `5.065.06` → `5.06`, `6.346.34` → `6.34`.
/// Returns borrowed input when no collapse is needed.
pub fn collapse_duplicate_times(s: &str) -> Cow<'_, str> {
    let bytes = s.as_bytes();
    let mut needs_alloc = false;
    let mut i = 0;
    while i < bytes.len() {
        if let Some((tok, end)) = take_hmm(bytes, i) {
            if let Some((tok2, end2)) = take_hmm(bytes, end) {
                if tok2 == tok {
                    needs_alloc = true;
                    i = end2;
                    continue;
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
    if !needs_alloc {
        return Cow::Borrowed(s);
    }

    let mut out = String::with_capacity(s.len());
    i = 0;
    while i < bytes.len() {
        if let Some((tok, end)) = take_hmm(bytes, i) {
            out.push_str(tok);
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
    Cow::Owned(out)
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
    let Some((h, m)) = tok.split_once('.') else {
        return Err(TimeError::BadToken(tok.to_string()));
    };
    let hour: u8 = h
        .parse()
        .map_err(|_| TimeError::BadToken(tok.to_string()))?;
    let minute: u8 = m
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
    let mut out = [Hmm::default(); 8];
    let mut count = 0usize;
    for m in re.find_iter(collapsed.as_ref()) {
        if count >= 8 {
            count += 1;
            break;
        }
        out[count] = parse_hmm(m.as_str())?;
        count += 1;
    }
    if count != 8 {
        return Err(TimeError::BadCount(count, line.to_string()));
    }
    Ok(out)
}

/// Apply +12 to columns `afternoon_from_col..` when hour &lt; 12 (hour 12 stays 12).
pub fn apply_afternoon_shift(times: [Hmm; 8], afternoon_from_col: usize) -> [Hmm; 8] {
    let mut out = times;
    for (i, t) in out.iter_mut().enumerate() {
        if i >= afternoon_from_col && t.hour < 12 {
            t.hour += 12;
        }
    }
    out
}

/// Brunei 24h policy: morning cols 0–3 never shift; Zohor (4) as-is; 5–7 +12 if h &lt; 12.
pub fn to_24h_brunei(times: &[Hmm; 8]) -> [Hmm; 8] {
    apply_afternoon_shift(*times, 5)
}

/// Convert column-indexed raw times to 24h display strings (Brunei policy).
pub fn to_24h_strings(times: &[Hmm; 8]) -> [String; 8] {
    to_24h_brunei(times).map(|t| t.format_24h())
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
        if line.bytes().filter(|&b| b == b'.').count() < 7 {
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
        let s = to_24h_brunei(&row);
        assert_eq!(s[0], Hmm::new(4, 37));
        assert_eq!(s[1], Hmm::new(4, 47));
        assert_eq!(s[2], Hmm::new(6, 12));
        assert_eq!(s[3], Hmm::new(6, 36));
        assert_eq!(s[4], Hmm::new(12, 25));
        assert_eq!(s[5], Hmm::new(15, 51));
        assert_eq!(s[6], Hmm::new(18, 36));
        assert_eq!(s[7], Hmm::new(19, 52));
        let strings = to_24h_strings(&row);
        assert_eq!(strings[0], "04:37");
        assert_eq!(strings[5], "15:51");
    }

    #[test]
    fn bad_count_errors() {
        let err = parse_time_row("4.37 4.47").unwrap_err();
        assert!(matches!(err, TimeError::BadCount(2, _)));
    }

    #[test]
    fn bad_token_minute() {
        let err = parse_time_row("4.99 4.47 6.12 6.36 12.25 3.51 6.36 7.52").unwrap_err();
        assert!(matches!(err, TimeError::BadToken(_)));
    }

    #[test]
    fn total_minutes() {
        assert_eq!(
            Hmm {
                hour: 1,
                minute: 30
            }
            .total_minutes(),
            90
        );
    }

    #[test]
    fn collect_skips_noise_lines() {
        let text = "header\n\n4.37 4.47 6.12 6.36 12.25 3.51 6.36 7.52\nnot a row\n";
        let rows = collect_time_rows(text).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0][0],
            Hmm {
                hour: 4,
                minute: 37
            }
        );
    }

    #[test]
    fn morning_columns_not_shifted() {
        let row = [
            Hmm { hour: 5, minute: 0 },
            Hmm {
                hour: 5,
                minute: 10,
            },
            Hmm {
                hour: 6,
                minute: 20,
            },
            Hmm {
                hour: 6,
                minute: 40,
            },
            Hmm {
                hour: 12,
                minute: 30,
            },
            Hmm { hour: 3, minute: 0 },
            Hmm { hour: 6, minute: 0 },
            Hmm { hour: 7, minute: 0 },
        ];
        let s = to_24h_brunei(&row);
        assert_eq!(s[0], Hmm::new(5, 0));
        assert_eq!(s[4], Hmm::new(12, 30));
        assert_eq!(s[5], Hmm::new(15, 0));
        assert_eq!(s[7], Hmm::new(19, 0));
    }

    #[test]
    fn hour_23_ok_hour_24_bad() {
        let ok = parse_time_row("4.37 4.47 6.12 6.36 12.25 3.51 6.36 23.00").unwrap();
        assert_eq!(ok[7].hour, 23);
        let err = parse_time_row("4.37 4.47 6.12 6.36 12.25 3.51 6.36 24.00").unwrap_err();
        assert!(matches!(err, TimeError::BadToken(_)));
    }

    #[test]
    fn afternoon_hour_12_not_shifted_again() {
        let row = [
            Hmm { hour: 5, minute: 0 },
            Hmm {
                hour: 5,
                minute: 10,
            },
            Hmm {
                hour: 6,
                minute: 20,
            },
            Hmm {
                hour: 6,
                minute: 40,
            },
            Hmm {
                hour: 12,
                minute: 0,
            },
            Hmm {
                hour: 12,
                minute: 0,
            },
            Hmm {
                hour: 18,
                minute: 0,
            },
            Hmm {
                hour: 19,
                minute: 0,
            },
        ];
        let s = to_24h_brunei(&row);
        assert_eq!(s[5], Hmm::new(12, 0));
    }

    #[test]
    fn collect_requires_enough_dots() {
        let text = "1.00 2.00 3.00 4.00 5.00 6.00\n4.37 4.47 6.12 6.36 12.25 3.51 6.36 7.52\n";
        let rows = collect_time_rows(text).unwrap();
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn two_digit_hour_token() {
        let row = parse_time_row("10.01 10.11 10.21 10.31 12.25 3.51 6.36 7.52").unwrap();
        assert_eq!(
            row[0],
            Hmm {
                hour: 10,
                minute: 1
            }
        );
        assert_eq!(
            row[3],
            Hmm {
                hour: 10,
                minute: 31
            }
        );
    }

    #[test]
    fn collapse_no_dup_unchanged_borrowed() {
        let s = collapse_duplicate_times("5.06 5.16");
        assert_eq!(s.as_ref(), "5.06 5.16");
        assert!(matches!(s, Cow::Borrowed(_)));
    }

    #[test]
    fn offset_minutes_imsak_and_dhuha() {
        let subuh = Hmm {
            hour: 5,
            minute: 44,
        };
        let imsak = subuh.offset_minutes(-10);
        assert_eq!(
            imsak,
            Hmm {
                hour: 5,
                minute: 34
            }
        );
        let syuruk = Hmm { hour: 7, minute: 8 };
        let dhuha = syuruk.offset_minutes(18);
        assert_eq!(
            dhuha,
            Hmm {
                hour: 7,
                minute: 26
            }
        );
    }

    #[test]
    fn offset_minutes_wraps_midnight() {
        let t = Hmm { hour: 0, minute: 5 };
        assert_eq!(
            t.offset_minutes(-10),
            Hmm {
                hour: 23,
                minute: 55
            }
        );
        assert_eq!(
            Hmm {
                hour: 23,
                minute: 50
            }
            .offset_minutes(20),
            Hmm {
                hour: 0,
                minute: 10
            }
        );
    }

    #[test]
    fn offset_zero_delta_unchanged() {
        let t = Hmm::new(12, 0);
        assert_eq!(t.offset_minutes(0), t);
        // Negative that lands exactly on 0 must stay 00:00 (not wrap again).
        assert_eq!(Hmm::new(0, 10).offset_minutes(-10), Hmm::new(0, 0));
    }

    #[test]
    fn parse_time_row_exactly_eight_tokens() {
        let row = parse_time_row("1.00 2.00 3.00 4.00 5.00 6.00 7.00 8.00").unwrap();
        assert_eq!(row[0], Hmm::new(1, 0));
        assert_eq!(row[7], Hmm::new(8, 0));
        // Too many tokens rejected
        let err = parse_time_row("1.00 2.00 3.00 4.00 5.00 6.00 7.00 8.00 9.00").unwrap_err();
        assert!(matches!(err, TimeError::BadCount(9, _)));
    }

    #[test]
    fn collapse_at_end_of_string() {
        let s = collapse_duplicate_times("5.065.06");
        assert_eq!(s.as_ref(), "5.06");
        assert!(matches!(s, Cow::Owned(_)));
    }
}
