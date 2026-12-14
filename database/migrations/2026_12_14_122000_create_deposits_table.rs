use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deposits", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("market").length(10);
            table.big_integer("amount").comment("NT dollars, or US cents");
            table.timestamps();
        })
        .await
}
