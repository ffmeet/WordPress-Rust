use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("terms", |table| {
            table.timestamp("deleted_at").nullable().index();
            table.big_integer("version").default(1);
        })
        .await
}
