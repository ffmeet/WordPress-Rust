use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.big_integer("version").default(1);
            table.timestamp("deleted_at").nullable().index();
        })
        .await
}
