use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("stock_id").constrained().restrict_on_delete();
            table.string("side").length(10);
            table.decimal("price", 8, 2);
            table.big_integer("quantity");
            table.big_integer("reserved").comment("Cash held for a pending buy order");
            table.date("trade_date").comment("First session the order can fill in");
            table.string("status").length(10).default("pending");
            table.decimal("filled_price", 8, 2).nullable();
            table.big_integer("amount").default(0);
            table.big_integer("fee").default(0);
            table.big_integer("tax").default(0);
            table.date("settled_on").nullable().comment("Day whose prices filled or expired the order");
            table.timestamps();

            table.index(["user_id", "status"]);
            table.index(["status", "trade_date"]);
        })
        .await
}
