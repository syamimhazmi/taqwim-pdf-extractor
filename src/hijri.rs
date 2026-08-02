//! Hijri month names and global walk from 2026-01-01.

use thiserror::Error;

/// Canonical Hijri month display names (12-month cycle).
/// Note: list may also spell month 7 as "Rajab" elsewhere; output uses "Rejab".
pub const HIJRI_MONTHS: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabiulawal",
    "Rabiulakhir",
    "Jamadilawal",
    "Jamadilakhir",
    "Rejab",
    "Sya'ban",
    "Ramadhan",
    "Syawal",
    "Zulkaedah",
    "Zulhijjah",
];

/// Seed: 2026-01-01 = 11 Rejab 1447 → month index 6 (0-based).
pub const SEED_HIJRI_DAY: u32 = 11;
pub const SEED_HIJRI_MONTH_IDX: usize = 6; // Rejab
pub const SEED_HIJRI_YEAR: u32 = 1447;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HijriDate {
    pub day: u32,
    pub month_idx: usize,
    pub year: u32,
}

impl HijriDate {
    pub fn format_display(&self) -> String {
        format!(
            "{} {} {}",
            self.day, HIJRI_MONTHS[self.month_idx], self.year
        )
    }
}

#[derive(Debug, Error)]
pub enum HijriError {
    #[error("hijri day map missing gregorian day {0}")]
    MissingDay(u32),
    #[error("seed mismatch: expected day {expected}, got {got}")]
    SeedMismatch { expected: u32, got: u32 },
    #[error("empty year walk")]
    Empty,
}

/// `hijri_days_by_month[m-1][d-1] = hijri day number for that Gregorian day`.
/// Walk from Jan 1 through end of `through_month` (1..=12).
pub fn walk_hijri(
    hijri_days_by_month: &[Vec<u32>],
    through_month: u32,
) -> Result<Vec<Vec<HijriDate>>, HijriError> {
    if hijri_days_by_month.is_empty() {
        return Err(HijriError::Empty);
    }
    let first = hijri_days_by_month[0]
        .first()
        .copied()
        .ok_or(HijriError::MissingDay(1))?;
    if first != SEED_HIJRI_DAY {
        return Err(HijriError::SeedMismatch {
            expected: SEED_HIJRI_DAY,
            got: first,
        });
    }

    let mut cur_month = SEED_HIJRI_MONTH_IDX;
    let mut cur_year = SEED_HIJRI_YEAR;
    let mut prev_day: Option<u32> = None;
    let mut out: Vec<Vec<HijriDate>> = Vec::new();

    for m in 1..=through_month {
        let days = &hijri_days_by_month[(m - 1) as usize];
        let mut month_out = Vec::with_capacity(days.len());
        for (i, &hd) in days.iter().enumerate() {
            if let Some(p) = prev_day {
                if hd < p {
                    // advance hijri month
                    if cur_month == 11 {
                        cur_month = 0;
                        cur_year += 1;
                    } else {
                        cur_month += 1;
                    }
                }
            }
            month_out.push(HijriDate {
                day: hd,
                month_idx: cur_month,
                year: cur_year,
            });
            prev_day = Some(hd);
            let _gday = i + 1;
        }
        out.push(month_out);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_formats() {
        let h = HijriDate {
            day: 15,
            month_idx: 0,
            year: 1448,
        };
        assert_eq!(h.format_display(), "15 Muharram 1448");
    }
}
