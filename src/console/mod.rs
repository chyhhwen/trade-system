mod import_prices;
mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::prices;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // Checked every minute, so a site started after it missed a day's prices catches up at once.
    schedule
        .command("prices:import")
        .every_minute()
        .when(prices::are_due)
        .without_overlapping();
}
