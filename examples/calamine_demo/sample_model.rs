use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::Deserialize;
use serde_tabular::excel::deserializers::{
    deserialize_as_f64_loose_or_string,
    deserialize_as_datetime_loose_or_string,
    deserialize_as_date_loose_or_none,
    deserialize_as_time_loose_or_string,
};

#[derive(Deserialize, Debug)]
pub struct TestDataRecord {
    #[serde(rename = "product_name")]
    pub product_name: String,

    #[serde(
        rename = "price",
        deserialize_with = "deserialize_as_f64_loose_or_string",
        default = "default_price"
    )]
    pub price: Result<f64, String>,

    #[serde(
        rename = "quantity",
        deserialize_with = "deserialize_as_f64_loose_or_string",
        default = "default_quantity"
    )]
    pub quantity: Result<f64, String>,

    #[serde(
        rename = "total_amount",
        deserialize_with = "deserialize_as_f64_loose_or_string",
        default = "default_total_amount"
    )]
    pub total_amount: Result<f64, String>,

    #[serde(
        rename = "order_date",
        deserialize_with = "deserialize_as_datetime_loose_or_string",
        default = "default_order_date"
    )]
    pub order_date: Result<NaiveDateTime, String>,

    #[serde(
        rename = "delivery_date",
        deserialize_with = "deserialize_as_date_loose_or_none",
        default = "default_delivery_date"
    )]
    pub delivery_date: Option<NaiveDate>,

    #[serde(
        rename = "order_time",
        deserialize_with = "deserialize_as_time_loose_or_string",
        default = "default_order_time"
    )]
    pub order_time: Result<NaiveTime, String>,

    #[serde(rename = "transaction_id")]
    pub transaction_id: String,

    #[serde(
        rename = "discount_rate",
        deserialize_with = "deserialize_as_f64_loose_or_string",
        default = "default_discount_rate"
    )]
    pub discount_rate: Result<f64, String>,

    #[serde(rename = "notes", default)]
    pub notes: Option<String>,
}

fn default_price() -> Result<f64, String> {
    Err("empty".to_string())
}

fn default_quantity() -> Result<f64, String> {
    Err("empty".to_string())
}

fn default_total_amount() -> Result<f64, String> {
    Err("empty".to_string())
}

fn default_order_date() -> Result<NaiveDateTime, String> {
    Err("empty".to_string())
}

fn default_delivery_date() -> Option<NaiveDate> {
    None
}

fn default_order_time() -> Result<NaiveTime, String> {
    Err("empty".to_string())
}

fn default_discount_rate() -> Result<f64, String> {
    Err("empty".to_string())
}

