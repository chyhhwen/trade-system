use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stocks", |table| {
            table.string("market").length(10).default("tw").after("kind");

            table.index(["market", "code"]);
        })
        .await
}
