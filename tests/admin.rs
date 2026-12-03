use app::models::{Post, Site, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn installation() -> serde_json::Value {
    json!({"title":"Milu test", "name":"Owner", "email":"owner@example.com", "password":"a-long-test-password"})
}

#[laravel::test]
async fn installation_is_single_use(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    app.post("/admin/install").json(installation()).await.assert_status(409);
    app.assert_database_count("users", 1).await;
    app.assert_database_count("sites", 1).await;
    Ok(())
}

#[laravel::test]
async fn guests_cannot_write_posts(app: Application) {
    app.post("/admin/posts")
        .json(json!({"title":"Unauthorized", "slug":"unauthorized", "body":"Body"}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn administrator_can_save_publish_and_retract(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    let site = Site::find_or_fail(1).await?;
    let user = User::find_or_fail(site.admin_id).await?;
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"First", "slug":"first", "body":"Content"}))
        .await
        .assert_ok();
    let post = Post::query().first_or_fail().await?;
    app.get("/api/posts").await.assert_json_count(0);
    app.post(format!("/admin/posts/{}/publication", post.id))
        .acting_as(&user)
        .json(json!({"version":1}))
        .await
        .assert_ok();
    app.get("/api/posts").await.assert_json_count(1);
    app.delete(format!("/admin/posts/{}/publication", post.id))
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_ok();
    app.get("/api/posts").await.assert_json_count(0);
    let outsider = create!(User {
        name: "Other",
        email: "other@example.com",
        password: "some-other-password"
    })
    .await?;
    app.get("/admin/posts").acting_as(&outsider).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn installation_rejects_weak_passwords(app: Application) {
    let mut input = installation();
    input["password"] = json!("short");
    app.post("/admin/install").json(input).await.assert_status(422);
    app.assert_database_count("sites", 0).await;
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn login_checks_credentials_and_logout_revokes_session(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    app.post("/admin/login")
        .json(json!({"email":"owner@example.com","password":"wrong-password"}))
        .await
        .assert_status(422);
    let login = app
        .post("/admin/login")
        .json(json!({"email":"owner@example.com","password":"a-long-test-password"}))
        .await;
    login.assert_ok();
    app.get("/admin/posts").with_cookies_from(&login).await.assert_ok();
    let logout = app.post("/admin/logout").with_cookies_from(&login).await;
    logout.assert_ok();
    app.get("/admin/posts")
        .with_cookies_from(&logout)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn pagination_search_and_counts_cover_more_than_one_hundred_posts(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    let user = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    for index in 0..105 {
        create!(Post {
            title: format!("Article {index}"),
            slug: format!("article-{index}"),
            body: "Content"
        })
        .await?;
    }
    app.get("/admin/posts?page=6&per_page=20")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 5)
        .assert_json(json!({"meta":{"total":105},"counts":{"all":105,"draft":105}}));
    app.get("/admin/posts?search=article-104")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1)
        .assert_json(json!({"data":[{"slug":"article-104"}],"meta":{"total":1}}));
    Ok(())
}

#[laravel::test]
async fn stale_updates_are_rejected_and_trashed_posts_are_private(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    let user = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    let post = create!(Post {
        title: "Original",
        slug: "original",
        body: "Body",
        workflow: "published",
        published_at: laravel::now()
    })
    .await?;
    let url = format!("/admin/posts/{}", post.id);
    app.put(&url)
        .acting_as(&user)
        .json(json!({"title":"Updated","slug":"original","body":"New body","version":1}))
        .await
        .assert_ok();
    app.put(&url)
        .acting_as(&user)
        .json(json!({"title":"Stale","slug":"original","body":"Lost","version":1}))
        .await
        .assert_status(409);
    app.assert_database_has("posts", json!({"id":post.id,"title":"Updated","version":2}))
        .await;
    app.delete(&url)
        .acting_as(&user)
        .json(json!({"version":2}))
        .await
        .assert_ok();
    app.get("/api/posts").await.assert_json_count(0);
    app.get("/admin/posts?status=trash")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1);
    app.post(format!("{url}/restoration"))
        .acting_as(&user)
        .json(json!({"version":3}))
        .await
        .assert_ok();
    app.get("/api/posts").await.assert_json_count(0);
    app.assert_database_has(
        "posts",
        json!({"id":post.id,"published_at":null,"deleted_at":null,"version":4}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn pages_and_taxonomies_are_separate_and_validated(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    let user = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    app.post("/admin/terms")
        .acting_as(&user)
        .json(json!({"name":"Rust","slug":"rust","kind":"category"}))
        .await
        .assert_ok();
    let term = app::models::Term::query().first_or_fail().await?;
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"Article","slug":"article","body":"Body","kind":"post","term_ids":[term.id]}))
        .await
        .assert_ok();
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"About","slug":"about","body":"About us","kind":"page"}))
        .await
        .assert_ok();
    app.get("/admin/posts?kind=page")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1)
        .assert_json(json!({"data":[{"slug":"about","kind":"page"}]}));
    app.get("/admin/posts")
        .acting_as(&user)
        .await
        .assert_json_count_at("data", 1)
        .assert_json(json!({"data":[{"term_ids":[term.id]}]}));
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({"title":"Invalid","slug":"invalid","body":"Body","kind":"page","term_ids":[term.id]}))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn publishing_states_keep_pending_private_and_future_content_hidden(app: Application) -> laravel::Result<()> {
    app.post("/admin/install").json(installation()).await.assert_ok();
    let user = User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await?;
    let post = create!(Post {
        title: "States",
        slug: "states",
        body: "Content"
    })
    .await?;
    let url = format!("/admin/posts/{}/publishing", post.id);
    for (i, state) in ["pending", "private", "scheduled"].iter().enumerate() {
        app.post(&url)
            .acting_as(&user)
            .json(json!({"version":i+1,"status":state,"published_at":"2099-01-01T00:00:00Z"}))
            .await
            .assert_ok();
        app.get("/api/posts").await.assert_json_count(0);
    }
    app.post(&url)
        .acting_as(&user)
        .json(json!({"version":4,"status":"scheduled","published_at":"2000-01-01T00:00:00Z"}))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&user)
        .json(json!({"version":4,"status":"published"}))
        .await
        .assert_ok();
    app.get("/api/posts").await.assert_json_count(1);
    app.post(&url)
        .acting_as(&user)
        .json(json!({"version":4,"status":"private"}))
        .await
        .assert_status(409);
    Ok(())
}
