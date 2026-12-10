use laravel::console::{Console, command};

use crate::actions::us_prices;

/// Import the US closing prices that came out since the last import and settle the orders waiting for them
#[command("us-prices:import")]
async fn import_us_prices(console: &mut Console) -> laravel::Result<()> {
    let days = us_prices::import().await?;

    if days.is_empty() {
        console.info("還沒有新的美股收盤價。");
    }

    for (date, settled) in days {
        console.success(format!("已匯入 {date} 的美股股價，結算了 {settled} 筆委託"));
    }

    Ok(())
}
