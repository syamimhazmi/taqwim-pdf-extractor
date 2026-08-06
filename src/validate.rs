//! Post-extraction checks for known anchors and structural invariants.

use crate::calendar::days_in_taqwim_month;
use crate::error::ExtractError;
use crate::model::{Country, DayRow};
use crate::times::Hmm;

/// Validate row count and country-specific anchors.
pub fn validate_month(month: u32, rows: &[DayRow], country: Country) -> Result<(), ExtractError> {
    let n = days_in_taqwim_month(month);
    if rows.len() != n {
        return Err(ExtractError::msg(format!(
            "row count {} != {n}",
            rows.len()
        )));
    }
    match country {
        Country::Brunei => check_brunei_anchors(month, rows)?,
        Country::Singapore => check_singapore_anchors(month, rows)?,
    }
    Ok(())
}

fn check_brunei_anchors(month: u32, rows: &[DayRow]) -> Result<(), ExtractError> {
    match month {
        1 => {
            let r = &rows[0];
            expect_hijri(r, "11 Rejab 1447", "Jan 1")?;
            expect_times(
                r,
                [
                    Hmm::new(4, 55),
                    Hmm::new(5, 5),
                    Hmm::new(6, 28),
                    Hmm::new(6, 52),
                    Hmm::new(12, 25),
                    Hmm::new(15, 46),
                    Hmm::new(18, 19),
                    Hmm::new(19, 34),
                ],
                "Jan 1",
            )?;
        }
        2 => {
            let r = &rows[18]; // day 19
            expect_hijri(r, "1 Ramadhan 1447", "Feb 19")?;
        }
        7 => {
            let r = &rows[0];
            expect_hijri(r, "15 Muharram 1448", "Jul 1")?;
            expect_times(
                r,
                [
                    Hmm::new(4, 37),
                    Hmm::new(4, 47),
                    Hmm::new(6, 12),
                    Hmm::new(6, 36),
                    Hmm::new(12, 25),
                    Hmm::new(15, 51),
                    Hmm::new(18, 36),
                    Hmm::new(19, 52),
                ],
                "Jul 1",
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn check_singapore_anchors(month: u32, rows: &[DayRow]) -> Result<(), ExtractError> {
    match month {
        1 => {
            let r = &rows[0];
            expect_hijri(r, "11 Rejab 1447", "SG Jan 1")?;
            expect_times(
                r,
                [
                    Hmm::new(5, 34),
                    Hmm::new(5, 44),
                    Hmm::new(7, 8),
                    Hmm::new(7, 26),
                    Hmm::new(13, 10),
                    Hmm::new(16, 34),
                    Hmm::new(19, 11),
                    Hmm::new(20, 25),
                ],
                "SG Jan 1",
            )?;
        }
        7 => {
            let r = &rows[0];
            expect_hijri(r, "15 Muharram 1448", "SG Jul 1")?;
            expect_times(
                r,
                [
                    Hmm::new(5, 30),
                    Hmm::new(5, 40),
                    Hmm::new(7, 4),
                    Hmm::new(7, 22),
                    Hmm::new(13, 10),
                    Hmm::new(16, 35),
                    Hmm::new(19, 15),
                    Hmm::new(20, 30),
                ],
                "SG Jul 1",
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn expect_hijri(row: &DayRow, expected: &str, label: &str) -> Result<(), ExtractError> {
    let got = row.hijri_display();
    if got != expected {
        return Err(ExtractError::msg(format!("{label} hijri got {got}")));
    }
    Ok(())
}

fn expect_times(row: &DayRow, expected: [Hmm; 8], label: &str) -> Result<(), ExtractError> {
    if row.times != expected {
        return Err(ExtractError::msg(format!(
            "{label} times got {:?}",
            row.times.map(|t| t.format_24h())
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hijri::HijriDate;
    use crate::model::DayRow;

    fn hijri(day: u32, month_idx: usize, year: u32) -> HijriDate {
        HijriDate {
            day,
            month_idx,
            year,
        }
    }

    fn times(vals: [(u8, u8); 8]) -> [Hmm; 8] {
        vals.map(|(h, m)| Hmm::new(h, m))
    }

    fn dummy_row(day: u8, hijri_d: HijriDate, t: [(u8, u8); 8]) -> DayRow {
        DayRow::new(2026, 1, day, hijri_d, times(t))
    }

    const BN_JAN: [(u8, u8); 8] = [
        (4, 55),
        (5, 5),
        (6, 28),
        (6, 52),
        (12, 25),
        (15, 46),
        (18, 19),
        (19, 34),
    ];

    #[test]
    fn rejects_wrong_row_count() {
        let err = validate_month(1, &[], Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("row count"));
    }

    #[test]
    fn accepts_january_anchor() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    if d == 1 {
                        hijri(11, 6, 1447)
                    } else {
                        hijri(12, 6, 1447)
                    },
                    BN_JAN,
                )
            })
            .collect();
        validate_month(1, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_january_hijri() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| dummy_row(d, hijri(1, 0, 1447), BN_JAN))
            .collect();
        let err = validate_month(1, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn rejects_bad_january_times() {
        let bad = [
            (0, 0),
            (5, 5),
            (6, 28),
            (6, 52),
            (12, 25),
            (15, 46),
            (18, 19),
            (19, 34),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    if d == 1 {
                        hijri(11, 6, 1447)
                    } else {
                        hijri(12, 6, 1447)
                    },
                    bad,
                )
            })
            .collect();
        let err = validate_month(1, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("times"));
    }

    #[test]
    fn accepts_july_anchor() {
        let jul_t = [
            (4, 37),
            (4, 47),
            (6, 12),
            (6, 36),
            (12, 25),
            (15, 51),
            (18, 36),
            (19, 52),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    7,
                    d,
                    if d == 1 {
                        hijri(15, 0, 1448)
                    } else {
                        hijri(16, 0, 1448)
                    },
                    times(jul_t),
                )
            })
            .collect();
        validate_month(7, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_july_hijri() {
        let jul_t = [
            (4, 37),
            (4, 47),
            (6, 12),
            (6, 36),
            (12, 25),
            (15, 51),
            (18, 36),
            (19, 52),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| DayRow::new(2026, 7, d, hijri(1, 0, 1447), times(jul_t)))
            .collect();
        let err = validate_month(7, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn accepts_february_ramadhan_anchor() {
        let t = [
            (5, 0),
            (5, 10),
            (6, 30),
            (6, 50),
            (12, 30),
            (15, 50),
            (18, 30),
            (19, 40),
        ];
        let rows: Vec<DayRow> = (1..=28)
            .map(|d| {
                DayRow::new(
                    2026,
                    2,
                    d,
                    if d == 19 {
                        hijri(1, 8, 1447) // Ramadhan
                    } else {
                        hijri(d as u32, 7, 1447) // Sya'ban-ish placeholder
                    },
                    times(t),
                )
            })
            .collect();
        validate_month(2, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_february_ramadhan() {
        let t = [
            (5, 0),
            (5, 10),
            (6, 30),
            (6, 50),
            (12, 30),
            (15, 50),
            (18, 30),
            (19, 40),
        ];
        let rows: Vec<DayRow> = (1..=28)
            .map(|d| DayRow::new(2026, 2, d, hijri(1, 0, 1447), times(t)))
            .collect();
        let err = validate_month(2, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn accepts_singapore_january() {
        let sg = [
            (5, 34),
            (5, 44),
            (7, 8),
            (7, 26),
            (13, 10),
            (16, 34),
            (19, 11),
            (20, 25),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    1,
                    d,
                    if d == 1 {
                        hijri(11, 6, 1447)
                    } else {
                        hijri(12, 6, 1447)
                    },
                    times(sg),
                )
            })
            .collect();
        validate_month(1, &rows, Country::Singapore).unwrap();
    }

    #[test]
    fn singapore_rejects_brunei_times() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| dummy_row(d, hijri(11, 6, 1447), BN_JAN))
            .collect();
        let err = validate_month(1, &rows, Country::Singapore).unwrap_err();
        assert!(err.to_string().contains("times"));
    }

    #[test]
    fn accepts_singapore_july_anchor() {
        let sg_jul = [
            (5, 30),
            (5, 40),
            (7, 4),
            (7, 22),
            (13, 10),
            (16, 35),
            (19, 15),
            (20, 30),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    7,
                    d,
                    if d == 1 {
                        hijri(15, 0, 1448)
                    } else {
                        hijri(16, 0, 1448)
                    },
                    times(sg_jul),
                )
            })
            .collect();
        validate_month(7, &rows, Country::Singapore).unwrap();
    }

    #[test]
    fn rejects_bad_singapore_july_times() {
        let bad = [
            (0, 0),
            (5, 40),
            (7, 4),
            (7, 22),
            (13, 10),
            (16, 35),
            (19, 15),
            (20, 30),
        ];
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    7,
                    d,
                    if d == 1 {
                        hijri(15, 0, 1448)
                    } else {
                        hijri(16, 0, 1448)
                    },
                    times(bad),
                )
            })
            .collect();
        let err = validate_month(7, &rows, Country::Singapore).unwrap_err();
        assert!(err.to_string().contains("times"));
    }
}
