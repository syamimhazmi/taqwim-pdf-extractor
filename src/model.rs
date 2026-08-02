//! Domain model for one Gregorian day of prayer times.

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

/// One calendar day of extracted prayer data, ready for export or validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayRow {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    /// Display / CSV: `MM/DD/YYYY`
    pub date_mmddyyyy: String,
    pub hijri: String,
    /// 24h `HH:mm` strings for CSV, validation, and logging
    pub times_24h: [String; PRAYER_COLUMN_COUNT],
}

impl DayRow {
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hijri: String,
        times_24h: [String; PRAYER_COLUMN_COUNT],
    ) -> Self {
        Self {
            year,
            month,
            day,
            date_mmddyyyy: format!("{month:02}/{day:02}/{year}"),
            hijri,
            times_24h,
        }
    }
}
