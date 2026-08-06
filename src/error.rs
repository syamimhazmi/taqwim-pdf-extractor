//! Unified extraction errors. Domain modules keep their own error types;
//! this crate maps them at the use-case boundary.

use crate::hijri::HijriError;
use crate::order::OrderError;
use crate::parse::ParseError;
use crate::singapore::SingaporeError;
use crate::times::TimeError;
use thiserror::Error;

/// Failures while turning Taqwim PDF text into day rows.
#[derive(Debug, Error)]
pub enum ExtractError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Time(#[from] TimeError),
    #[error(transparent)]
    Order(#[from] OrderError),
    #[error(transparent)]
    Hijri(#[from] HijriError),
    #[error(transparent)]
    Singapore(#[from] SingaporeError),
    #[error("{0}")]
    Message(String),
}

impl ExtractError {
    pub fn msg(s: impl Into<String>) -> Self {
        Self::Message(s.into())
    }
}

/// Failures while writing export files.
#[derive(Debug, Error)]
pub enum ExportError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("xlsx: {0}")]
    Xlsx(String),
    #[error("invalid time cell {0}")]
    BadTime(String),
}
