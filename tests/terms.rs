use app::models::{Post, Site, Term, User};
use laravel::testing::prelude::*;

async fn owner(app: &Application) -> laravel::Result<User> {
    app.post("/admin/install").json(json!({"title":"Taxonomy","name":"Owner","email":"taxonomy@example.com","password":"long-taxonomy-password"})).await.assert_ok();
    User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await
}

#[laravel::test]
async fn term_edits_are_versioned_and_trash_can_be_restored(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    app.post("/admin/terms")
        .acting_as(&user)
        .json(json!({"name":"News","slug":"news","kind":"category"}))
        .await
        .assert_ok();
    let term = Term::query().first_or_fail().await?;
    let url = format!("/admin/terms/{}", term.id);
    app.put(&url)
        .acting_as(&user)
        .json(json!({"name":"Updates","slug":"updates","version":1,"kind":"tag"}))
        .await
        .assert_ok();
    assert_eq!(Term::find_or_fail(term.id).await?.kind, "category");
    app.put(&url)
        .acting_as(&user)
        .json(json!({"name":"Stale","slug":"stale","version":1}))
        .await
        .assert_status(409);
    app.post("/admin/terms")
        .acting_as(&user)
        .json(json!({"name":"Other","slug":"other","kind":"tag"}))
        .await
        .assert_ok();
    app.put(&url)
        .acting_as(&user)
        .json(json!({"name":"Duplicate","slug":"other","version":2}))
        .await
        .assert_status(409);
    app.delete(&url).json(json!({"version":2})).await.assert_unauthorized();
    app.delete(&url)
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_ok();
    assert!(Term::find_or_fail(term.id).await?.deleted_at.is_some());
    app.put(&url)
        .acting_as(&user)
        .json(json!({"name":"Deleted","slug":"deleted","version":3}))
        .await
        .assert_status(409);
    app.post(format!("{url}/restoration"))
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_status(409);
    app.post(format!("{url}/restoration"))
        .acting_as(&user)
        .json(json!({"version":3}))
        .await
        .assert_ok();
    assert!(Term::find_or_fail(term.id).await?.deleted_at.is_none());
    Ok(())
}

#[laravel::test]
async fn used_terms_cannot_be_trashed_and_trashed_terms_cannot_be_assigned(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    app.post("/admin/terms")
        .acting_as(&user)
        .json(json!({"name":"Rust","slug":"rust","kind":"tag"}))
        .await
        .assert_ok();
    let term = Term::query().first_or_fail().await?;
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"Article","slug":"taxonomy-post","body":"Original","term_ids":[term.id]}))
        .await
        .assert_ok();
    let post = Post::query().first_or_fail().await?;
    let term_url = format!("/admin/terms/{}", term.id);
    app.delete(&term_url)
        .acting_as(&user)
        .json(json!({"version":1}))
        .await
        .assert_status(422);
    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({"version":1}))
        .await
        .assert_ok();
    app.delete(&term_url)
        .acting_as(&user)
        .json(json!({"version":1}))
        .await
        .assert_status(422);
    app.post(format!("/admin/posts/{}/restoration", post.id))
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_ok();
    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({"title":"Article","slug":"taxonomy-post","body":"Detached","version":3,"term_ids":[]}))
        .await
        .assert_ok();
    app.delete(&term_url)
        .acting_as(&user)
        .json(json!({"version":1}))
        .await
        .assert_ok();
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"Invalid","slug":"invalid-taxonomy","body":"Body","term_ids":[term.id]}))
        .await
        .assert_status(422);
    app.assert_database_count("posts", 1).await;
    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({"title":"Article","slug":"taxonomy-post","body":"Restore","version":4,"term_ids":[term.id]}))
        .await
        .assert_status(422);
    app.assert_database_count("revisions", 1).await;
    app.post(format!("{term_url}/restoration"))
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_ok();
    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({"title":"Article","slug":"taxonomy-post","body":"Restore","version":4,"term_ids":[term.id]}))
        .await
        .assert_ok();
    assert_eq!(Post::find_or_fail(post.id).await?.term_ids.0, vec![term.id]);
    Ok(())
}
