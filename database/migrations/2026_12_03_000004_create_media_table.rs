use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.string("name");
            table.string("path").unique();
            table.string("mime");
            table.big_integer("size");
            table.string("alt").default("");
            table.timestamps();
        })
        .await
}
