# RustChain Monitor 🦀

A CLI-based cryptocurrency portfolio tracker built in Rust.

## What it does

- Fetches live crypto prices asynchronously from the CoinGecko API
- Lets you manage a personal watchlist of coins
- Tracks portfolio holdings and calculates real-time profit/loss
- Records timestamped buy/sell transactions stored locally as JSON

## How to run

Make sure you have Rust installed, then:
```text
git clone https://github.com/Natzsmart/price_tracker
cd price_tracker
cargo run
```

## Rust concepts demonstrated

| Concept | Where used |
|---|---|
| Structs & impl blocks | `model.rs` — AppData, Transaction, CoinPrice |
| Enums & Option/Result | Error handling throughout, `usd_24h_change: Option<f64>` |
| Ownership & Borrowing | Functions take `&data` or `&mut data` deliberately |
| HashMap & Vec | Portfolio and watchlist storage |
| Async/Await + Tokio | All API calls in `api.rs` and `main.rs` |
| Traits (Serialize/Deserialize) | serde traits on all structs |
| Modules | `mod model`, `mod api`, `mod storage` |
| File I/O | `storage.rs` — reading and writing JSON to disk |
| Iterators | `view_transactions`, `view_portfolio` loops |
| Error propagation (`?`) | `api.rs` fetch function |

## Project structure

```text
price_tracker/
├── Cargo.toml
└── src/
    ├── main.rs       # Menu system and user interaction
    ├── api.rs        # Async HTTP calls to CoinGecko
    ├── model.rs      # All data structs
    └── storage.rs    # Local JSON file persistence
```

## Data storage

All data is saved automatically to `~/.rustchain_data.json` after every action.