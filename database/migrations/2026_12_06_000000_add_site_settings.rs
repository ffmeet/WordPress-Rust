use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sites", |table| {
            table.text("description").default("");
            table.boolean("default_comments").default(true);
            table.big_integer("version").default(1);
        })
        .await
}
