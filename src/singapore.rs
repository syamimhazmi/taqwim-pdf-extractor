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
//! 24h policy (do not use Brunei `to_24h_strings`): morning columns never shift;
//! Zohor…Isyak shift +12 when hour &lt; 12 (hour 12 stays 12).

use crate::calendar::days_in_taqwim_month;
use crate::error::ExtractError;
use crate::hijri::taqwim_2026_hijri_for_month;
use crate::model::{DayRow, TAQWIM_YEAR};
use crate::times::Hmm;
use chrono::{Datelike, NaiveDate, Weekday};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;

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

/// Extract one Gregorian month (1–12) from Singapore timetable PDF text.
pub fn extract_month(full_text: &str, month: u32) -> Result<Vec<DayRow>, ExtractError> {
    if !(1..=12).contains(&month) {
        return Err(ExtractError::msg(format!(
            "month must be 1–12, got {month}"
        )));
    }

    let sections = split_month_sections(full_text)?;
    let section = &sections[(month - 1) as usize];
    let n = days_in_taqwim_month(month);
    let by_day = parse_month_days(section, month, n)?;
    let hijri = taqwim_2026_hijri_for_month(month)?;

    let year = TAQWIM_YEAR as u16;
    let mut rows = Vec::with_capacity(n);
    for day in 1..=n as u8 {
        let times6 = by_day
            .get(&(day as u32))
            .ok_or_else(|| ExtractError::msg(format!("missing Singapore day {day}")))?;
        let times = expand_six_to_eight_24h(*times6);
        let hijri_label = hijri[(day as usize) - 1].format_display();
        rows.push(DayRow::new(year, month as u8, day, hijri_label, times));
    }
    Ok(rows)
}

