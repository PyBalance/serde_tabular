mod sample_model;

use sample_model::TestDataRecord;
use serde_tabular::excel::{
    get_sheet_names, load_sheet_data, load_workbook_xls, load_workbook,
};
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let file_path = "test_data.xls";

    println!("🚀 开始使用 calamine 读取 .xls（旧格式）...");
    println!("📁 从文件读取: {}", file_path);

    if !Path::new(file_path).exists() {
        eprintln!("提示: 未找到 '{}'. 可先运行 Python 脚本生成 (examples/xls_demo/generate_test_xls.py)", file_path);
    }

    // 方式一：显式使用 Xls 打开
    let mut wb_xls = load_workbook_xls(file_path)?;
    let sheet_names_xls = get_sheet_names(&mut wb_xls);
    println!("\n📋 (.xls) 可用的工作表: {:?}", sheet_names_xls);
    let sheet_name = sheet_names_xls.get(0).cloned().unwrap_or_else(|| "Sheet1".to_string());
    let records_xls: Vec<TestDataRecord> = load_sheet_data(&mut wb_xls, &sheet_name)?;
    println!("✅ (.xls) 成功加载 {} 条记录!", records_xls.len());

    // 方式二：自动类型检测（open_workbook_auto），对 .xls 同样适用
    let mut wb_auto = load_workbook(file_path)?;
    let sheet_names_auto = get_sheet_names(&mut wb_auto);
    println!("📋 (auto) 可用的工作表: {:?}", sheet_names_auto);
    let sheet_name2 = sheet_names_auto.get(0).cloned().unwrap_or_else(|| "Sheet1".to_string());
    let records_auto: Vec<TestDataRecord> = load_sheet_data(&mut wb_auto, &sheet_name2)?;
    println!("✅ (auto) 成功加载 {} 条记录!", records_auto.len());

    Ok(())
}

