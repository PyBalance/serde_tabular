use anyhow::Result;
use csv::{Reader, ReaderBuilder};
use serde::de::DeserializeOwned;
use std::fs::File;
use std::io::Read;

/// 从文件路径读取 CSV 并反序列化为记录向量。
/// 默认：有表头（用于字段名匹配），分隔符为逗号。
pub fn load_csv_from_path<T>(path: &str) -> Result<Vec<T>>
where
    T: DeserializeOwned,
{
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path)?;
    let mut out = Vec::new();
    for rec in rdr.deserialize::<T>() {
        out.push(rec?);
    }
    Ok(out)
}

/// 从任意 Reader 读取 CSV 并反序列化。
/// 可自定义是否含表头与分隔符（如 `b'\t'`）。
pub fn load_csv_from_reader<T, R>(reader: R, has_headers: bool, delimiter: u8) -> Result<Vec<T>>
where
    T: DeserializeOwned,
    R: Read,
{
    let mut rdr: Reader<R> = ReaderBuilder::new()
        .has_headers(has_headers)
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(reader);
    let mut out = Vec::new();
    for rec in rdr.deserialize::<T>() {
        out.push(rec?);
    }
    Ok(out)
}

/// 读取 CSV 表头（如果存在）
pub fn get_csv_headers(path: &str) -> Result<Vec<String>> {
    let mut rdr = ReaderBuilder::new().from_path(path)?;
    let hdrs = rdr.headers()?.iter().map(|s| s.to_string()).collect();
    Ok(hdrs)
}

