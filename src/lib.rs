//! Library API for extracting Brunei Taqwim 2026 prayer times.
//!
//! Layering (dependency direction inward):
//! - `extract` — use-case orchestration
//! - `parse` / `order` / `hijri` / `times` / `digits` — pure domain logic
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
pub mod times;
pub mod validate;

pub use error::{ExportError, ExtractError};
pub use export::{default_output_path, write_rows, OutputFormat};
pub use extract::extract_month;
pub use model::{DayRow, EXPORT_HEADERS, PRAYER_COLUMN_COUNT, TAQWIM_YEAR};
