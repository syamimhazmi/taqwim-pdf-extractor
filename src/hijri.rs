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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Hijri day-of-month numbers for each Gregorian day of 2026, as published in
/// the Brunei Taqwim (source of truth for this edition). Singapore uses the
/// same map so both countries share identical Hijri labels for a Gregorian date.
pub const TAQWIM_2026_HIJRI_DAY_NUMBERS: [&[u32]; 12] = [
    &[
        11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5,
        6, 7, 8, 9, 10, 11, 12,
    ],
    &[
        13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6,
        7, 8, 9, 10,
    ],
    &[
        11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4,
        5, 6, 7, 8, 9, 10, 11,
    ],
    &[
        12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5, 6,
        7, 8, 9, 10, 11, 12,
    ],
    &[
        13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5, 6, 7, 8,
        9, 10, 11, 12, 13, 14,
    ],
    &[
        15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6, 7, 8, 9,
        10, 11, 12, 13, 14,
    ],
    &[
        15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
        11, 12, 13, 14, 15, 16,
    ],
    &[
        17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
        13, 14, 15, 16, 17, 18,
    ],
    &[
        19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
        14, 15, 16, 17, 18,
    ],
    &[
        19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
        15, 16, 17, 18, 19, 20,
    ],
    &[
        21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
        16, 17, 18, 19, 20,
    ],
    &[
        21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
        16, 17, 18, 19, 20, 21,
    ],
];

/// Hijri labels for every day of `month` (1–12) using the Brunei Taqwim 2026 map.
pub fn taqwim_2026_hijri_for_month(month: u32) -> Result<Vec<HijriDate>, HijriError> {
    if !(1..=12).contains(&month) {
        return Err(HijriError::Empty);
    }
    let maps: Vec<&[u32]> = TAQWIM_2026_HIJRI_DAY_NUMBERS[..month as usize].to_vec();
    walk_hijri(&maps, month)
}

/// `hijri_days_by_month[m-1][d-1] = hijri day number for that Gregorian day`.
/// Walk from Jan 1 through end of `through_month` (1..=12); returns **only** that month.
pub fn walk_hijri(
    hijri_days_by_month: &[&[u32]],
    through_month: u32,
) -> Result<Vec<HijriDate>, HijriError> {
    if hijri_days_by_month.is_empty() || through_month == 0 {
        return Err(HijriError::Empty);
    }
    if hijri_days_by_month.len() < through_month as usize {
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
    let mut month_out = Vec::new();

    for m in 1..=through_month {
        let days = hijri_days_by_month[(m - 1) as usize];
        month_out = Vec::with_capacity(days.len());
        for &hd in days {
            if let Some(p) = prev_day {
                // Strict drop (hd < prev) advances the month; equal days stay put.
                if hd < p {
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
        }
    }
    Ok(month_out)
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

    #[test]
    fn walk_seed_and_month_roll() {
        // Jan: 11,12,13 then drop to 1 → advance month
        let days: &[&[u32]] = &[&[11, 12, 13, 1, 2]];
        let walk = walk_hijri(days, 1).unwrap();
        assert_eq!(walk[0].format_display(), "11 Rejab 1447");
        assert_eq!(walk[3].month_idx, SEED_HIJRI_MONTH_IDX + 1); // Sya'ban
        assert_eq!(walk[3].day, 1);
    }

    #[test]
    fn equal_hijri_day_does_not_roll_month() {
        // 11, 11 must stay in Rejab; only a strict drop advances.
        let days: &[&[u32]] = &[&[11, 11, 12]];
        let walk = walk_hijri(days, 1).unwrap();
        assert_eq!(walk[0].month_idx, SEED_HIJRI_MONTH_IDX);
        assert_eq!(walk[1].month_idx, SEED_HIJRI_MONTH_IDX);
        assert_eq!(walk[1].day, 11);
        assert_eq!(walk[2].month_idx, SEED_HIJRI_MONTH_IDX);
    }

    #[test]
    fn seed_mismatch() {
        let days: &[&[u32]] = &[&[10]];
        let err = walk_hijri(days, 1).unwrap_err();
        assert!(matches!(err, HijriError::SeedMismatch { .. }));
    }

    #[test]
    fn empty_walk() {
        let err = walk_hijri(&[], 1).unwrap_err();
        assert!(matches!(err, HijriError::Empty));
    }

    #[test]
    fn through_month_zero_is_empty() {
        let days: &[&[u32]] = &[&[11, 12]];
        let err = walk_hijri(days, 0).unwrap_err();
        assert!(matches!(err, HijriError::Empty));
    }

    #[test]
    fn through_month_beyond_maps_is_empty() {
        let days: &[&[u32]] = &[&[11, 12]];
        let err = walk_hijri(days, 2).unwrap_err();
        assert!(matches!(err, HijriError::Empty));
    }

    #[test]
    fn two_month_walk_returns_second_month_only() {
        let jan: &[u32] = &[11, 12];
        let feb: &[u32] = &[13, 14];
        let maps: &[&[u32]] = &[jan, feb];
        let walk = walk_hijri(maps, 2).unwrap();
        assert_eq!(walk.len(), 2);
        assert_eq!(walk[0].day, 13);
        assert_eq!(walk[0].month_idx, SEED_HIJRI_MONTH_IDX);
    }

    #[test]
    fn year_rolls_after_zulhijjah() {
        // Seed 11 Rejab; successive high→1 drops advance month until Muharram 1448.
        let mut days = vec![11u32];
        for _ in 0..6 {
            days.push(30);
            days.push(1);
        }
        let slice: &[&[u32]] = &[&days];
        let walk = walk_hijri(slice, 1).unwrap();
        let last = walk.last().unwrap();
        assert_eq!(last.month_idx, 0); // Muharram
        assert_eq!(last.year, 1448);
    }

    #[test]
    fn embedded_taqwim_map_matches_known_anchors() {
        let jan = taqwim_2026_hijri_for_month(1).unwrap();
        assert_eq!(jan[0].format_display(), "11 Rejab 1447");
        let feb = taqwim_2026_hijri_for_month(2).unwrap();
        assert_eq!(feb[18].format_display(), "1 Ramadhan 1447");
        let jul = taqwim_2026_hijri_for_month(7).unwrap();
        assert_eq!(jul[0].format_display(), "15 Muharram 1448");
    }
}
