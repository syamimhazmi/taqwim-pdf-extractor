//! Use-case: extract one Gregorian month of prayer times from PDF text.
//!
//! Depends on pure parse / order / hijri / singapore modules — not on CLI, paths, or exporters.

use crate::calendar::days_in_taqwim_month;
use crate::error::ExtractError;
use crate::hijri::walk_hijri;
use crate::model::{Country, DayRow, TAQWIM_YEAR};
use crate::order::recover_day_times;
use crate::parse::{
    date_extract_order, is_identity_date_order, parse_date_rows, parse_month_times,
    split_month_sections,
};
use crate::singapore;
use crate::times::{to_24h_strings, Hmm};
use crate::validate::validate_month;

/// Detect country from distinctive PDF text markers.
pub fn detect_country(full_text: &str) -> Result<Country, ExtractError> {
    let sg = full_text.contains("PRAYER TIMES FOR SINGAPORE");
    let bn = full_text.contains("Waktu Sembahyang dan Imsak");
    match (sg, bn) {
        (true, false) => Ok(Country::Singapore),
        (false, true) => Ok(Country::Brunei),
        (true, true) => Err(ExtractError::msg(
            "could not auto-detect country: PDF matches both Brunei and Singapore markers; pass --country",
        )),
        (false, false) => Err(ExtractError::msg(
            "could not auto-detect country: no Brunei or Singapore markers found; pass --country",
        )),
    }
}

/// Extract and validate one month (1–12) for the given country layout.
pub fn extract_month(
    full_text: &str,
    month: u32,
    country: Country,
) -> Result<Vec<DayRow>, ExtractError> {
    if !(1..=12).contains(&month) {
        return Err(ExtractError::msg(format!(
            "month must be 1–12, got {month}"
        )));
    }

    let rows = match country {
        Country::Brunei => extract_brunei(full_text, month)?,
        Country::Singapore => singapore::extract_month(full_text, month)?,
    };
    validate_month(month, &rows, country)?;
    Ok(rows)
}

fn extract_brunei(full_text: &str, month: u32) -> Result<Vec<DayRow>, ExtractError> {
    let sections = split_month_sections(full_text)?;
    if sections.len() != 12 {
        return Err(ExtractError::msg(format!(
            "expected 12 month sections, got {}",
            sections.len()
        )));
    }

    let hijri_for_month = hijri_labels_through(&sections, month)?;
    let by_day = recover_times_through(&sections, month)?;

    let n = days_in_taqwim_month(month);
    let year = TAQWIM_YEAR as u16;
    let mut rows = Vec::with_capacity(n);
    for day in 1..=n {
        let times = to_24h_strings(&by_day[day - 1]);
        let hijri = hijri_for_month[day - 1].format_display();
        rows.push(DayRow::new(year, month as u8, day as u8, hijri, times));
    }
    Ok(rows)
}

/// Hijri display dates for each day of `through_month`, walking from January.
fn hijri_labels_through(
    sections: &[String],
    through_month: u32,
) -> Result<Vec<crate::hijri::HijriDate>, ExtractError> {
    let mut hijri_days_by_month: Vec<Vec<u32>> = Vec::with_capacity(through_month as usize);
    for m in 1..=through_month {
        let n = days_in_taqwim_month(m) as u32;
        let map = parse_date_rows(&sections[(m - 1) as usize], TAQWIM_YEAR, m, n)?;
        let days: Vec<u32> = (1..=n)
            .map(|d| {
                map.get(&d)
                    .map(|(h, _)| *h)
                    .ok_or_else(|| ExtractError::msg(format!("missing hijri day map for {m}/{d}")))
            })
            .collect::<Result<_, _>>()?;
        hijri_days_by_month.push(days);
    }
    let walk = walk_hijri(&hijri_days_by_month, through_month)?;
    Ok(walk[(through_month - 1) as usize].clone())
}

/// Time rows for `through_month`, chaining continuity from January.
fn recover_times_through(
    sections: &[String],
    through_month: u32,
) -> Result<Vec<[Hmm; 8]>, ExtractError> {
    let mut prev_last: Option<[Hmm; 8]> = None;
    let mut by_day = Vec::new();
    for m in 1..=through_month {
        let mn = days_in_taqwim_month(m);
        let section = &sections[(m - 1) as usize];
        let mut time_rows = parse_month_times(section)?;
        if time_rows.len() > mn {
            time_rows.truncate(mn);
        } else if time_rows.len() < mn {
            return Err(ExtractError::msg(format!(
                "month {m}: expected {mn} time rows, got {}",
                time_rows.len()
            )));
        }
        let dorder = date_extract_order(section, mn as u32)?;
        let date_id = is_identity_date_order(&dorder);
        by_day = recover_day_times(m, time_rows, prev_last, date_id)?;
        prev_last = by_day.last().copied();
    }
    Ok(by_day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_singapore() {
        let t = "PRAYER TIMES FOR SINGAPORE\nYEAR 2026\n";
        assert_eq!(detect_country(t).unwrap(), Country::Singapore);
    }

    #[test]
    fn detect_brunei() {
        let t = "Waktu Sembahyang dan Imsak for Muara";
        assert_eq!(detect_country(t).unwrap(), Country::Brunei);
    }

    #[test]
    fn detect_both_errors() {
        let t = "PRAYER TIMES FOR SINGAPORE\nWaktu Sembahyang dan Imsak";
        assert!(detect_country(t).unwrap_err().to_string().contains("both"));
    }

    #[test]
    fn detect_neither_errors() {
        let t = "random pdf text";
        assert!(detect_country(t)
            .unwrap_err()
            .to_string()
            .contains("pass --country"));
    }
}
