//! Demonstrates header strategies: use file headers, inject custom headers,
//! and handle header/column count mismatches gracefully.

use serde::Deserialize;
use serde_tabular::excel::{
    load_workbook,
    load_sheet_data_with_options,
    HeaderStrategy,
    ReadOptions,
    numbered_headers,
};

#[derive(Deserialize, Debug)]
struct Product {
    name: String,
    #[serde(deserialize_with = "serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string")]
    price: Result<f64, String>,
}

// More headers than actual data columns (3 vs 2): the extra field is `Option<_>`
#[derive(Deserialize, Debug)]
struct ProductWithExtra {
    name: String,
    #[serde(deserialize_with = "serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string")]
    price: Result<f64, String>,
    note: Option<String>,
}

// Fewer headers than data columns (1 vs 2): extra columns are dropped
#[derive(Deserialize, Debug)]
struct JustName {
    name: String,
}

fn main() -> anyhow::Result<()> {
    let path = "examples/data/minimal.xlsx";
    let sheet = "Sheet1";

    println!("📄 Using workbook: {}", path);
    let mut wb = load_workbook(path)?;

    // A) Use file headers (no skip)
    let rows_a: Vec<Product> = load_sheet_data_with_options(
        &mut wb,
        sheet,
        ReadOptions {
            skip_rows: 0,
            header_strategy: HeaderStrategy::FirstRowAfterSkip,
        },
    )?;
    println!("\nA) File headers, skip=0 -> {} rows", rows_a.len());
    for r in &rows_a { println!("  A) {:?}", r); }

    // B) Skip the real header row, then inject our own
    let rows_b: Vec<Product> = load_sheet_data_with_options(
        &mut wb,
        sheet,
        ReadOptions {
            skip_rows: 1,
            header_strategy: HeaderStrategy::Inject(vec!["name".into(), "price".into()]),
        },
    )?;
    println!("\nB) Inject headers after skip=1 -> {} rows", rows_b.len());
    for r in &rows_b { println!("  B) {:?}", r); }

    // C) Inject MORE headers than columns (adds empty column, Option fields become None)
    let rows_c: Vec<ProductWithExtra> = load_sheet_data_with_options(
        &mut wb,
        sheet,
        ReadOptions {
            skip_rows: 1,
            header_strategy: HeaderStrategy::Inject(vec![
                "name".into(), "price".into(), "note".into()
            ]),
        },
    )?;
    println!("\nC) Inject 3 headers for 2 columns -> {} rows", rows_c.len());
    for r in &rows_c { println!("  C) {:?}", r); }

    // D) Inject FEWER headers than columns (drops extra columns)
    let rows_d: Vec<JustName> = load_sheet_data_with_options(
        &mut wb,
        sheet,
        ReadOptions {
            skip_rows: 1,
            header_strategy: HeaderStrategy::Inject(vec!["name".into()]),
        },
    )?;
    println!("\nD) Inject 1 header for 2 columns -> {} rows", rows_d.len());
    for r in &rows_d { println!("  D) {:?}", r); }

    // E) Auto-generate headers like col1..colN (example: match current data width)
    let width = 2usize; // minimal.xlsx expected width
    let auto = numbered_headers(width, "col");
    let _rows_e: Vec<(String, String)> = load_sheet_data_with_options(
        &mut wb,
        sheet,
        ReadOptions { skip_rows: 1, header_strategy: HeaderStrategy::Inject(auto) },
    )?;
    println!("\nE) Auto headers col1..colN with tuple target -> OK");

    Ok(())
}

