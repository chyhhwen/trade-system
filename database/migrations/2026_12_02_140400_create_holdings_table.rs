use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("holdings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("stock_id").constrained().restrict_on_delete();
            table.big_integer("quantity");
            table.big_integer("cost").comment("What the remaining shares cost, with fees");
            table.timestamps();

            table.unique(["user_id", "stock_id"]);
        })
        .await
}
