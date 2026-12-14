use app::models::{Comment, Post, Site, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn owner(app: &Application) -> laravel::Result<User> {
    app.post("/admin/install").json(json!({"title":"Comments","name":"Owner","email":"comments@example.com","password":"long-comment-password"})).await.assert_ok();
    User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await
}

#[laravel::test]
async fn visitor_comment_needs_approval_and_can_be_restored_from_trash(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let post = create!(Post {
        title: "Discussion",
        slug: "discussion",
        body: "Content",
        workflow: "published",
        published_at: laravel::now()
    })
    .await?;
    let url = format!("/api/posts/{}/comments", post.id);
    app.post(&url)
        .json(json!({"author":"Reader","body":"A helpful comment","status":"approved"}))
        .await
        .assert_ok();
    app.get(&url).await.assert_json_count_at("data", 0);
    let comment = Comment::query().first_or_fail().await?;
    let moderation = format!("/admin/comments/{}", comment.id);
    app.put(&moderation)
        .acting_as(&user)
        .json(json!({"status":"approved","version":1}))
        .await
        .assert_ok();
    app.get(&url).await.assert_json_count_at("data", 1);
    app.put(&moderation)
        .acting_as(&user)
        .json(json!({"status":"trash","version":1}))
        .await
        .assert_status(409);
    app.put(&moderation)
        .acting_as(&user)
        .json(json!({"status":"trash","version":2}))
        .await
        .assert_ok();
    app.get(&url).await.assert_json_count_at("data", 0);
    app.put(&moderation)
        .acting_as(&user)
        .json(json!({"status":"approved","version":3}))
        .await
        .assert_status(409);
    app.put(&moderation)
        .acting_as(&user)
        .json(json!({"status":"pending","version":3}))
        .await
        .assert_ok();
    app.get(&url).await.assert_json_count_at("data", 0);
    Ok(())
}

#[laravel::test]
async fn hidden_and_closed_posts_do_not_accept_comments(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let post = create!(Post {
        title: "Draft",
        slug: "draft-comments",
        body: "Private"
    })
    .await?;
    app.post(format!("/api/posts/{}/comments", post.id))
        .json(json!({"author":"Reader","body":"Hidden"}))
        .await
        .assert_not_found();
    let public = create!(Post {
        title: "Public",
        slug: "closed-comments",
        body: "Content",
        workflow: "published",
        published_at: laravel::now()
    })
    .await?;
    app.put(format!("/admin/posts/{}/discussion", public.id))
        .acting_as(&user)
        .json(json!({"version":1,"enabled":false}))
        .await
        .assert_ok();
    app.post(format!("/api/posts/{}/comments", public.id))
        .json(json!({"author":"Reader","body":"Closed"}))
        .await
        .assert_forbidden();
    app.get("/admin/comments")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.assert_database_count("comments", 0).await;
    Ok(())
}

#[laravel::test]
async fn comments_are_rate_limited_and_honeypot_is_rejected(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Limits",
        slug: "comment-limits",
        body: "Content",
        workflow: "published",
        published_at: laravel::now()
    })
    .await?;
    let url = format!("/api/posts/{}/comments", post.id);
    app.post(&url)
        .json(json!({"author":"Bot","body":"Spam","website":"https://example.com"}))
        .await
        .assert_status(422);
    for _ in 0..3 {
        app.post(&url)
            .json(json!({"author":"Reader","body":"Comment"}))
            .await
            .assert_ok();
    }
    app.post(&url)
        .json(json!({"author":"Reader","body":"Too many"}))
        .await
        .assert_status(429);
    app.assert_database_count("comments", 3).await;
    Ok(())
}
