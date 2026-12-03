use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daily_prices", |table| {
            table.id();
            table.foreign_id("stock_id").constrained().cascade_on_delete();
            table.date("date");
            table.decimal("open", 8, 2);
            table.decimal("high", 8, 2);
            table.decimal("low", 8, 2);
            table.decimal("close", 8, 2);
            table.decimal("change", 8, 2);
            table.big_integer("volume");

            table.unique(["stock_id", "date"]);
            table.index(["date"]);
        })
        .await
}
