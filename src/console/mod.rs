mod import_prices;
mod import_us_prices;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::{prices, us_prices};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // Checked every minute, so a site started after it missed a day's prices catches up at once.
    schedule
        .command("prices:import")
        .every_minute()
        .when(prices::are_due)
        .without_overlapping();

    // Massive allows five requests a minute, which the import paces itself to, so it may run for minutes.
    schedule
        .command("us-prices:import")
        .every_minute()
        .when(us_prices::are_due)
        .without_overlapping();
}
