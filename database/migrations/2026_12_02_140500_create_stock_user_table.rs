use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_user", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("stock_id").constrained().cascade_on_delete();

            table.unique(["user_id", "stock_id"]);
        })
        .await
}
