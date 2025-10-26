# serde_tabular

 Loose, locale-friendly parsers + serde helpers for spreadsheets.
 Excel (.xls/.xlsx/.xlsb/.ods via `calamine`) and CSV (via `csv`) with a unified API.

## Install

- Cargo.toml (crates.io):

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
chrono = { version = "0.4", features = ["serde"] }
serde_tabular = { version = "0.1", features = ["excel"] }
```

- Local path (for developing alongside this repo):

```toml
[dependencies]
serde_tabular = { path = "../serde_tabular", features = ["excel"] }
```

- Enable both Excel and CSV features explicitly:

```toml
[dependencies]
serde_tabular = { version = "0.1", default-features = false, features = ["excel", "csv"] }
```

Notes:
- Feature `excel` is enabled by default. If you prefer explicit control, use `default-features = false, features = ["excel"]`.
- CSV support is available via `features = ["csv"]`.
 - Import helpers via explicit modules: `serde_tabular::excel::...` and `serde_tabular::csv::...`.

## Update

- Pull latest compatible version in your project: `cargo update -p serde_tabular`
- Or bump the version in your `Cargo.toml`, then `cargo update`.

## Quick Start (Excel + Serde)

Read a sheet into your own struct while tolerating user-entered formats like 12.5%, (1,234), €1.234,56, etc.

```rust
use serde::Deserialize;
use serde_tabular::excel::{load_workbook, load_sheet_data};
use serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string;

#[derive(Deserialize)]
struct Product {
    name: String,
    // Parses number-like strings; on failure, you get Err(original_string)
    #[serde(deserialize_with = "deserialize_as_f64_loose_or_string")]
    price: Result<f64, String>,
}

fn main() -> anyhow::Result<()> {
    let mut wb = load_workbook("examples/data/minimal.xlsx")?;
let rows: Vec<Product> = load_sheet_data(&mut wb, "Sheet1")?;
    for p in rows {
        println!("{} -> {:?}", p.name, p.price);
    }
    Ok(())
}
```

### Skip + Inject Headers (Advanced)

Read data that starts after multiple non-data rows (multi-line headers, notes, or no headers at all). After skipping into the used range, inject your own header names so you can deserialize directly into a struct by field name.

```rust
use serde::Deserialize;
use serde_tabular::excel::{
    load_workbook,
    load_sheet_data_with_options,
    HeaderStrategy,
    ReadOptions,
};
use serde_tabular::excel::deserializers::{
    deserialize_as_f64_loose_or_string,
    deserialize_as_date_loose_or_none,
};

#[derive(Deserialize)]
struct Record {
    name: String,
    #[serde(deserialize_with = "deserialize_as_f64_loose_or_string")]
    amount: Result<f64, String>,
    #[serde(deserialize_with = "deserialize_as_date_loose_or_none")]
    date: Option<chrono::NaiveDate>,
}

let mut wb = load_workbook("data.xlsx")?;
let rows: Vec<Record> = load_sheet_data_with_options(
    &mut wb,
    "Sheet1",
    ReadOptions {
        // skip_rows is relative to the sheet's used range (not absolute UI row index)
        skip_rows: 2,
        header_strategy: HeaderStrategy::Inject(vec![
            "name".into(), "amount".into(), "date".into()
        ]),
    },
)?;
```

Notes:
- skip_rows is based on the used range of the worksheet. If your real data starts at UI row 5 but the first used row is UI row 3, then `skip_rows = 1` moves to UI row 4, etc.
- HeaderStrategy::FirstRowAfterSkip treats the first row after skipping as the header row (default behavior of load_sheet_data).
- HeaderStrategy::Inject(headers) ignores any file header (or lack thereof) and prepends the given header names.
- When header count differs from the actual column count:
  - More headers than columns → extra columns are added as empty cells; serde `Option<_>` fields become `None` naturally.
  - Fewer headers than columns → extra data columns are dropped and not deserialized.

Generate positional headers easily:

```rust
use serde_tabular::excel::numbered_headers;

let cols = numbered_headers(5, "col"); // ["col1", "col2", ... , "col5"]
let rows: Vec<(String, String, String, String, String)> = load_sheet_data_with_options(
    &mut wb,
    "Sheet1",
    ReadOptions { skip_rows: 3, header_strategy: HeaderStrategy::Inject(cols) },
)?;
```

Get sheet names:

```rust
use serde_tabular::excel::{load_workbook, get_sheet_names};

let mut wb = load_workbook("data.xlsx")?;
let names = get_sheet_names(&mut wb);
println!("sheets = {:?}", names);
```

Read legacy .xls explicitly or use auto-detection:

```rust
use serde_tabular::excel::{load_workbook_xls, load_workbook, get_sheet_names, load_sheet_data};
use serde::Deserialize;

#[derive(Deserialize)]
struct Row { id: i64, name: String, value: f64 }

