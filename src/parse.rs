//! Parse Taqwim page text into time rows and date labels.

use crate::digits::{parse_u32_digits, DigitError};
use crate::times::{collect_time_rows, Hmm, TimeError};
use chrono::{Datelike, NaiveDate, Weekday};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error(transparent)]
    Time(#[from] TimeError),
    #[error(transparent)]
    Digit(#[from] DigitError),
    #[error("date parse: {0}")]
    Date(String),
    #[error("weekday mismatch on {date}: pdf={pdf:?} calendar={cal:?}")]
    Weekday {
        date: String,
        pdf: String,
        cal: String,
    },
    #[error("duplicate gregorian day {day} with conflicting hijri")]
    Conflict { day: u32 },
    #[error("missing gregorian days in month {month}: {missing:?}")]
    MissingDays { month: u32, missing: Vec<u32> },
    #[error("expected 12 month sections after Waktu split, got {0}")]
    Sections(usize),
}

/// Malay weekday → chrono Weekday (Mon=Isnin).
fn malay_weekday(s: &str) -> Option<Weekday> {
    match s {
        "Isnin" => Some(Weekday::Mon),
        "Selasa" => Some(Weekday::Tue),
        "Rabu" => Some(Weekday::Wed),
        "Khamis" => Some(Weekday::Thu),
        "Jumaat" => Some(Weekday::Fri),
        "Sabtu" => Some(Weekday::Sat),
        "Ahad" => Some(Weekday::Sun),
        _ => None,
    }
}

fn weekday_name(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Isnin",
        Weekday::Tue => "Selasa",
        Weekday::Wed => "Rabu",
        Weekday::Thu => "Khamis",
        Weekday::Fri => "Jumaat",
        Weekday::Sat => "Sabtu",
        Weekday::Sun => "Ahad",
    }
}

/// Split full PDF text into 12 month schedule bodies (Jan=0).
pub fn split_month_sections(full_text: &str) -> Result<Vec<String>, ParseError> {
    let marker = "Waktu Sembahyang dan Imsak";
    let parts: Vec<&str> = full_text.split(marker).collect();
    // parts[0] is preamble; parts[1..=12] are months
    if parts.len() < 13 {
        return Err(ParseError::Sections(parts.len().saturating_sub(1)));
    }
    Ok(parts[1..=12].iter().map(|s| (*s).to_string()).collect())
}

pub fn parse_date_rows(
    text: &str,
    year: i32,
    month: u32,
    n_days: u32,
) -> Result<BTreeMap<u32, (u32, Weekday)>, ParseError> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?m)^\s*(\d{1,2})\s+(Isnin|Selasa|Rabu|Khamis|Jumaat|Sabtu|Ahad)\s+(\S+)\s*$")
            .unwrap()
    });

    let mut map: BTreeMap<u32, (u32, Weekday)> = BTreeMap::new();
    for cap in re.captures_iter(text) {
        let gday: u32 = cap[1]
            .parse()
            .map_err(|_| ParseError::Date(format!("bad gday {}", &cap[1])))?;
        if gday < 1 || gday > n_days {
            continue;
        }
        let wname = &cap[2];
        let w =
            malay_weekday(wname).ok_or_else(|| ParseError::Date(format!("bad weekday {wname}")))?;
        let hijri_day = parse_u32_digits(&cap[3])?;

        if let Some((prev_h, prev_w)) = map.get(&gday) {
            if *prev_h != hijri_day || *prev_w != w {
                return Err(ParseError::Conflict { day: gday });
            }
        } else {
            map.insert(gday, (hijri_day, w));
        }

        let date = NaiveDate::from_ymd_opt(year, month, gday)
            .ok_or_else(|| ParseError::Date(format!("invalid {year}-{month}-{gday}")))?;
        if date.weekday() != w {
            return Err(ParseError::Weekday {
                date: date.to_string(),
                pdf: wname.to_string(),
                cal: weekday_name(date.weekday()).to_string(),
            });
        }
    }

    let missing: Vec<u32> = (1..=n_days).filter(|d| !map.contains_key(d)).collect();
    if !missing.is_empty() {
        return Err(ParseError::MissingDays { month, missing });
    }
    Ok(map)
}

pub fn parse_month_times(text: &str) -> Result<Vec<[Hmm; 8]>, TimeError> {
    collect_time_rows(text)
}

/// Gregorian day numbers in extract order from date lines.
pub fn date_extract_order(text: &str, n_days: u32) -> Result<Vec<u32>, ParseError> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?m)^\s*(\d{1,2})\s+(Isnin|Selasa|Rabu|Khamis|Jumaat|Sabtu|Ahad)\s+").unwrap()
    });
    let mut order = Vec::new();
    for cap in re.captures_iter(text) {
        let gday: u32 = cap[1]
            .parse()
            .map_err(|_| ParseError::Date(format!("bad gday {}", &cap[1])))?;
        if (1..=n_days).contains(&gday) {
            order.push(gday);
        }
    }
    if order.len() != n_days as usize {
        return Err(ParseError::Date(format!(
            "date order len {} != {n_days}",
            order.len()
        )));
    }
    Ok(order)
}

pub fn is_identity_date_order(order: &[u32]) -> bool {
    order.iter().enumerate().all(|(i, d)| *d as usize == i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_line_mixed_digits() {
        // 2026-07-01 is Wednesday = Rabu; hijri day 15 as PUA digits
        let text = "1 Rabu \u{F031}\u{F035}\n";
        let map = parse_date_rows(text, 2026, 7, 1).unwrap();
        assert_eq!(map.get(&1).unwrap().0, 15);
    }
}
