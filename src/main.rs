// mod model;
// mod api;

// use std::io;
// use std::io::Write;

// #[tokio::main]
// async fn main() {
//     print!("Enter coin name (e.g. bitcoin, ethereum): ");
//     io::stdout().flush().unwrap();

//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     let coin = input.trim().to_lowercase();

//     match api::fetch_price(&coin).await {
//         Ok(data) => {
//             match data.coins.get(&coin) {
//                 Some(price) => {
//                     println!("\n Coin: {}", coin);
//                     println!(" Price: ${:.2}", price.usd);
//                     match price.usd_24h_change {
//                         Some(change) => println!(" 24h Change: {:.2}%", change),
//                         None => println!(" 24h Change: N/A"),
//                     }
//                 }
//                 None => println!("Coin '{}' not found in response.", coin),
//             }
//         }
//         Err(e) => println!("Error fetching price: {}", e),
//     }
// }



mod model;
mod api;
mod storage;

use std::io;
use std::io::Write;
use chrono;

fn print_menu() {
    println!("\n==============================");
    println!("   RustChain Monitor 🦀");
    println!("==============================");
    println!("1. View watchlist prices");
    println!("2. Add coin to watchlist");
    println!("3. Remove coin from watchlist");
    println!("4. View portfolio value");
    println!("5. Add transaction");
    println!("6. View transaction history");
    println!("7. Quit");
    println!("==============================");
    print!("Choose an option: ");
    io::stdout().flush().unwrap();
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_lowercase()
}

#[tokio::main]
async fn main() {
    let mut data = storage::load_data();

    loop {
        print_menu();

        let choice = get_input("");

        match choice.as_str() {
            "1" => view_watchlist(&data).await,
            "2" => add_to_watchlist(&mut data),
            "3" => remove_from_watchlist(&mut data),
            "4" => view_portfolio(&data).await,
            "5" => add_transaction(&mut data).await,
            "6" => view_transactions(&data),
            "7" => {
                println!("\nGoodbye!");
                break;
            }
            _ => println!("Invalid option. Try again."),
        }

        storage::save_data(&data);
    }
}

async fn view_watchlist(data: &model::AppData) {
    if data.watchlist.is_empty() {
        println!("\nYour watchlist is empty.");
        return;
    }

    let coins = data.watchlist.join(",");

    println!("\nFetching prices...");

    match api::fetch_price(&coins).await {
        Ok(response) => {
            println!("\n--- Watchlist Prices ---");
            for coin in &data.watchlist {
                match response.coins.get(coin) {
                    Some(price) => {
                        let change = price.usd_24h_change.unwrap_or(0.0);
                        println!(
                            " {} | ${:.2} | 24h: {:.2}%",
                            coin, price.usd, change
                        );
                    }
                    None => println!(" {} | price unavailable", coin),
                }
            }
        }
        Err(e) => println!("Failed to fetch prices: {}", e),
    }
}

fn add_to_watchlist(data: &mut model::AppData) {
    let coin = get_input("\nEnter coin name to add: ");

    if data.watchlist.contains(&coin) {
        println!("'{}' is already in your watchlist.", coin);
    } else {
        data.watchlist.push(coin.clone());
        println!("'{}' added to watchlist.", coin);
    }
}

fn remove_from_watchlist(data: &mut model::AppData) {
    let coin = get_input("\nEnter coin name to remove: ");

    if let Some(pos) = data.watchlist.iter().position(|c| c == &coin) {
        data.watchlist.remove(pos);
        println!("'{}' removed from watchlist.", coin);
    } else {
        println!("'{}' not found in watchlist.", coin);
    }
}

async fn view_portfolio(data: &model::AppData) {
    if data.portfolio.is_empty() {
        println!("\nYour portfolio is empty. Add transactions first.");
        return;
    }

    let coins = data.portfolio.keys().cloned().collect::<Vec<String>>().join(",");

    println!("\nFetching prices...");

    match api::fetch_price(&coins).await {
        Ok(response) => {
            println!("\n--- Portfolio Value ---");
            let mut total_value = 0.0;
            let mut total_cost = 0.0;

            for (coin, amount) in &data.portfolio {
                match response.coins.get(coin) {
                    Some(price) => {
                        let current_value = price.usd * amount;
                        let cost = data.cost_basis.get(coin).copied().unwrap_or(0.0);
                        let pnl = current_value - cost;
                        let pnl_symbol = if pnl >= 0.0 { "▲" } else { "▼" };

                        total_value += current_value;
                        total_cost += cost;

                        println!(
                            " {} | {} units | ${:.2} each | Value: ${:.2} | P&L: {} ${:.2}",
                            coin, amount, price.usd, current_value, pnl_symbol, pnl.abs()
                        );
                    }
                    None => println!(" {} | price unavailable", coin),
                }
            }

            let total_pnl = total_value - total_cost;
            let total_symbol = if total_pnl >= 0.0 { "▲" } else { "▼" };

            println!("------------------------------");
            println!(" Total Value:  ${:.2}", total_value);
            println!(" Total Cost:   ${:.2}", total_cost);
            println!(" Total P&L:    {} ${:.2}", total_symbol, total_pnl.abs());
        }
        Err(e) => println!("Failed to fetch prices: {}", e),
    }
}

async fn add_transaction(data: &mut model::AppData) {
    let coin = get_input("\nEnter coin name: ");
    let action = get_input("Action (buy/sell): ");
    let amount_str = get_input("Amount: ");

    let amount: f64 = match amount_str.trim().parse() {
        Ok(val) => val,
        Err(_) => {
            println!("Invalid amount.");
            return;
        }
    };

    println!("Fetching current price...");
    let price_at_time = match api::fetch_price(&coin).await {
        Ok(response) => {
            match response.coins.get(&coin) {
                Some(p) => p.usd,
                None => {
                    println!("Could not fetch price for '{}'. Transaction cancelled.", coin);
                    return;
                }
            }
        }
        Err(_) => {
            println!("Network error. Transaction cancelled.");
            return;
        }
    };

    let transaction = model::Transaction {
        coin: coin.clone(),
        amount,
        action: action.clone(),
        timestamp: chrono::Utc::now(),
        price_at_time,
    };

    data.transactions.push(transaction);

    let portfolio_entry = data.portfolio.entry(coin.clone()).or_insert(0.0);
    if action == "buy" {
        *portfolio_entry += amount;
        let cost_entry = data.cost_basis.entry(coin.clone()).or_insert(0.0);
        *cost_entry += amount * price_at_time;
    } else if action == "sell" {
        *portfolio_entry -= amount;
        if *portfolio_entry <= 0.0 {
            data.portfolio.remove(&coin);
            data.cost_basis.remove(&coin);
        }
    }

    println!(
        "Transaction recorded. Price at time: ${:.2}",
        price_at_time
    );
}

fn view_transactions(data: &model::AppData) {
    if data.transactions.is_empty() {
        println!("\nNo transactions yet.");
        return;
    }

    println!("\n--- Transaction History ---");
    for (i, tx) in data.transactions.iter().enumerate() {
        println!(
            " {}. {} {} {} | {}",
            i + 1,
            tx.action.to_uppercase(),
            tx.amount,
            tx.coin,
            tx.timestamp.format("%Y-%m-%d %H:%M UTC")
        );
    }
}