//! Excel workbook reading utilities using calamine

use anyhow::{Context, Result};
use calamine::{
    open_workbook, open_workbook_auto, Data, Range, RangeDeserializerBuilder, Reader, Sheets, Xls,
    Xlsb, Xlsx, Ods,
};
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

/// Open a legacy .xls workbook explicitly
pub fn load_workbook_xls<P: AsRef<Path>>(path: P) -> Result<Xls<BufReader<File>>> {
    let path_ref = path.as_ref();
    let workbook: Xls<BufReader<File>> = open_workbook(path_ref)
        .with_context(|| format!("Failed to open .xls workbook at path: {:?}", path_ref))?;
    Ok(workbook)
}

/// Open a .xlsx workbook explicitly
pub fn load_workbook_xlsx<P: AsRef<Path>>(path: P) -> Result<Xlsx<BufReader<File>>> {
    let path_ref = path.as_ref();
    let workbook: Xlsx<BufReader<File>> = open_workbook(path_ref)
        .with_context(|| format!("Failed to open .xlsx workbook at path: {:?}", path_ref))?;
    Ok(workbook)
}

/// Open a .xlsb workbook explicitly
pub fn load_workbook_xlsb<P: AsRef<Path>>(path: P) -> Result<Xlsb<BufReader<File>>> {
    let path_ref = path.as_ref();
    let workbook: Xlsb<BufReader<File>> = open_workbook(path_ref)
        .with_context(|| format!("Failed to open .xlsb workbook at path: {:?}", path_ref))?;
    Ok(workbook)
}

/// Open an .ods workbook explicitly
pub fn load_workbook_ods<P: AsRef<Path>>(path: P) -> Result<Ods<BufReader<File>>> {
    let path_ref = path.as_ref();
    let workbook: Ods<BufReader<File>> = open_workbook(path_ref)
        .with_context(|| format!("Failed to open .ods workbook at path: {:?}", path_ref))?;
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
pub fn load_sheet_data<T, R>(workbook: &mut R, sheet_name: &str) -> Result<Vec<T>>
where
    T: DeserializeOwned,
    R: Reader<BufReader<File>>,
{
    let range: Range<Data> = workbook
        .worksheet_range(sheet_name)
        .map_err(|e| anyhow::anyhow!(
            "Sheet '{}' not found or could not be read: {:?}",
            sheet_name, e
        ))?;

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
pub fn get_sheet_names<R: Reader<BufReader<File>>>(workbook: &mut R) -> Vec<String> {
    workbook.sheet_names().to_owned()
}
