use reqwest::Error;
use crate::model::PriceResponse;
// use serde_json;

// pub async fn fetch_price(coin: &str) -> Result<PriceResponse, Error> {
//     let url = format!(
//         "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd&include_24hr_change=true",
//         coin
//     );

//     let response = reqwest::get(&url)
//         .await?
//         .json::<PriceResponse>()
//         .await?;

//     Ok(response)
// }


// pub async fn fetch_price(coin: &str) -> Result<PriceResponse, Error> {
//     let url = format!(
//         "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd&include_24hr_change=true",
//         coin
//     );

//     let raw = reqwest::get(&url)
//         .await?
//         .text()
//         .await?;

//     println!("Raw response: {}", raw);

//     let response = serde_json::from_str::<PriceResponse>(&raw).unwrap();

//     Ok(response)
// }


pub async fn fetch_price(coin: &str) -> Result<PriceResponse, Error> {
    let url = format!(
        "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd&include_24hr_change=true",
        coin
    );

    let client = reqwest::Client::new();

    let response = client
        .get(&url)
        .header("User-Agent", "price_tracker/1.0")
        .send()
        .await?
        .json::<PriceResponse>()
        .await?;

    Ok(response)
}