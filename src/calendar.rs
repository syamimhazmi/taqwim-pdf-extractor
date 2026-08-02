//! Gregorian calendar helpers for the Taqwim year.

use crate::model::TAQWIM_YEAR;

/// Days in a Gregorian month for the Taqwim edition year (non-leap 2026).
pub fn days_in_month(year: i32, month: u32) -> usize {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Convenience: days in month for the supported Taqwim year.
pub fn days_in_taqwim_month(month: u32) -> usize {
    days_in_month(TAQWIM_YEAR, month)
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn february_2026_is_28() {
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_taqwim_month(2), 28);
    }

    #[test]
    fn thirty_one_day_months() {
        for m in [1u32, 3, 5, 7, 8, 10, 12] {
            assert_eq!(days_in_taqwim_month(m), 31, "month {m}");
        }
    }

    #[test]
    fn thirty_day_months() {
        for m in [4u32, 6, 9, 11] {
            assert_eq!(days_in_taqwim_month(m), 30, "month {m}");
        }
    }

    #[test]
    fn invalid_month_zero() {
        assert_eq!(days_in_month(2026, 0), 0);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn leap_february() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
    }
}
