use app::models::{Post, Site, User};
use laravel::testing::prelude::*;

async fn owner(app: &Application) -> laravel::Result<User> {
    app.post("/admin/install").json(json!({"title":"Original","name":"Owner","email":"settings@example.com","password":"long-settings-password"})).await.assert_ok();
    User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await
}

#[laravel::test]
async fn settings_are_owner_only_versioned_and_public_metadata_excludes_private_fields(
    app: Application,
) -> laravel::Result<()> {
    app.get("/api/site").await.assert_not_found();
    let owner = owner(&app).await?;
    app.get("/admin/settings")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post("/admin/users")
        .acting_as(&owner)
        .json(json!({"name":"Editor","email":"settings-editor@example.com","password":"long-editor-password"}))
        .await
        .assert_ok();
    let editor = User::query()
        .filter(User::email.eq("settings-editor@example.com"))
        .first_or_fail()
        .await?;
    app.get("/admin/settings").acting_as(&editor).await.assert_forbidden();
    let payload = json!({"title":"Updated","description":"A publication","default_comments":false,"version":1,"admin_id":editor.id});
    app.put("/admin/settings")
        .acting_as(&editor)
        .json(payload.clone())
        .await
        .assert_forbidden();
    app.put("/admin/settings")
        .acting_as(&owner)
        .json(payload.clone())
        .await
        .assert_ok();
    app.put("/admin/settings")
        .acting_as(&owner)
        .json(payload)
        .await
        .assert_status(409);
    app.get("/api/site")
        .await
        .assert_exact_json(json!({"title":"Updated","description":"A publication"}));
    assert_eq!(Site::find_or_fail(1).await?.admin_id, owner.id);
    app.put("/admin/settings")
        .acting_as(&owner)
        .json(json!({"title":"","description":"","default_comments":true,"version":2}))
        .await
        .assert_status(422);
    app.put("/admin/settings")
        .acting_as(&owner)
        .json(json!({"title":"Updated","description":"","default_comments":false,"version":2}))
        .await
        .assert_ok();
    assert_eq!(Site::find_or_fail(1).await?.description, "");
    Ok(())
}

#[laravel::test]
async fn discussion_defaults_apply_only_to_new_articles(app: Application) -> laravel::Result<()> {
    let owner = owner(&app).await?;
    app.post("/admin/posts")
        .acting_as(&owner)
        .json(json!({"title":"Before","slug":"before-default","body":"Content"}))
        .await
        .assert_ok();
    let before = Post::query()
        .filter(Post::slug.eq("before-default"))
        .first_or_fail()
        .await?;
    assert!(before.comments_enabled);
    app.put("/admin/settings")
        .acting_as(&owner)
        .json(json!({"title":"Original","description":null,"default_comments":false,"version":1}))
        .await
        .assert_ok();
    app.post("/admin/posts")
        .acting_as(&owner)
        .json(json!({"title":"After","slug":"after-default","body":"Content"}))
        .await
        .assert_ok();
    assert!(
        !Post::query()
            .filter(Post::slug.eq("after-default"))
            .first_or_fail()
            .await?
            .comments_enabled
    );
    assert!(Post::find_or_fail(before.id).await?.comments_enabled);
    Ok(())
}
