//! Domain model for one Gregorian day of prayer times.

use crate::hijri::HijriDate;
use crate::times::Hmm;

/// Edition year this extractor targets (Brunei Taqwim + Singapore timetable).
pub const TAQWIM_YEAR: i32 = 2026;

/// Supported prayer-timetable countries / PDF layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Country {
    Brunei,
    Singapore,
}

impl Country {
    /// Lowercase slug used in default output paths and CLI values.
    pub fn as_str(self) -> &'static str {
        match self {
            Country::Brunei => "brunei",
            Country::Singapore => "singapore",
        }
    }
}

/// Number of prayer-time columns (Imsak … Isyak).
pub const PRAYER_COLUMN_COUNT: usize = 8;

/// Canonical export column headers (Date, Hijri, then eight prayer names).
pub const EXPORT_HEADERS: [&str; 10] = [
    "Date",
    "Hijri date",
    "Imsak",
    "Subuh",
    "Syuruk",
    "Dhuha",
    "Zohor",
    "Asar",
    "Maghrib",
    "Isyak",
];

/// One calendar day of extracted prayer data (domain form: no presentation strings).
///
/// Times are 24h-normalized wall-clock values (hour 0–23). Format only at export/CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayRow {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hijri: HijriDate,
    pub times: [Hmm; PRAYER_COLUMN_COUNT],
}

impl DayRow {
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hijri: HijriDate,
        times: [Hmm; PRAYER_COLUMN_COUNT],
    ) -> Self {
        Self {
            year,
            month,
            day,
            hijri,
            times,
        }
    }

    /// Display / CSV: `MM/DD/YYYY`.
    pub fn date_mmddyyyy(&self) -> String {
        format!("{:02}/{:02}/{}", self.month, self.day, self.year)
    }

    /// Hijri label as exported (`"15 Muharram 1448"`).
    pub fn hijri_display(&self) -> String {
        self.hijri.format_display()
    }

    /// One prayer column as `HH:mm`.
    pub fn time_display(&self, index: usize) -> String {
        self.times[index].format_24h()
    }
}
