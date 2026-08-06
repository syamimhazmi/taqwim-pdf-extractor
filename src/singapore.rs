//! Singapore prayer-timetable PDF parsing (6 prayer columns + derived Imsak/Dhuha).
//!
//! Layout differs from Brunei Taqwim: English month titles, `d/m/yyyy` dates,
//! space-separated `H MM` times, no Imsak/Dhuha/Hijri in the PDF.
//! Hijri labels come from the shared Brunei Taqwim 2026 map so both countries
//! export the same Hijri string for a Gregorian date.
//!
//! Product rules:
//! - Imsak = Subuh − 10 minutes
//! - Dhuha = Syuruk + 18 minutes
//!
//! 24h policy (do not use Brunei `to_24h_brunei`): morning columns never shift;
//! Zohor…Isyak shift +12 when hour &lt; 12 (hour 12 stays 12).

use crate::calendar::days_in_taqwim_month;
use crate::error::ExtractError;
use crate::hijri::taqwim_2026_hijri_for_month;
use crate::model::{DayRow, TAQWIM_YEAR};
use crate::times::{apply_afternoon_shift, Hmm};
use chrono::{Datelike, NaiveDate, Weekday};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use thiserror::Error;

const MONTH_NAMES: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];

/// Singapore-specific parse failures.
#[derive(Debug, Error)]
pub enum SingaporeError {
    #[error("Singapore PDF: missing month header {0}")]
    MissingHeader(&'static str),
    #[error("bad hour {0}")]
    BadHour(String),
    #[error("bad minute {0}")]
    BadMinute(String),
    #[error("invalid time {0}:{1}")]
    InvalidTime(u8, u8),
    #[error("bad gday {0}")]
    BadGday(String),
    #[error("bad gmonth {0}")]
    BadGmonth(String),
    #[error("bad year {0}")]
    BadYear(String),
    #[error("bad weekday {0}")]
    BadWeekday(String),
    #[error("invalid date {0}-{1}-{2}")]
    InvalidDate(i32, u32, u32),
    #[error("weekday mismatch on {0}: pdf={1}")]
    WeekdayMismatch(String, String),
    #[error("conflicting Singapore times for day {0}")]
    Conflict(u32),
    #[error("Singapore month {month}: missing days {missing:?}")]
    MissingDays { month: u32, missing: Vec<u32> },
    #[error("missing Singapore day {0}")]
    MissingDay(u8),
}

/// Extract one Gregorian month (1–12) from Singapore timetable PDF text.
pub fn extract_month(full_text: &str, month: u32) -> Result<Vec<DayRow>, ExtractError> {
    if !(1..=12).contains(&month) {
        return Err(ExtractError::msg(format!(
            "month must be 1–12, got {month}"
        )));
    }

    let sections = split_month_sections(full_text)?;
    let section = sections[(month - 1) as usize];
    let n = days_in_taqwim_month(month);
    let by_day = parse_month_days(section, month, n)?;
    let hijri = taqwim_2026_hijri_for_month(month)?;

    let year = TAQWIM_YEAR as u16;
    let mut rows = Vec::with_capacity(n);
    for day in 1..=n as u8 {
        let times6 = by_day
            .get(&(day as u32))
            .ok_or(SingaporeError::MissingDay(day))?;
        let times = expand_six_to_eight(*times6);
        let hijri_label = hijri[(day as usize) - 1];
        rows.push(DayRow::new(year, month as u8, day, hijri_label, times));
    }
    Ok(rows)
}

/// Split full PDF text into 12 month bodies (Jan=0), borrowed from `full_text`.
pub fn split_month_sections(full_text: &str) -> Result<Vec<&str>, SingaporeError> {
    let mut positions: Vec<(usize, usize)> = Vec::new();
    for (i, name) in MONTH_NAMES.iter().enumerate() {
        let needle = *name;
        let mut search_from = 0;
        let mut found = None;
        while let Some(rel) = full_text[search_from..].find(needle) {
            let abs = search_from + rel;
            let before_ok = abs == 0
                || full_text
                    .as_bytes()
                    .get(abs - 1)
                    .map(|b| b.is_ascii_whitespace())
                    .unwrap_or(true);
            let after = abs + needle.len();
            let after_ok = full_text
                .as_bytes()
                .get(after)
                .map(|b| !b.is_ascii_alphabetic())
                .unwrap_or(true);
            if before_ok && after_ok {
                if let Some((_, prev)) = positions.last() {
                    if abs > *prev {
                        found = Some(abs);
                        break;
                    }
                } else {
                    found = Some(abs);
                    break;
                }
            }
            search_from = abs + needle.len();
        }
        let pos = found.ok_or(SingaporeError::MissingHeader(name))?;
        positions.push((i, pos));
    }

    let mut sections = Vec::with_capacity(12);
    for i in 0..12 {
        let start = positions[i].1;
        let end = if i + 1 < 12 {
            positions[i + 1].1
        } else {
            full_text.len()
        };
        let body = &full_text[start..end];
        let cut = body
            .find("PRAYER TIMES FOR SINGAPORE")
            .filter(|&p| p > 0)
            .unwrap_or(body.len());
        sections.push(&body[..cut]);
    }
    Ok(sections)
}

fn english_weekday(s: &str) -> Option<Weekday> {
    match s {
        "Mon" => Some(Weekday::Mon),
        "Tues" => Some(Weekday::Tue),
        "Wed" => Some(Weekday::Wed),
        "Thurs" => Some(Weekday::Thu),
        "Fri" => Some(Weekday::Fri),
        "Sat" => Some(Weekday::Sat),
        "Sun" => Some(Weekday::Sun),
        _ => None,
    }
}

fn day_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?x)
            (\d{1,2})/(\d{1,2})/(\d{4})
            \s+
            (Mon|Tues|Wed|Thurs|Fri|Sat|Sun)
            \s+
            (\d{1,2})\s+(\d{2})
            \s+
            (\d{1,2})\s+(\d{2})
            \s+
            (\d{1,2})\s+(\d{2})
            \s+
            (\d{1,2})\s+(\d{2})
            \s+
            (\d{1,2})\s+(\d{2})
            \s+
            (\d{1,2})\s+(\d{2})
            ",
        )
        .unwrap()
    })
}

