#!/usr/bin/env python3
"""
Generate a test Excel file with various date, number, and currency formats
"""

import openpyxl
from openpyxl.styles import numbers
from datetime import datetime, date, time

def create_test_excel():
    wb = openpyxl.Workbook()
    ws = wb.active
    ws.title = "TestData"

    headers = [
        "product_name", "price", "quantity", "total_amount",
        "order_date", "delivery_date", "order_time",
        "transaction_id", "discount_rate", "notes"
    ]
    ws.append(headers)

    test_data = [
        [
            "笔记本电脑", 5999.99, 2, 11999.98,
            datetime(2024, 1, 15), date(2024, 1, 20), time(14, 30),
            "TXN001", 0.15, "客户要求尽快发货"
        ],
        [
            "无线鼠标", 199.50, 5, 997.50,
            "2024-02-01", datetime(2024, 2, 6), "09:15:00",
            "TXN002", "10%", "批量订单"
        ],
        [
            "USB键盘", "$89.00", 3, "$267.00",
            datetime(2024, 3, 10, 11, 45), "", "",
            "TXN003", 0.05, ""
        ],
        [
            "显示器", "¥1299.00", 1, 1299.00,
            "无效日期", datetime(2024, 3, 26, 12, 0), "23:59:59",
            "TXN004", "N/A", "客户取消了部分订单"
        ],
        [
            "耳机", 299.99, 0, 0.00,
            "", "", "",
            "TXN005", "", "缺货中"
        ],
        [
            "欧洲键盘", "€1.299,50", "(2)", "(€2.599,00)",
            "2024-01-18 15:30:00", "18/01/2024", "2:45 PM",
            "TXN006", "12.5%", "欧洲格式测试"
        ],
        [
            "平板电脑", "£999.99", "1,000", "$999,990.00",
            "20240119T120000", "Jan 20, 2024", "14:20:45.123",
            "TXN007", "0.75%", "高分辨率屏幕"
        ],
        [
            "高级耳机", "$1,234.56", "-1", "-$1,234.56",
            "Invalid DateTime", "invalid_date", "25:00:00",
            "TXN008", "invalid_percent", "降噪功能"
        ],
        [
            "手机壳", "¥ 199.00", "2.5", "¥ 497.50",
            "2024-01-20T08:15:00+08:00", "2024.01.21", "8:15",
            "TXN009", "25%", "透明保护壳"
        ],
        [
            "充电器", "€ 79,99", "3", "€ 239,97",
            "", "", "",
            "TXN010", "5.00%", "快充支持"
        ]
    ]

    for row_data in test_data:
        ws.append(row_data)

    # Apply number formats
    for row in range(2, len(test_data) + 2):
        if isinstance(ws.cell(row=row, column=2).value, (int, float)):
            ws.cell(row=row, column=2).number_format = numbers.FORMAT_CURRENCY_USD_SIMPLE
        if isinstance(ws.cell(row=row, column=4).value, (int, float)):
            ws.cell(row=row, column=4).number_format = numbers.FORMAT_CURRENCY_USD_SIMPLE
        if isinstance(ws.cell(row=row, column=5).value, datetime):
            ws.cell(row=row, column=5).number_format = numbers.FORMAT_DATE_YYYYMMDD2
        if isinstance(ws.cell(row=row, column=6).value, (datetime, date)):
            ws.cell(row=row, column=6).number_format = numbers.FORMAT_DATE_YYYYMMDD2
        if isinstance(ws.cell(row=row, column=7).value, time):
            ws.cell(row=row, column=7).number_format = numbers.FORMAT_DATE_TIME6
        if isinstance(ws.cell(row=row, column=10).value, (int, float)):
            ws.cell(row=row, column=10).number_format = numbers.FORMAT_PERCENT_00

    column_widths = [15, 12, 8, 15, 15, 15, 12, 12, 12, 20]
    for i, width in enumerate(column_widths, 1):
        ws.column_dimensions[openpyxl.utils.get_column_letter(i)].width = width

    filename = "test_data.xlsx"
    wb.save(filename)
    print(f"✅ Test Excel file '{filename}' created successfully!")

if __name__ == "__main__":
    create_test_excel()

