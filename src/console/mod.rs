mod import_prices;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // 16:00 to 23:00 in Taipei. Later runs pick up the day's prices if the exchange publishes them late.
    schedule
        .command("prices:import")
        .weekdays()
        .hourly()
        .between("08:00", "15:00")
        .without_overlapping();
}
