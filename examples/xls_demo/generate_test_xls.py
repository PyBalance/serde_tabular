#!/usr/bin/env python3
"""
Generate a simple .xls test file using xlwt (old Excel format).
This script expects xlwt to be available in the Python environment.
"""

import xlwt


def create_test_xls(path: str = "test_data.xls"):
    wb = xlwt.Workbook()
    ws = wb.add_sheet("TestData")

    headers = [
        "product_name",
        "price",
        "quantity",
        "total_amount",
        "order_date",
        "delivery_date",
        "order_time",
        "transaction_id",
        "discount_rate",
        "notes",
    ]

    for col, h in enumerate(headers):
        ws.write(0, col, h)

    data = [
        [
            "笔记本电脑",
            5999.99,
            2,
            11999.98,
            "2024-01-15",
            "2024-01-20",
            "14:30:00",
            "TXN001",
            0.15,
            "客户要求尽快发货",
        ],
        [
            "无线鼠标",
            199.50,
            5,
            997.50,
            "2024-02-01",
            "2024-02-06",
            "09:15:00",
            "TXN002",
            "10%",
            "批量订单",
        ],
        [
            "USB键盘",
            "$89.00",
            3,
            "$267.00",
            "2024-03-10 11:45:00",
            "",
            "",
            "TXN003",
            0.05,
            "",
        ],
        [
            "显示器",
            "¥1299.00",
            1,
            1299.00,
            "无效日期",
            "2024-03-26",
            "23:59:59",
            "TXN004",
            "N/A",
            "客户取消了部分订单",
        ],
        [
            "欧洲键盘",
            "€1.299,50",
            "(2)",
            "(€2.599,00)",
            "2024-01-18 15:30:00",
            "18/01/2024",
            "2:45 PM",
            "TXN006",
            "12.5%",
            "欧洲格式测试",
        ],
    ]

    for r, row in enumerate(data, start=1):
        for c, v in enumerate(row):
            ws.write(r, c, v)

    wb.save(path)
    print(f"✅ Test .xls file '{path}' created successfully!")


if __name__ == "__main__":
    create_test_xls()

