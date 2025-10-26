//! Minimal example showing basic Excel reading with loose parsing

use serde::Deserialize;
use serde_tabular::excel::{load_workbook, load_sheet_data};
use serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string;

#[derive(Deserialize, Debug)]
struct Product {
    name: String,
    #[serde(deserialize_with = "deserialize_as_f64_loose_or_string")]
    price: Result<f64, String>,
}

fn main() -> anyhow::Result<()> {
    let path = "examples/data/minimal.xlsx";

    println!("📖 Reading from: {}", path);

    let mut wb = load_workbook(path)?;
    let rows: Vec<Product> = load_sheet_data(&mut wb, "Sheet1")?;

    println!("✅ Loaded {} products:\n", rows.len());

    for product in rows {
        match product.price {
            Ok(price) => println!("  {} - ${:.2}", product.name, price),
            Err(s) => println!("  {} - (invalid price: '{}')", product.name, s),
        }
    }

    Ok(())
}

