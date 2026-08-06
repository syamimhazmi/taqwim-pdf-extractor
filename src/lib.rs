//! Library API for extracting prayer times from multi-country PDFs.
//!
//! Currently supported:
//! - **Brunei** Taqwim 2026 (8 columns in PDF, Malay weekdays, Hijri from PDF)
//! - **Singapore** timetable 2026 (6 columns; Imsak/Dhuha derived; Hijri from
//!   the shared Brunei Taqwim 2026 map so Gregorian dates match)
//!
//! Layering (dependency direction inward):
//! - `extract` — use-case orchestration
//! - `parse` / `order` / `hijri` / `times` / `digits` / `singapore` — pure domain logic
//! - `export` — format adapters (CSV/XLSX)
//! - `validate` — structural and anchor checks
//! - CLI (`main`) depends on this crate; core does not depend on CLI.

pub mod calendar;
pub mod digits;
pub mod error;
pub mod export;
pub mod extract;
pub mod hijri;
pub mod model;
pub mod order;
pub mod parse;
pub mod singapore;
pub mod times;
pub mod validate;

pub use error::{ExportError, ExtractError};
pub use export::{default_output_path, write_rows, OutputFormat};
pub use extract::{detect_country, extract_month};
pub use hijri::HijriDate;
pub use model::{Country, DayRow, EXPORT_HEADERS, PRAYER_COLUMN_COUNT, TAQWIM_YEAR};
pub use times::Hmm;
