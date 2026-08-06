//! Recover Gregorian day → time row map when extract order is two-column.
//!
//! Single responsibility: map extract-order time rows onto calendar days.
//! Month lengths come from `calendar`; raw anchors are recovery constraints.

use crate::calendar::days_in_taqwim_month;
use crate::times::Hmm;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrderError {
    #[error("expected {expected} time rows, got {got}")]
    Count { expected: usize, got: usize },
    #[error("ambiguous time-row order for month {month} (top scores too close)")]
    Ambiguous { month: u32 },
    #[error("no valid time-row order for month {month}: {reason}")]
    None { month: u32, reason: String },
    #[error("anchor mismatch for {label}")]
    Anchor { label: String },
}

/// Known raw (pre-24h) anchors.
pub fn jan1_raw() -> [Hmm; 8] {
    hmm_row([
        [4, 55],
        [5, 5],
        [6, 28],
        [6, 52],
        [12, 25],
        [3, 46],
        [6, 19],
        [7, 34],
    ])
}

pub fn jul1_raw() -> [Hmm; 8] {
    hmm_row([
        [4, 37],
        [4, 47],
        [6, 12],
        [6, 36],
        [12, 25],
        [3, 51],
        [6, 36],
        [7, 52],
    ])
}

fn hmm_row(pairs: [[u8; 2]; 8]) -> [Hmm; 8] {
    pairs.map(|p| Hmm {
        hour: p[0],
        minute: p[1],
    })
}

