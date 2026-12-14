use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("revisions", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.big_integer("version");
            table.string("title");
            table.string("slug");
            table.text("body");
            table.json("term_ids");
            table.timestamps();
            table.unique(["post_id", "version"]);
        })
        .await
}
