//! Post-extraction checks for known anchors and structural invariants.

use crate::calendar::days_in_taqwim_month;
use crate::error::ExtractError;
use crate::model::{Country, DayRow};

/// Validate row count, non-empty times, and country-specific anchors.
pub fn validate_month(month: u32, rows: &[DayRow], country: Country) -> Result<(), ExtractError> {
    let n = days_in_taqwim_month(month);
    if rows.len() != n {
        return Err(ExtractError::msg(format!(
            "row count {} != {n}",
            rows.len()
        )));
    }
    for (i, r) in rows.iter().enumerate() {
        for t in &r.times_24h {
            if t.is_empty() {
                return Err(ExtractError::msg(format!("blank time on day {}", i + 1)));
            }
        }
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
                    "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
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
                    "04:37", "04:47", "06:12", "06:36", "12:25", "15:51", "18:36", "19:52",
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
            // Same Hijri as Brunei Taqwim for 2026-01-01
            expect_hijri(r, "11 Rejab 1447", "SG Jan 1")?;
            expect_times(
                r,
                [
                    "05:34", "05:44", "07:08", "07:26", "13:10", "16:34", "19:11", "20:25",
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
                    "05:30", "05:40", "07:04", "07:22", "13:10", "16:35", "19:15", "20:30",
                ],
                "SG Jul 1",
            )?;
        }
        _ => {}
    }
    Ok(())
}

fn expect_hijri(row: &DayRow, expected: &str, label: &str) -> Result<(), ExtractError> {
    if row.hijri != expected {
        return Err(ExtractError::msg(format!(
            "{label} hijri got {}",
            row.hijri
        )));
    }
    Ok(())
}

fn expect_times(row: &DayRow, expected: [&str; 8], label: &str) -> Result<(), ExtractError> {
    let exp = expected.map(|s| s.to_string());
    if row.times_24h != exp {
        return Err(ExtractError::msg(format!(
            "{label} times got {:?}",
            row.times_24h
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DayRow;

    fn dummy_row(day: u8, hijri: &str, times: [&str; 8]) -> DayRow {
        DayRow::new(
            2026,
            1,
            day,
            hijri.to_string(),
            times.map(|s| s.to_string()),
        )
    }

    #[test]
    fn rejects_wrong_row_count() {
        let err = validate_month(1, &[], Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("row count"));
    }

    #[test]
    fn rejects_blank_time() {
        let mut rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    "11 Rejab 1447",
                    [
                        "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
                    ],
                )
            })
            .collect();
        rows[0].times_24h[0] = String::new();
        let err = validate_month(1, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("blank time"));
    }

    #[test]
    fn accepts_january_anchor() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    if d == 1 {
                        "11 Rejab 1447"
                    } else {
                        "12 Rejab 1447"
                    },
                    [
                        "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
                    ],
                )
            })
            .collect();
        validate_month(1, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_january_hijri() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    "wrong",
                    [
                        "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
                    ],
                )
            })
            .collect();
        let err = validate_month(1, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn rejects_bad_january_times() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    if d == 1 {
                        "11 Rejab 1447"
                    } else {
                        "12 Rejab 1447"
                    },
                    [
                        "00:00", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
                    ],
                )
            })
            .collect();
        let err = validate_month(1, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("times"));
    }

    #[test]
    fn accepts_july_anchor() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    7,
                    d,
                    if d == 1 {
                        "15 Muharram 1448".into()
                    } else {
                        "16 Muharram 1448".into()
                    },
                    [
                        "04:37".into(),
                        "04:47".into(),
                        "06:12".into(),
                        "06:36".into(),
                        "12:25".into(),
                        "15:51".into(),
                        "18:36".into(),
                        "19:52".into(),
                    ],
                )
            })
            .collect();
        validate_month(7, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_july_hijri() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    7,
                    d,
                    "wrong".into(),
                    [
                        "04:37".into(),
                        "04:47".into(),
                        "06:12".into(),
                        "06:36".into(),
                        "12:25".into(),
                        "15:51".into(),
                        "18:36".into(),
                        "19:52".into(),
                    ],
                )
            })
            .collect();
        let err = validate_month(7, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn accepts_february_ramadhan_anchor() {
        let rows: Vec<DayRow> = (1..=28)
            .map(|d| {
                DayRow::new(
                    2026,
                    2,
                    d,
                    if d == 19 {
                        "1 Ramadhan 1447".into()
                    } else {
                        format!("{d} Sya'ban 1447")
                    },
                    [
                        "05:00".into(),
                        "05:10".into(),
                        "06:30".into(),
                        "06:50".into(),
                        "12:30".into(),
                        "15:50".into(),
                        "18:30".into(),
                        "19:40".into(),
                    ],
                )
            })
            .collect();
        validate_month(2, &rows, Country::Brunei).unwrap();
    }

    #[test]
    fn rejects_bad_february_ramadhan() {
        let rows: Vec<DayRow> = (1..=28)
            .map(|d| {
                DayRow::new(
                    2026,
                    2,
                    d,
                    "not ramadhan".into(),
                    [
                        "05:00".into(),
                        "05:10".into(),
                        "06:30".into(),
                        "06:50".into(),
                        "12:30".into(),
                        "15:50".into(),
                        "18:30".into(),
                        "19:40".into(),
                    ],
                )
            })
            .collect();
        let err = validate_month(2, &rows, Country::Brunei).unwrap_err();
        assert!(err.to_string().contains("hijri"));
    }

    #[test]
    fn accepts_singapore_january() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                DayRow::new(
                    2026,
                    1,
                    d,
                    if d == 1 {
                        "11 Rejab 1447".into()
                    } else {
                        "12 Rejab 1447".into()
                    },
                    [
                        "05:34".into(),
                        "05:44".into(),
                        "07:08".into(),
                        "07:26".into(),
                        "13:10".into(),
                        "16:34".into(),
                        "19:11".into(),
                        "20:25".into(),
                    ],
                )
            })
            .collect();
        validate_month(1, &rows, Country::Singapore).unwrap();
    }

    #[test]
    fn singapore_rejects_brunei_times() {
        let rows: Vec<DayRow> = (1..=31)
            .map(|d| {
                dummy_row(
                    d,
                    "11 Rejab 1447",
                    [
                        "04:55", "05:05", "06:28", "06:52", "12:25", "15:46", "18:19", "19:34",
                    ],
                )
            })
            .collect();
        let err = validate_month(1, &rows, Country::Singapore).unwrap_err();
        assert!(err.to_string().contains("times"));
    }
}