/// Split full PDF text into 12 month bodies (Jan=0) using English month titles.
pub fn split_month_sections(full_text: &str) -> Result<Vec<String>, ExtractError> {
    let mut positions: Vec<(usize, usize)> = Vec::new();
    for (i, name) in MONTH_NAMES.iter().enumerate() {
        // Prefer whole-word month headers (start of line-ish after whitespace).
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
                // For months after the first, require this occurrence is after previous.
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
        let pos = found.ok_or_else(|| {
            ExtractError::msg(format!("Singapore PDF: missing month header {name}"))
        })?;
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
        // Drop trailing footer that restarts the document banner mid-page, if any.
        let body = &full_text[start..end];
        let cut = body
            .find("PRAYER TIMES FOR SINGAPORE")
            .filter(|&p| p > 0)
            .unwrap_or(body.len());
        sections.push(body[..cut].to_string());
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

fn parse_hmm_pair(h: &str, m: &str) -> Result<Hmm, ExtractError> {
    let hour: u8 = h
        .parse()
        .map_err(|_| ExtractError::msg(format!("bad hour {h}")))?;
    let minute: u8 = m
        .parse()
        .map_err(|_| ExtractError::msg(format!("bad minute {m}")))?;
    if minute >= 60 || hour > 23 {
        return Err(ExtractError::msg(format!("invalid time {hour}:{minute}")));
    }
    Ok(Hmm { hour, minute })
}

/// Parse Singapore month body into day → six raw (pre-24h) prayer times.
pub fn parse_month_days(
    section: &str,
    month: u32,
    n_days: usize,
) -> Result<BTreeMap<u32, [Hmm; 6]>, ExtractError> {
    let re = day_line_re();
    let mut map: BTreeMap<u32, [Hmm; 6]> = BTreeMap::new();

    for cap in re.captures_iter(section) {
        let gday: u32 = cap[1]
            .parse()
            .map_err(|_| ExtractError::msg(format!("bad gday {}", &cap[1])))?;
        let gmonth: u32 = cap[2]
            .parse()
            .map_err(|_| ExtractError::msg(format!("bad gmonth {}", &cap[2])))?;
        let gyear: i32 = cap[3]
            .parse()
            .map_err(|_| ExtractError::msg(format!("bad year {}", &cap[3])))?;
        if gmonth != month || gyear != TAQWIM_YEAR {
            continue;
        }
        if gday < 1 || gday > n_days as u32 {
            continue;
        }
        let wname = &cap[4];
        let w = english_weekday(wname)
            .ok_or_else(|| ExtractError::msg(format!("bad weekday {wname}")))?;
        let date = NaiveDate::from_ymd_opt(gyear, gmonth, gday)
            .ok_or_else(|| ExtractError::msg(format!("invalid date {gyear}-{gmonth}-{gday}")))?;
        if date.weekday() != w {
            return Err(ExtractError::msg(format!(
                "weekday mismatch on {date}: pdf={wname}"
            )));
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
                return Err(ExtractError::msg(format!(
                    "conflicting Singapore times for day {gday}"
                )));
            }
        } else {
            map.insert(gday, times);
        }
    }

    let missing: Vec<u32> = (1..=n_days as u32)
        .filter(|d| !map.contains_key(d))
        .collect();
    if !missing.is_empty() {
        return Err(ExtractError::msg(format!(
            "Singapore month {month}: missing days {missing:?}"
        )));
    }
    Ok(map)
}

/// Expand Subuh…Isyak (6) to Imsak…Isyak (8) as 24h `HH:mm` strings.
///
/// Imsak = Subuh − 10; Dhuha = Syuruk + 18.
/// Afternoon shift applies only to Zohor…Isyak (indices 4..=7 after expand).
pub fn expand_six_to_eight_24h(raw: [Hmm; 6]) -> [String; 8] {
    let subuh = raw[0];
    let syuruk = raw[1];
    let imsak = subuh.offset_minutes(-10);
    let dhuha = syuruk.offset_minutes(18);
    let eight = [imsak, subuh, syuruk, dhuha, raw[2], raw[3], raw[4], raw[5]];
    to_24h_sg_eight(eight)
}

/// Singapore 24h conversion for eight columns (Imsak…Isyak).
/// Indices 0..=3 never +12; 4..=7 +12 when hour &lt; 12.
pub fn to_24h_sg_eight(times: [Hmm; 8]) -> [String; 8] {
    let mut out: [String; 8] = Default::default();
    for (i, t) in times.iter().enumerate() {
        let mut h = t.hour;
        if i >= 4 && h < 12 {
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
        let got = expand_six_to_eight_24h(six);
        assert_eq!(
            got.map(|s| s),
            ["05:34", "05:44", "07:08", "07:26", "13:10", "16:34", "19:11", "20:25",]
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
        let got = expand_six_to_eight_24h(six);
        assert_eq!(got[2], "06:53"); // Syuruk morning, not shifted
        assert_eq!(got[3], "07:11"); // Dhuha = 6:53+18
        assert_eq!(got[4], "12:56"); // Zohor 12
        assert_eq!(got[6], "18:56"); // Maghrib hour 6 → PM
    }

    #[test]
    fn column_shift_not_hour_threshold() {
        // Syuruk hour 6 stays morning; Maghrib hour 6 becomes 18:xx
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
        assert_eq!(s[2], "06:53");
        assert_eq!(s[6], "18:56");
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
        assert!(err.to_string().contains("conflicting"));
    }

    #[test]
    fn extract_from_full_fixture_january() {
        let Some(text) = full_year_fixture() else {
            eprintln!("skip: singapore fixture missing");
            return;
        };
        let rows = extract_month(&text, 1).unwrap();
        assert_eq!(rows.len(), 31);
        assert_eq!(rows[0].hijri, "11 Rejab 1447");
        assert_eq!(rows[0].times_24h[0], "05:34");
        assert_eq!(rows[0].times_24h[1], "05:44");
        assert_eq!(rows[0].times_24h[2], "07:08");
        assert_eq!(rows[0].times_24h[3], "07:26");
        assert_eq!(rows[0].times_24h[4], "13:10");
        assert_eq!(rows[0].times_24h[5], "16:34");
        assert_eq!(rows[0].times_24h[6], "19:11");
        assert_eq!(rows[0].times_24h[7], "20:25");
        assert_eq!(rows[0].date_mmddyyyy, "01/01/2026");
    }

    #[test]
    fn extract_july_and_december_anchors() {
        let Some(text) = full_year_fixture() else {
            eprintln!("skip: singapore fixture missing");
            return;
        };
        let jul = extract_month(&text, 7).unwrap();
        assert_eq!(jul[0].hijri, "15 Muharram 1448");
        assert_eq!(jul[0].times_24h[0], "05:30"); // imsak
        assert_eq!(jul[0].times_24h[1], "05:40");
        assert_eq!(jul[0].times_24h[3], "07:22"); // dhuha 7:04+18
        assert_eq!(jul[0].times_24h[4], "13:10");

        let dec = extract_month(&text, 12).unwrap();
        assert_eq!(dec[0].times_24h[4], "12:56");
        assert_eq!(dec[0].times_24h[2], "06:53");
        assert_eq!(dec[0].times_24h[6], "18:56");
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
