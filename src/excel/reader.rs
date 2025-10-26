//! Excel workbook reading utilities using calamine

use anyhow::{Context, Result};
use calamine::{open_workbook_auto, Data, Range, RangeDeserializerBuilder, Reader, Sheets};
use serde::de::DeserializeOwned;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Auto-detect file type and open workbook
///
/// Uses `open_workbook_auto` to handle .xls, .xlsx, .xlsb, .ods and other formats.
///
/// # Examples
/// ```rust,ignore
/// use serde_tabular::excel::load_workbook;
///
/// let mut wb = load_workbook("data.xlsx")?;
/// ```
pub fn load_workbook<P: AsRef<Path>>(path: P) -> Result<Sheets<BufReader<File>>> {
    let path_ref = path.as_ref();
    let workbook = open_workbook_auto(path_ref)
        .with_context(|| format!("Failed to open workbook at path: {:?}", path_ref))?;
    Ok(workbook)
}

/// Load data from a specified sheet and deserialize into structs
///
/// Uses `RangeDeserializerBuilder` and treats the first non-empty row as headers by default.
///
/// # Examples
/// ```rust,ignore
/// use serde::Deserialize;
/// use serde_tabular::excel::{load_workbook, load_sheet_data};
///
/// #[derive(Deserialize)]
/// struct Record {
///     name: String,
///     age: i64,
/// }
///
/// let mut wb = load_workbook("data.xlsx")?;
/// let records: Vec<Record> = load_sheet_data(&mut wb, "Sheet1")?;
/// ```
pub fn load_sheet_data<T>(
    workbook: &mut Sheets<BufReader<File>>,
    sheet_name: &str,
) -> Result<Vec<T>>
where
    T: DeserializeOwned,
{
    let range: Range<Data> = workbook
        .worksheet_range(sheet_name)
        .with_context(|| format!("Sheet '{}' not found or could not be read", sheet_name))?;

    let iter = RangeDeserializerBuilder::new()
        .has_headers(true)
        .from_range(&range)
        .with_context(|| {
            format!(
                "Failed to create deserializer for sheet '{}'. Check struct fields and Excel headers.",
                sheet_name
            )
        })?;

    let data: Vec<T> = iter
        .enumerate()
        .map(|(row_index, row)| {
            row.with_context(|| {
                format!(
                    "Failed to deserialize row {} in sheet '{}'. Check your struct definition and Excel data.",
                    row_index + 2, // header + 1-based
                    sheet_name
                )
            })
        })
        .collect::<Result<Vec<T>, _>>()?;

    Ok(data)
}

/// Get all sheet names from the workbook
///
/// # Examples
/// ```rust,ignore
/// use serde_tabular::excel::{load_workbook, get_sheet_names};
///
/// let mut wb = load_workbook("data.xlsx")?;
/// let sheets = get_sheet_names(&mut wb);
/// println!("Available sheets: {:?}", sheets);
/// ```
pub fn get_sheet_names(workbook: &mut Sheets<BufReader<File>>) -> Vec<String> {
    workbook.sheet_names().to_owned()
}

