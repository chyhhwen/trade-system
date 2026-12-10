use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table
                .big_integer("usd_cash")
                .default(3_000_000)
                .after("cash")
                .comment("US cents");
        })
        .await
}
