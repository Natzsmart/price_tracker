use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize)]
pub struct PriceResponse {
    #[serde(flatten)]
    pub coins: HashMap<String, CoinPrice>,
}

#[derive(Debug, Deserialize)]
pub struct CoinPrice {
    pub usd: f64,
    pub usd_24h_change: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub coin: String,
    pub amount: f64,
    pub action: String,
    pub timestamp: DateTime<Utc>,
    pub price_at_time: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppData {
    pub watchlist: Vec<String>,
    pub portfolio: HashMap<String, f64>,
    pub transactions: Vec<Transaction>,
    pub cost_basis: HashMap<String, f64>,
}

impl AppData {
    pub fn new() -> Self {
        AppData {
            watchlist: Vec::new(),
            portfolio: HashMap::new(),
            transactions: Vec::new(),
            cost_basis: HashMap::new(),
        }
    }
}