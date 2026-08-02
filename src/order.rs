//! Recover Gregorian day → time row map when extract order is two-column.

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

#[derive(Clone, Copy, Debug)]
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
    let mut uniq = Vec::new();
    let mut seen = Vec::new();
    for k in kinds {
        let order = day_to_extract_index(n, k);
        if !seen.contains(&order) {
            seen.push(order);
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
    let expected = days_in_month_2026(month);
    if n != expected {
        return Err(OrderError::Count { expected, got: n });
    }

    let kinds = candidate_kinds(n);
    let mut scored: Vec<(i64, Vec<usize>)> = Vec::new();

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
        scored.push((score, map));
    }

    if scored.is_empty() {
        return Err(OrderError::None {
            month,
            reason: "all candidates failed anchors or empty".into(),
        });
    }

    scored.sort_by_key(|(s, _)| *s);
    let best = scored[0].0;
    if scored.len() > 1 {
        let second = scored[1].0;
        let m0 = &scored[0].1;
        let m1 = &scored[1].1;
        let same_times = (0..n).all(|d| rows[m0[d]] == rows[m1[d]]);
        if !same_times {
            let gap = second - best;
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

    let map = &scored[0].1;
    let mut by_day = Vec::with_capacity(n);
    for d in 0..n {
        by_day.push(rows[map[d]]);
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

pub fn days_in_month_2026(month: u32) -> usize {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28,
        _ => 0,
    }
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
}
