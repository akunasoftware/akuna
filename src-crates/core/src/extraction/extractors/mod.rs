//! Domain-specific file extractors.

pub(super) mod office;
pub(super) mod pdf;
pub(super) mod text;
pub(super) mod xlsx;

#[cfg(feature = "ocr")]
pub(super) mod ocr;