fn parse_hmm_pair(h: &str, m: &str) -> Result<Hmm, SingaporeError> {
    let hour: u8 = h
        .parse()
        .map_err(|_| SingaporeError::BadHour(h.to_string()))?;
    let minute: u8 = m
        .parse()
        .map_err(|_| SingaporeError::BadMinute(m.to_string()))?;
    if minute >= 60 || hour > 23 {
        return Err(SingaporeError::InvalidTime(hour, minute));
    }
    Ok(Hmm { hour, minute })
}

/// Parse Singapore month body into day → six raw (pre-24h) prayer times.
pub fn parse_month_days(
    section: &str,
    month: u32,
    n_days: usize,
) -> Result<BTreeMap<u32, [Hmm; 6]>, SingaporeError> {
    let re = day_line_re();
    let mut map: BTreeMap<u32, [Hmm; 6]> = BTreeMap::new();

    for cap in re.captures_iter(section) {
        let gday: u32 = cap[1]
            .parse()
            .map_err(|_| SingaporeError::BadGday(cap[1].to_string()))?;
        let gmonth: u32 = cap[2]
            .parse()
            .map_err(|_| SingaporeError::BadGmonth(cap[2].to_string()))?;
        let gyear: i32 = cap[3]
            .parse()
            .map_err(|_| SingaporeError::BadYear(cap[3].to_string()))?;
        if gmonth != month || gyear != TAQWIM_YEAR {
            continue;
        }
        if gday < 1 || gday > n_days as u32 {
            continue;
        }
        let wname = &cap[4];
        let w =
            english_weekday(wname).ok_or_else(|| SingaporeError::BadWeekday(wname.to_string()))?;
        let date = NaiveDate::from_ymd_opt(gyear, gmonth, gday)
            .ok_or(SingaporeError::InvalidDate(gyear, gmonth, gday))?;
        if date.weekday() != w {
            return Err(SingaporeError::WeekdayMismatch(
                date.to_string(),
                wname.to_string(),
            ));
        }

        let times = [
            parse_hmm_pair(&cap[5], &cap[6])?,
            parse_hmm_pair(&cap[7], &cap[8])?,
            parse_hmm_pair(&cap[9], &cap[10])?,
            parse_hmm_pair(&cap[11], &cap[12])?,
            parse_hmm_pair(&cap[13], &cap[14])?,
            parse_hmm_pair(&cap[15], &cap[16])?,
        ];

        if let Some(prev) = map.get(&gday) {
            if *prev != times {
                return Err(SingaporeError::Conflict(gday));
            }
        } else {
            map.insert(gday, times);
        }
    }

    let missing: Vec<u32> = (1..=n_days as u32)
        .filter(|d| !map.contains_key(d))
        .collect();
    if !missing.is_empty() {
        return Err(SingaporeError::MissingDays { month, missing });
    }
    Ok(map)
}

