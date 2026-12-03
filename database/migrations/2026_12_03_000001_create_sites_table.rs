use laravel::db::AnyTransaction;
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sites", |table| {
            table.big_integer("id").primary();
            table.string("title");
            table.big_integer("admin_id");
        })
        .await
}
