use laravel::console::{Console, command};

use crate::actions::{orders, prices};

/// Import the latest closing prices and settle the orders waiting for them
#[command("prices:import")]
async fn import_prices(console: &mut Console) -> laravel::Result<()> {
    let date = prices::import().await?;
    let settled = orders::follow_session(date).await? + orders::settle(date).await?;

    console.success(format!("已匯入 {date} 的股價，結算了 {settled} 筆委託"));

    Ok(())
}