/// Expand Subuh…Isyak (6) to Imsak…Isyak (8) as 24h-normalized `Hmm`.
///
/// Imsak = Subuh − 10; Dhuha = Syuruk + 18.
/// Afternoon shift applies only to Zohor…Isyak (indices 4..=7 after expand).
pub fn expand_six_to_eight(raw: [Hmm; 6]) -> [Hmm; 8] {
    let subuh = raw[0];
    let syuruk = raw[1];
    let imsak = subuh.offset_minutes(-10);
    let dhuha = syuruk.offset_minutes(18);
    let eight = [imsak, subuh, syuruk, dhuha, raw[2], raw[3], raw[4], raw[5]];
    to_24h_sg_eight(eight)
}

/// Legacy alias returning display strings (tests / callers that need HH:mm).
pub fn expand_six_to_eight_24h(raw: [Hmm; 6]) -> [String; 8] {
    expand_six_to_eight(raw).map(|t| t.format_24h())
}

/// Singapore 24h conversion for eight columns (Imsak…Isyak).
/// Indices 0..=3 never +12; 4..=7 +12 when hour &lt; 12.
pub fn to_24h_sg_eight(times: [Hmm; 8]) -> [Hmm; 8] {
    apply_afternoon_shift(times, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    const JAN_SAMPLE: &str = r#"
JANUARY
Date  Day  Subuh  Syuruk  Zohor  Asar  Maghrib  Isyak
1/1/2026  Thurs  5 44  7 08  1 10  4 34  7 11  8 25
2/1/2026  Fri  5 45  7 08  1 11  4 35  7 11  8 26
"#;

    fn full_year_fixture() -> Option<String> {
        let p = std::path::Path::new("tests/fixtures/singapore_2026_full.txt");
        std::fs::read_to_string(p).ok()
    }

    #[test]
    fn expand_jan1_product_rules() {
        let six = [
            Hmm {
                hour: 5,
                minute: 44,
            },
            Hmm { hour: 7, minute: 8 },
            Hmm {
                hour: 1,
                minute: 10,
            },
            Hmm {
                hour: 4,
                minute: 34,
            },
            Hmm {
                hour: 7,
                minute: 11,
            },
            Hmm {
                hour: 8,
                minute: 25,
            },
        ];
        let got = expand_six_to_eight(six);
        assert_eq!(
            got,
            [
                Hmm::new(5, 34),
                Hmm::new(5, 44),
                Hmm::new(7, 8),
                Hmm::new(7, 26),
                Hmm::new(13, 10),
                Hmm::new(16, 34),
                Hmm::new(19, 11),
                Hmm::new(20, 25),
            ]
        );
        let strings = expand_six_to_eight_24h(six);
        assert_eq!(
            strings.map(|s| s),
            ["05:34", "05:44", "07:08", "07:26", "13:10", "16:34", "19:11", "20:25"]
                .map(String::from)
        );
    }

    #[test]
    fn zohor_twelve_stays_twelve() {
        let six = [
            Hmm {
                hour: 5,
                minute: 30,
            },
            Hmm {
                hour: 6,
                minute: 53,
            },
            Hmm {
                hour: 12,
                minute: 56,
            },
            Hmm {
                hour: 4,
                minute: 19,
            },
            Hmm {
                hour: 6,
                minute: 56,
            },
            Hmm {
                hour: 8,
                minute: 10,
            },
        ];
        let got = expand_six_to_eight(six);
        assert_eq!(got[2], Hmm::new(6, 53)); // Syuruk morning
        assert_eq!(got[3], Hmm::new(7, 11)); // Dhuha = 6:53+18
        assert_eq!(got[4], Hmm::new(12, 56)); // Zohor 12
        assert_eq!(got[6], Hmm::new(18, 56)); // Maghrib hour 6 → PM
    }

    #[test]
    fn column_shift_not_hour_threshold() {
        let eight = [
            Hmm {
                hour: 5,
                minute: 20,
            },
            Hmm {
                hour: 5,
                minute: 30,
            },
            Hmm {
                hour: 6,
                minute: 53,
            },
            Hmm {
                hour: 7,
                minute: 11,
            },
            Hmm {
                hour: 12,
                minute: 56,
            },
            Hmm {
                hour: 4,
                minute: 19,
            },
            Hmm {
                hour: 6,
                minute: 56,
            },
            Hmm {
                hour: 8,
                minute: 10,
            },
        ];
        let s = to_24h_sg_eight(eight);
        assert_eq!(s[2], Hmm::new(6, 53));
        assert_eq!(s[6], Hmm::new(18, 56));
    }

    #[test]
    fn parse_sample_lines() {
        let map = parse_month_days(JAN_SAMPLE, 1, 2).unwrap();
        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&1).unwrap()[0].minute, 44);
    }

    #[test]
    fn duplicate_identical_ok() {
        let text = format!("{JAN_SAMPLE}\n1/1/2026  Thurs  5 44  7 08  1 10  4 34  7 11  8 25\n");
        let map = parse_month_days(&text, 1, 2).unwrap();
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn conflicting_duplicate_errors() {
        let text = format!("{JAN_SAMPLE}\n1/1/2026  Thurs  5 40  7 08  1 10  4 34  7 11  8 25\n");
        let err = parse_month_days(&text, 1, 2).unwrap_err();
        assert!(matches!(err, SingaporeError::Conflict(1)));
    }

    #[test]
    fn extract_from_full_fixture_january() {
        let Some(text) = full_year_fixture() else {
            eprintln!("skip: singapore fixture missing");
            return;
        };
        let rows = extract_month(&text, 1).unwrap();
        assert_eq!(rows.len(), 31);
        assert_eq!(rows[0].hijri_display(), "11 Rejab 1447");
        assert_eq!(rows[0].times[0], Hmm::new(5, 34));
        assert_eq!(rows[0].times[1], Hmm::new(5, 44));
        assert_eq!(rows[0].times[2], Hmm::new(7, 8));
        assert_eq!(rows[0].times[3], Hmm::new(7, 26));
        assert_eq!(rows[0].times[4], Hmm::new(13, 10));
        assert_eq!(rows[0].times[5], Hmm::new(16, 34));
        assert_eq!(rows[0].times[6], Hmm::new(19, 11));
        assert_eq!(rows[0].times[7], Hmm::new(20, 25));
        assert_eq!(rows[0].date_mmddyyyy(), "01/01/2026");
    }

    #[test]
    fn extract_july_and_december_anchors() {
        let Some(text) = full_year_fixture() else {
            eprintln!("skip: singapore fixture missing");
            return;
        };
        let jul = extract_month(&text, 7).unwrap();
        assert_eq!(jul[0].hijri_display(), "15 Muharram 1448");
        assert_eq!(jul[0].times[0], Hmm::new(5, 30)); // imsak
        assert_eq!(jul[0].times[1], Hmm::new(5, 40));
        assert_eq!(jul[0].times[3], Hmm::new(7, 22)); // dhuha 7:04+18
        assert_eq!(jul[0].times[4], Hmm::new(13, 10));

        let dec = extract_month(&text, 12).unwrap();
        assert_eq!(dec[0].times[4], Hmm::new(12, 56));
        assert_eq!(dec[0].times[2], Hmm::new(6, 53));
        assert_eq!(dec[0].times[6], Hmm::new(18, 56));
    }

    #[test]
    fn split_twelve_months_from_fixture() {
        let Some(text) = full_year_fixture() else {
            eprintln!("skip: singapore fixture missing");
            return;
        };
        let sections = split_month_sections(&text).unwrap();
        assert_eq!(sections.len(), 12);
        assert!(sections[0].contains("JANUARY") || sections[0].contains("1/1/2026"));
        assert!(sections[11].contains("31/12/2026") || sections[11].contains("DECEMBER"));
    }
}
