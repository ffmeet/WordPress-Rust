use app::models::{Site, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn team_accounts_cannot_manage_users_and_disabling_revokes_access(app: Application) -> laravel::Result<()> {
    app.post("/admin/install")
        .json(json!({"title":"Team","name":"Owner","email":"owner@example.com","password":"long-owner-password"}))
        .await
        .assert_ok();
    let owner = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    app.post("/admin/users")
        .json(json!({"name":"Guest","email":"guest@example.com","password":"long-guest-password"}))
        .await
        .assert_unauthorized();
    app.post("/admin/users")
        .acting_as(&owner)
        .json(json!({"name":"Weak","email":"weak@example.com","password":"short"}))
        .await
        .assert_status(422);

    app.post("/admin/users")
        .acting_as(&owner)
        .json(json!({"name":"Editor","email":"editor@example.com","password":"long-editor-password"}))
        .await
        .assert_ok();
    let editor = User::query()
        .filter(User::email.eq("editor@example.com"))
        .first_or_fail()
        .await?;
    app.get("/admin/posts").acting_as(&editor).await.assert_ok();
    app.get("/admin/users").acting_as(&editor).await.assert_forbidden();
    app.put(format!("/admin/users/{}", owner.id))
        .acting_as(&owner)
        .json(json!({"disabled":true,"version":1}))
        .await
        .assert_forbidden();
    app.put(format!("/admin/users/{}", editor.id))
        .acting_as(&owner)
        .json(json!({"disabled":true,"version":1}))
        .await
        .assert_ok();
    app.get("/admin/posts").acting_as(&editor).await.assert_forbidden();
    app.post("/admin/login")
        .json(json!({"email":"editor@example.com","password":"long-editor-password"}))
        .await
        .assert_forbidden();
    app.put(format!("/admin/users/{}", editor.id))
        .acting_as(&owner)
        .json(json!({"disabled":false,"version":1}))
        .await
        .assert_status(409);
    Ok(())
}

#[laravel::test]
async fn profile_changes_are_versioned_and_cannot_change_access(app: Application) -> laravel::Result<()> {
    app.post("/admin/install")
        .json(
            json!({"title":"Profile","name":"Owner","email":"profile@example.com","password":"long-profile-password"}),
        )
        .await
        .assert_ok();
    let owner = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    app.put("/admin/profile")
        .acting_as(&owner)
        .json(json!({"name":"Updated","version":1,"disabled":true,"role":"admin"}))
        .await
        .assert_ok();
    let updated = User::find_or_fail(owner.id).await?;
    assert_eq!(updated.name, "Updated");
    assert!(!updated.disabled);
    assert_eq!(updated.role, "member");
    app.put("/admin/profile")
        .acting_as(&owner)
        .json(json!({"name":"Stale","version":1}))
        .await
        .assert_status(409);
    Ok(())
}
