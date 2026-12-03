use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn public_feed_excludes_drafts_and_future_posts(app: Application) -> laravel::Result<()> {
    create!(Post {
        title: "Draft",
        slug: "draft",
        body: "Private",
        published_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    create!(Post {
        title: "Published",
        slug: "published",
        body: "Public",
        workflow: "published",
        published_at: laravel::now(),
    })
    .await?;
    create!(Post {
        title: "Scheduled",
        slug: "scheduled",
        body: "Future",
        workflow: "published",
        published_at: "2099-01-01T00:00:00Z".parse::<laravel::time::Timestamp>()?,
    })
    .await?;
    app.get("/api/posts")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json(json!([{ "slug": "published", "body": "Public" }]));
    Ok(())
}
