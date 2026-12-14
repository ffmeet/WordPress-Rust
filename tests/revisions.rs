use app::models::{Post, Revision, Site, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn successful_saves_keep_previous_content_and_conflicts_do_not_create_revisions(
    app: Application,
) -> laravel::Result<()> {
    app.post("/admin/install")
        .json(
            json!({"title":"History","name":"Owner","email":"history@example.com","password":"long-history-password"}),
        )
        .await
        .assert_ok();
    let owner = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    app.post("/admin/posts")
        .acting_as(&owner)
        .json(json!({"title":"Original","slug":"history","body":"First"}))
        .await
        .assert_ok();
    let post = Post::query().first_or_fail().await?;
    let url = format!("/admin/posts/{}", post.id);
    app.put(&url)
        .acting_as(&owner)
        .json(json!({"title":"Updated","slug":"history","body":"Second","version":1}))
        .await
        .assert_ok();
    app.put(&url)
        .acting_as(&owner)
        .json(json!({"title":"Conflict","slug":"history","body":"Stale","version":1}))
        .await
        .assert_status(409);
    app.assert_database_count("revisions", 1).await;
    let revision = Revision::query().first_or_fail().await?;
    assert_eq!(revision.title, "Original");
    assert_eq!(revision.body, "First");
    app.get(format!("{url}/revisions"))
        .acting_as(&owner)
        .await
        .assert_json_count_at("data", 1);
    app.get(format!("{url}/revisions/{}", revision.id))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.put(&url)
        .acting_as(&owner)
        .json(json!({"title":revision.title,"slug":revision.slug,"body":revision.body,"version":2}))
        .await
        .assert_ok();
    assert_eq!(Post::find_or_fail(post.id).await?.body, "First");
    app.assert_database_count("revisions", 2).await;
    Ok(())
}
