//! # serde_tabular
//!
//! Loose, locale-friendly parsers + serde helpers for spreadsheets.
//!
//! ## Features
//! - `excel` (default): Excel reading via `calamine`
//! - `csv` (future): CSV reading
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use serde::Deserialize;
//! use serde_tabular::excel::{load_workbook, load_sheet_data};
//! use serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string;
//!
//! #[derive(Deserialize)]
//! struct Record {
//!     name: String,
//!     #[serde(deserialize_with = "deserialize_as_f64_loose_or_string")]
//!     price: Result<f64, String>,
//! }
//!
//! fn main() -> anyhow::Result<()> {
//!     let mut wb = load_workbook("data.xlsx")?;
//!     let rows: Vec<Record> = load_sheet_data(&mut wb, "Sheet1")?;
//!     Ok(())
//! }
//! ```

pub mod parsers;

#[cfg(feature = "excel")]
pub mod excel {
    pub mod reader;
    pub mod deserializers;

    // Re-export for convenience
    pub use reader::*;
    pub use deserializers::*;
}

#[cfg(feature = "csv")]
pub mod csv {
    pub mod reader;
    pub mod deserializers;

    pub use reader::*;
    pub use deserializers::*;
}

/// Prelude for convenient imports
pub mod prelude {
    pub use crate::parsers::*;
    // Avoid glob re-exports from excel/csv to prevent name collisions.
    // Access format-specific helpers via `serde_tabular::excel` or `serde_tabular::csv`.
}
