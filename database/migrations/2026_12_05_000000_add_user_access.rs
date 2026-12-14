use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("member");
            table.boolean("disabled").default(false);
            table.big_integer("version").default(1);
        })
        .await
}
