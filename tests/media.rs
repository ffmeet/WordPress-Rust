use app::models::{Media, Site, User};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

async fn owner(app: &Application) -> laravel::Result<User> {
    app.post("/admin/install")
        .json(json!({"title":"Media test","name":"Owner","email":"media@example.com","password":"long-media-password"}))
        .await
        .assert_ok();
    User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await
}

#[laravel::test]
async fn administrator_can_upload_search_and_describe_media(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("public")?;
    let user = owner(&app).await?;
    app.post("/admin/media")
        .acting_as(&user)
        .attach("file", Attachment::fake_image("story.png", 32, 32))
        .await
        .assert_ok();
    let media = Media::query().first_or_fail().await?;
    assert_eq!(media.mime, "image/png");
    assert!(media.path.starts_with("media/"));
    app.get("/admin/media?search=story")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1);
    app.put(format!("/admin/media/{}", media.id))
        .acting_as(&user)
        .json(json!({"name":"Cover image","alt":"A forest in spring"}))
        .await
        .assert_ok();
    app.assert_database_has("media", json!({"id":media.id,"alt":"A forest in spring"}))
        .await;
    Ok(())
}

#[laravel::test]
async fn media_upload_rejects_guests_and_disguised_scripts(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("public")?;
    let user = owner(&app).await?;
    app.post("/admin/media")
        .header("Accept", "application/json")
        .attach("file", Attachment::fake_image("guest.png", 8, 8))
        .await
        .assert_unauthorized();
    app.post("/admin/media")
        .acting_as(&user)
        .header("Accept", "application/json")
        .attach(
            "file",
            Attachment::from_data(b"<script>alert(1)</script>".to_vec(), "fake.png"),
        )
        .await
        .assert_status(422);
    app.assert_database_count("media", 0).await;
    Ok(())
}
