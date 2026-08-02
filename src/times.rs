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

    #[test]
    fn bad_count_errors() {
        let err = parse_time_row("4.37 4.47").unwrap_err();
        assert!(matches!(err, TimeError::BadCount(2, _)));
    }

    #[test]
    fn bad_token_minute() {
        // 8 tokens but invalid minute via manual path: use 4.99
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
        let s = to_24h_strings(&row);
        assert_eq!(s[0], "05:00");
        assert_eq!(s[4], "12:30");
        assert_eq!(s[5], "15:00");
        assert_eq!(s[7], "19:00");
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
        let s = to_24h_strings(&row);
        assert_eq!(s[5], "12:00");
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
    fn collapse_no_dup_unchanged() {
        let s = collapse_duplicate_times("5.06 5.16");
        assert_eq!(s, "5.06 5.16");
    }

    #[test]
    fn offset_minutes_imsak_and_dhuha() {
        // Product rules: Imsak = Subuh − 10, Dhuha = Syuruk + 18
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
}
