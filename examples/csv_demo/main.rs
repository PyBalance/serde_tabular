mod sample_model;

use sample_model::TestDataRecord;
use serde_tabular::csv::{load_csv_from_path, get_csv_headers};

fn main() -> anyhow::Result<()> {
    let file_path = "test_data.csv";

    println!("🚀 开始使用 csv + serde 测试各种数据格式...");
    println!("📁 从文件读取: {}", file_path);

    let headers = get_csv_headers(file_path)?;
    println!("\n📋 CSV 表头: {:?}", headers);

    let records: Vec<TestDataRecord> = load_csv_from_path(file_path)?;
    println!("✅ 成功加载 {} 条记录!", records.len());

    for (i, record) in records.iter().enumerate() {
        println!("\n--- 记录 {} ---", i + 1);
        println!("  产品: {}", record.product_name);
        println!("  交易ID: {}", record.transaction_id);

        match &record.price {
            Ok(price_val) => println!("  价格: ${:.2} (成功解析为数字)", price_val),
            Err(price_str) => println!("  价格: '{}' (无法解析为数字，保留为字符串)", price_str),
        }

        match &record.quantity {
            Ok(qty_val) => println!("  数量: {} (成功解析为数字)", qty_val),
            Err(qty_str) => println!("  数量: '{}' (无法解析为数字，保留为字符串)", qty_str),
        }

        match &record.total_amount {
            Ok(total_val) => println!("  总金额: ${:.2} (成功解析为数字)", total_val),
            Err(total_str) => println!("  总金额: '{}' (无法解析为数字，保留为字符串)", total_str),
        }

        match &record.order_date {
            Ok(date_val) => println!("  订单日期: {} (成功解析为日期时间)", date_val.format("%Y-%m-%d %H:%M:%S")),
            Err(date_str) => println!("  订单日期: '{}' (无法解析为日期时间，保留为字符串)", date_str),
        }

        match &record.delivery_date {
            Some(date_val) => println!("  交货日期: {} (成功解析为日期)", date_val),
            None => println!("  交货日期: 无 (空值或无效)"),
        }

        match &record.order_time {
            Ok(time_val) => println!("  订单时间: {} (成功解析为时间)", time_val),
            Err(time_str) => println!("  订单时间: '{}' (无法解析为时间，保留为字符串)", time_str),
        }

        match &record.discount_rate {
            Ok(rate_val) => println!("  折扣率: {:.1}% (成功解析为数字)", rate_val * 100.0),
            Err(rate_str) => println!("  折扣率: '{}' (无法解析为数字，保留为字符串)", rate_str),
        }

        match &record.notes {
            Some(notes) => println!("  备注: '{}'", notes),
            None => println!("  备注: 无"),
        }
    }

    Ok(())
}