/// Map: calendar day d (1-based) → index into extract rows.
fn day_to_extract_index(n: usize, kind: SplitKind) -> Vec<usize> {
    match kind {
        SplitKind::Identity => (0..n).collect(),
        SplitKind::HighThenLow { mid } => {
            let mut map = vec![0; n];
            let mut pos = 0;
            for day in (mid + 1)..=n {
                map[day - 1] = pos;
                pos += 1;
            }
            for day in 1..=mid {
                map[day - 1] = pos;
                pos += 1;
            }
            map
        }
        SplitKind::LowThenHigh { mid } => {
            let mut map = vec![0; n];
            let mut pos = 0;
            for day in 1..=mid {
                map[day - 1] = pos;
                pos += 1;
            }
            for day in (mid + 1)..=n {
                map[day - 1] = pos;
                pos += 1;
            }
            map
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplitKind {
    Identity,
    HighThenLow { mid: usize },
    LowThenHigh { mid: usize },
}

fn candidate_kinds(n: usize) -> Vec<SplitKind> {
    let mut kinds = vec![SplitKind::Identity];
    let mut mids = vec![n / 2, n.div_ceil(2)];
    if n >= 16 {
        mids.push(15);
        mids.push(14);
    }
    if n >= 15 {
        mids.push(15.min(n - 1));
    }
    for mid in mids {
        if mid == 0 || mid >= n {
            continue;
        }
        kinds.push(SplitKind::HighThenLow { mid });
        kinds.push(SplitKind::LowThenHigh { mid });
    }
    // Dedupe by kind identity (avoids allocating full day→index maps just for uniqueness).
    let mut uniq = Vec::new();
    for k in kinds {
        if !uniq.contains(&k) {
            uniq.push(k);
        }
    }
    uniq
}

fn smoothness(map: &[usize], rows: &[[Hmm; 8]]) -> i64 {
    let n = rows.len();
    let mut score = 0i64;
    for d in 1..n {
        let a = &rows[map[d - 1]];
        let b = &rows[map[d]];
        score += (a[0].total_minutes() - b[0].total_minutes()).abs() as i64;
        score += (a[3].total_minutes() - b[3].total_minutes()).abs() as i64; // Dhuha
        score += (a[6].total_minutes() - b[6].total_minutes()).abs() as i64; // Maghrib
    }
    score
}

fn continuity_penalty(day1: &[Hmm; 8], prev_last: Option<&[Hmm; 8]>) -> i64 {
    let Some(prev) = prev_last else {
        return 0;
    };
    let mut p = 0i64;
    for idx in [0usize, 3, 6] {
        // Imsak, Dhuha, Maghrib — should not jump more than ~15 min month-to-month
        let d = (day1[idx].total_minutes() - prev[idx].total_minutes()).abs() as i64;
        p += d * 3;
        if d > 20 {
            p += 200;
        }
    }
    p
}

fn monotonic_ok(row: &[Hmm; 8]) -> bool {
    let mut mins = [0i32; 8];
    for (i, t) in row.iter().enumerate() {
        let mut h = t.hour as i32;
        if i >= 5 && h < 12 {
            h += 12;
        }
        mins[i] = h * 60 + t.minute as i32;
    }
    mins.windows(2).all(|w| w[0] <= w[1])
}

/// Map each Gregorian day 1..=N to a time row.
/// `prev_last` = last day of previous month (raw times), for continuity scoring.
/// `date_order_identity` = true when date labels extract as 1..N (prefer identity for times).
pub fn recover_day_times(
    month: u32,
    rows: Vec<[Hmm; 8]>,
    prev_last: Option<[Hmm; 8]>,
    date_order_identity: bool,
) -> Result<Vec<[Hmm; 8]>, OrderError> {
    let n = rows.len();
    let expected = days_in_taqwim_month(month);
    if n != expected {
        return Err(OrderError::Count { expected, got: n });
    }

    let kinds = candidate_kinds(n);
    // Keep only best and second-best maps (same ambiguity rules as a full sort).
    let mut best: Option<(i64, Vec<usize>)> = None;
    let mut second: Option<(i64, Vec<usize>)> = None;

    for kind in kinds {
        let map = day_to_extract_index(n, kind);
        if month == 1 && rows[map[0]] != jan1_raw() {
            continue;
        }
        if month == 7 && rows[map[0]] != jul1_raw() {
            continue;
        }
        let mono_penalty: i64 = map
            .iter()
            .map(|&i| if monotonic_ok(&rows[i]) { 0 } else { 500 })
            .sum();
        // When dates read top-to-bottom as 1..N, times usually do too (Dec etc.).
        // Do not apply this when hard anchors require otherwise (handled by filter).
        let identity_bonus = if date_order_identity {
            let is_identity = map.iter().enumerate().all(|(d, &i)| i == d);
            if is_identity {
                0
            } else {
                500
            }
        } else {
            0
        };
        let score = smoothness(&map, &rows)
            + mono_penalty
            + continuity_penalty(&rows[map[0]], prev_last.as_ref())
            + identity_bonus;

        match &best {
            None => best = Some((score, map)),
            Some((bs, _)) if score < *bs => {
                second = best.take();
                best = Some((score, map));
            }
            Some((bs, _)) if score == *bs => {
                // Equal score: keep an alternate map for same-times check.
                if second.as_ref().map(|(s, _)| score <= *s).unwrap_or(true) {
                    second = Some((score, map));
                }
            }
            Some(_) => {
                if second.as_ref().map(|(s, _)| score < *s).unwrap_or(true) {
                    second = Some((score, map));
                }
            }
        }
    }

    let Some((best_score, best_map)) = best else {
        return Err(OrderError::None {
            month,
            reason: "all candidates failed anchors or empty".into(),
        });
    };

    if let Some((second_score, ref m1)) = second {
        let m0 = &best_map;
        let same_times = (0..n).all(|d| rows[m0[d]] == rows[m1[d]]);
        if !same_times {
            let gap = second_score - best_score;
            // Near-tie: require continuity (if available) or a clear smoothness gap.
            if gap <= 5 {
                return Err(OrderError::Ambiguous { month });
            }
            if gap <= 40 {
                if let Some(prev) = prev_last.as_ref() {
                    let c0 = continuity_penalty(&rows[m0[0]], Some(prev));
                    let c1 = continuity_penalty(&rows[m1[0]], Some(prev));
                    // Best must win continuity, or win total by a clear margin.
                    if c0 > c1 || (c0 == c1 && gap < 15) {
                        return Err(OrderError::Ambiguous { month });
                    }
                }
            }
        }
    }

    let mut by_day = Vec::with_capacity(n);
    for d in 0..n {
        by_day.push(rows[best_map[d]]);
    }

    if month == 1 && by_day[0] != jan1_raw() {
        return Err(OrderError::Anchor {
            label: "Jan 1".into(),
        });
    }
    if month == 7 && by_day[0] != jul1_raw() {
        return Err(OrderError::Anchor {
            label: "Jul 1".into(),
        });
    }

    Ok(by_day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_then_low_recovers() {
        let n = 31;
        let mut logical = Vec::new();
        for d in 1..=n {
            logical.push(
                [Hmm {
                    hour: 4,
                    minute: d as u8,
                }; 8],
            );
        }
        let mut extract = Vec::new();
        extract.extend_from_slice(&logical[15..]);
        extract.extend_from_slice(&logical[..15]);
        let recovered = recover_day_times(3, extract, None, false).unwrap();
        for (i, row) in recovered.iter().enumerate() {
            assert_eq!(row[0].minute as usize, i + 1, "day {}", i + 1);
        }
    }

    #[test]
    fn jan_anchor() {
        let n = 31;
        let rows = vec![jan1_raw(); n];
        let got = recover_day_times(1, rows, None, false).unwrap();
        assert_eq!(got[0], jan1_raw());
    }

    #[test]
    fn wrong_count_errors() {
        let rows = vec![jan1_raw(); 10];
        let err = recover_day_times(1, rows, None, false).unwrap_err();
        assert!(matches!(err, OrderError::Count { .. }));
    }

    #[test]
    fn jul_anchor() {
        let n = 31;
        let rows = vec![jul1_raw(); n];
        let got = recover_day_times(7, rows, None, false).unwrap();
        assert_eq!(got[0], jul1_raw());
    }

    #[test]
    fn identity_preferred_when_dates_identity() {
        let n = 30;
        let mut logical = Vec::new();
        for d in 1..=n {
            logical.push(
                [Hmm {
                    hour: 4,
                    minute: d as u8,
                }; 8],
            );
        }
        // Identity extract order
        let recovered = recover_day_times(4, logical.clone(), None, true).unwrap();
        for (i, row) in recovered.iter().enumerate() {
            assert_eq!(row[0].minute as usize, i + 1);
        }
    }

    fn smooth_row(minute: u8) -> [Hmm; 8] {
        [
            Hmm { hour: 4, minute },
            Hmm {
                hour: 4,
                minute: minute.saturating_add(10).min(59),
            },
            Hmm { hour: 6, minute },
            Hmm {
                hour: 6,
                minute: minute.saturating_add(20).min(59),
            },
            Hmm {
                hour: 12,
                minute: 25,
            },
            Hmm {
                hour: 3,
                minute: 50,
            },
            Hmm {
                hour: 6,
                minute: 30,
            },
            Hmm {
                hour: 7,
                minute: 40,
            },
        ]
    }

    #[test]
    fn continuity_prefers_near_previous_month() {
        let n = 30;
        let logical: Vec<[Hmm; 8]> = (1..=n).map(|d| smooth_row(d as u8)).collect();
        let prev = smooth_row(1);
        let mut extract = Vec::new();
        extract.extend_from_slice(&logical[15..]);
        extract.extend_from_slice(&logical[..15]);
        let recovered = recover_day_times(4, extract, Some(prev), false).unwrap();
        assert_eq!(recovered[0][0].minute, 1);
        assert_eq!(recovered[29][0].minute, 30);
    }

    #[test]
    fn high_then_low_february_length() {
        let n = 28;
        let logical: Vec<[Hmm; 8]> = (1..=n).map(|d| smooth_row(d as u8)).collect();
        let mut extract = Vec::new();
        extract.extend_from_slice(&logical[14..]);
        extract.extend_from_slice(&logical[..14]);
        let recovered = recover_day_times(2, extract, None, false).unwrap();
        for (i, row) in recovered.iter().enumerate() {
            assert_eq!(row[0].minute as usize, i + 1, "day {}", i + 1);
        }
    }

    #[test]
    fn non_monotonic_row_still_maps_with_identity() {
        let n = 30;
        let mut rows: Vec<[Hmm; 8]> = (1..=n).map(|d| smooth_row(d as u8)).collect();
        // col5=8 → 20:00, col6=6 → 18:00 after 24h shift → non-monotonic
        rows[14][5] = Hmm { hour: 8, minute: 0 };
        rows[14][6] = Hmm { hour: 6, minute: 0 };
        assert!(!monotonic_ok(&rows[14]));
        let got = recover_day_times(4, rows, None, true).unwrap();
        assert_eq!(got[14][5].hour, 8);
    }

    #[test]
    fn monotonic_ok_true_for_smooth() {
        assert!(monotonic_ok(&smooth_row(5)));
    }
}
