use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.boolean("comments_enabled").default(true);
        })
        .await?;
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.string("author");
            table.text("body");
            table.string("status").default("pending").index();
            table.big_integer("version").default(1);
            table.timestamps();
            table.index(["post_id", "status"]);
        })
        .await
}
