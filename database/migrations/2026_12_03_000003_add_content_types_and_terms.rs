use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.string("kind").default("post").index();
            table.string("workflow").default("draft").index();
            table.json("term_ids").default("[]");
        })
        .await?;
    laravel::db::query!(
        tx,
        "UPDATE posts SET workflow = 'published' WHERE published_at IS NOT NULL"
    )
    .update()
    .await?;
    tx.schema()
        .create("terms", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("kind").index();
            table.timestamps();
        })
        .await
}
