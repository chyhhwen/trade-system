use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stocks", |table| {
            table.id();
            table.string("code").length(10).unique();
            table.string("name");
            table.string("kind").length(10);
            table.timestamps();
        })
        .await
}