// Explicit .xls
let mut xls = load_workbook_xls("data.xls")?;
let sheet = get_sheet_names(&mut xls).remove(0);
let rows: Vec<Row> = load_sheet_data(&mut xls, &sheet)?;

// Or auto-detect (.xls/.xlsx/.xlsb/.ods)
let mut wb = load_workbook("data.xls")?;
let sheet2 = get_sheet_names(&mut wb).remove(0);
let rows2: Vec<Row> = load_sheet_data(&mut wb, &sheet2)?;
```

## Available Excel Deserializers

Import from `serde_tabular::excel::deserializers::*` and use with `#[serde(deserialize_with = "...")]`.

- Numbers
  - `deserialize_as_f64_loose_or_none` -> `Option<f64>`
  - `deserialize_as_f64_loose_or_string` -> `Result<f64, String>`
  - `deserialize_as_i64_loose_or_none` -> `Option<i64>`
  - `deserialize_as_i64_loose_or_string` -> `Result<i64, String>`
- Date/Time
  - `deserialize_as_datetime_loose_or_none` -> `Option<chrono::NaiveDateTime>`
  - `deserialize_as_datetime_loose_or_string` -> `Result<NaiveDateTime, String>`
  - `deserialize_as_date_loose_or_none` -> `Option<chrono::NaiveDate>`
  - `deserialize_as_date_loose_or_string` -> `Result<NaiveDate, String>`
  - `deserialize_as_time_loose_or_none` -> `Option<chrono::NaiveTime>`
  - `deserialize_as_time_loose_or_string` -> `Result<NaiveTime, String>`
- Duration
  - `deserialize_as_duration_loose_or_none` -> `Option<chrono::Duration>`
  - `deserialize_as_duration_loose_or_string` -> `Result<Duration, String>`

All of the above first respect native Excel cell types (via calamine), then fall back to robust string parsing.

## Core Parsers (format-agnostic)

Use these if you’re parsing plain strings (CSV, text files, API data, etc.).

```rust
use serde_tabular::parsers::*;

assert_eq!(parse_f64_loose("$1,234.56"), Some(1234.56));
assert_eq!(parse_f64_loose("€1.234,56"), Some(1234.56));
assert_eq!(parse_f64_loose("(100)"), Some(-100.0));
assert_eq!(parse_f64_loose("12.5%"), Some(0.125));

assert!(parse_datetime_loose("2024-01-15T14:30:00").is_some());
assert!(parse_date_loose("2024-01-15").is_some());
assert!(parse_time_loose("14:30").is_some());
```

## Examples

- Minimal Excel example (requires `examples/data/minimal.xlsx`, with a `Sheet1` and headers `name,price`):

```
cargo run --example minimal_excel
```

- Header strategies demo (skip + inject):

```
cargo run --example header_injection
```

- Rich demo that generates a test workbook (requires Python + openpyxl):

```
python3 examples/calamine_demo/generate_test_excel.py
cargo run --manifest-path examples/calamine_demo/Cargo.toml
```

- CSV demo (enable csv feature; provide `examples/csv_demo/test_data.csv`):

```
cargo run --manifest-path examples/csv_demo/Cargo.toml
```

- XLS demo (old .xls format, Python xlwt required):

```
python3 examples/xls_demo/generate_test_xls.py
cargo run --manifest-path examples/xls_demo/Cargo.toml
```

## 使用 examples（简要）

- 运行最小示例：
  - 准备 `examples/data/minimal.xlsx`（工作表名 `Sheet1`，包含表头 `name,price`）。
  - 运行：`cargo run --example minimal_excel`

- 运行演示程序：
  - 安装 Python 的 `openpyxl`（例如：`pip install openpyxl`）。
  - 生成测试 Excel：`python3 examples/calamine_demo/generate_test_excel.py`
  - 运行：`cargo run --manifest-path examples/calamine_demo/Cargo.toml`

- 运行 CSV 演示：
  - 准备 `examples/csv_demo/test_data.csv`（需包含表头，与 `examples/csv_demo/sample_model.rs` 的字段对应）。
  - 运行：`cargo run --manifest-path examples/csv_demo/Cargo.toml`

## 通过 GitHub 安装

在你的项目 `Cargo.toml` 中使用 git 依赖：

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
chrono = { version = "0.4", features = ["serde"] }
serde_tabular = { git = "https://github.com/PyBalance/serde_tabular", features = ["excel"] }
```

可选：固定到某个 tag 或提交（推荐在生产环境中固定）

```toml
serde_tabular = { git = "https://github.com/PyBalance/serde_tabular", tag = "v0.1.0", features = ["excel"] }
# 或固定到特定提交
# serde_tabular = { git = "https://github.com/PyBalance/serde_tabular", rev = "<commit_sha>", features = ["excel"] }
```

若使用 SSH：

```toml
serde_tabular = { git = "git@github.com:PyBalance/serde_tabular.git", features = ["excel"] }
```

## Features

- `excel` (default): Excel reading via `calamine`
- `csv`: CSV reader + serde helpers

## License

MIT or Apache-2.0, at your option.
