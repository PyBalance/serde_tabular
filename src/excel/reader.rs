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
// Public types exported via `lib.rs` re-export (excel::reader::*)
#[derive(Debug, Clone)]
pub enum HeaderStrategy {
    /// After skipping rows, treat the first row as headers (default)
    FirstRowAfterSkip,

    /// After skipping rows, ignore/replace any file headers and inject
    /// the provided header names at the top, then deserialize by name.
    ///
    /// Behavior on column count mismatch:
    /// - If `headers.len() > data width`, new empty columns are added (cells empty),
    ///   so serde can fill `Option<_>` fields as None, etc.
    /// - If `headers.len() < data width`, extra data columns are dropped and won't be deserialized.
    Inject(Vec<String>),
}

#[derive(Debug, Clone)]
pub struct ReadOptions {
    pub skip_rows: usize,
    pub header_strategy: HeaderStrategy,
}

impl Default for ReadOptions {
    fn default() -> Self {
        Self {
            skip_rows: 0,
            header_strategy: HeaderStrategy::FirstRowAfterSkip,
        }
    }
}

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
    // Backward-compatible default: use the first row as headers, no skipping.
    let opts = ReadOptions::default();
    load_sheet_data_with_options::<T, R>(workbook, sheet_name, opts)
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

/// Prepend a synthetic header row to a sub-range and optionally widen/narrow columns
/// according to the provided headers length.
///
/// - If `headers.len() > sub.width()`, new empty columns are added.
/// - If `headers.len() < sub.width()`, extra data columns are dropped.
fn prepend_header_range(sub: &Range<Data>, headers: &[impl AsRef<str>]) -> anyhow::Result<Range<Data>> {
    let h = sub.height();
    let _w = sub.width();

    anyhow::ensure!(
        !headers.is_empty(),
        "injected headers must not be empty"
    );

    // New shape: height + 1 header row, and width = headers.len()
    let new_w = headers.len();
    let end_row = h as u32; // 0..=h inclusive -> h+1 rows
    let end_col = (new_w as u32).saturating_sub(1);

    // Collect cells sparsely
    use calamine::Cell;
    let mut cells: Vec<Cell<Data>> = Vec::with_capacity((h + 1) * new_w);

    // Row 0: injected header strings
    for (c, name) in headers.iter().enumerate() {
        cells.push(Cell::new((0, c as u32), Data::String(name.as_ref().to_string())));
    }

    // Copy existing data, shifting by +1 row, and trimming/expanding by new_w
    for (r, row) in sub.rows().enumerate() {
        // For each column up to new_w, copy or insert empty
        for c in 0..new_w {
            let cell = row.get(c).cloned().unwrap_or(Data::Empty);
            cells.push(Cell::new((r as u32 + 1, c as u32), cell));
        }
    }

    let range = Range::from_sparse(cells);
    // Ensure the computed bounds match what we expect (0..=end_row, 0..=end_col)
    debug_assert_eq!(range.height(), (end_row + 1) as usize);
    debug_assert_eq!(range.width(), (end_col + 1) as usize);
    Ok(range)
}

/// Convenience helper to generate numbered headers like col1..colN
pub fn numbered_headers(width: usize, prefix: &str) -> Vec<String> {
    (1..=width).map(|i| format!("{prefix}{i}")).collect()
}

/// Load data from a sheet with configurable skipping and header strategies.
pub fn load_sheet_data_with_options<T, R>(
    workbook: &mut R,
    sheet_name: &str,
    opts: ReadOptions,
) -> anyhow::Result<Vec<T>>
where
    T: DeserializeOwned,
    R: Reader<BufReader<File>>,
{
    let full: Range<Data> = workbook
        .worksheet_range(sheet_name)
        .map_err(|e| anyhow::anyhow!(
            "Sheet '{}' not found or could not be read: {:?}",
            sheet_name, e
        ))?;

    let h = full.height() as u32;
    let w = full.width() as u32;
    if h == 0 || opts.skip_rows as u32 >= h {
        return Ok(Vec::new());
    }

    // Cut the sub-range by used range indices
    let sub = full.range((opts.skip_rows as u32, 0), (h - 1, w - 1));
    if sub.is_empty() {
        return Ok(Vec::new());
    }

    let rows: Vec<T> = match &opts.header_strategy {
        HeaderStrategy::FirstRowAfterSkip => {
            let iter = RangeDeserializerBuilder::new()
                .has_headers(true)
                .from_range(&sub)
                .with_context(|| {
                    format!(
                        "Failed to create deserializer for sheet '{}' (FirstRowAfterSkip).",
                        sheet_name
                    )
                })?;

            iter.enumerate()
                .map(|(i, row)| {
                    row.with_context(|| format!(
                        "Failed to deserialize row {} in '{}'",
                        i + 1 + opts.skip_rows,
                        sheet_name
                    ))
                })
                .collect::<Result<_, _>>()?
        }
        HeaderStrategy::Inject(cols) => {
            let with_header = prepend_header_range(&sub, cols)?;
            let iter = RangeDeserializerBuilder::new()
                .has_headers(true)
                .from_range(&with_header)
                .with_context(|| {
                    format!(
                        "Failed to create deserializer for sheet '{}' (Inject headers).",
                        sheet_name
                    )
                })?;

            iter.enumerate()
                .map(|(i, row)| {
                    row.with_context(|| format!(
                        "Failed to deserialize row {} in '{}'",
                        i + 1 + opts.skip_rows,
                        sheet_name
                    ))
                })
                .collect::<Result<_, _>>()?
        }
    };

    Ok(rows)
}
