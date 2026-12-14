use app::models::{Comment, Media, Post, Revision, Site, Term, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn owner(app: &Application) -> laravel::Result<User> {
    app.post("/admin/install")
        .json(json!({"title":"Export","name":"Owner","email":"export@example.com","password":"long-export-password"}))
        .await
        .assert_ok();
    User::find_or_fail(Site::find_or_fail(1).await?.admin_id).await
}

#[laravel::test]
async fn export_keeps_private_states_relations_and_revisions_without_accounts(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    let term = create!(Term {
        name: "Rust",
        slug: "export-rust",
        kind: "tag"
    })
    .await?;
    let post = create!(Post {
        title: "Private",
        slug: "export-private",
        body: "Original",
        workflow: "private",
        term_ids: laravel::db::Json(vec![term.id])
    })
    .await?;
    let page = create!(Post {
        title: "Page",
        slug: "export-page",
        body: "Page body",
        kind: "page",
        deleted_at: laravel::now()
    })
    .await?;
    create!(Comment {
        post_id: post.id,
        author: "Reader",
        body: "Pending"
    })
    .await?;
    create!(Revision {
        post_id: post.id,
        version: 1_u64,
        title: "Old",
        slug: "export-private",
        body: "Old text",
        term_ids: laravel::db::Json(vec![term.id])
    })
    .await?;
    create!(Media {
        name: "image",
        path: "media/example.png",
        mime: "image/png",
        size: 8_u64
    })
    .await?;
    update!(Term::query().filter(Term::id.eq(term.id)){deleted_at:laravel::now()}).await?;
    app.get("/admin/content-export")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "milu-content-v1.json")
        .assert_header("cache-control", "no-store")
        .assert_json_path("format", "milu.content")
        .assert_json_path("schema_version", 1)
        .assert_json_path("includes_media_files", false)
        .assert_json_path("posts.0.workflow", "private")
        .assert_json_path("posts.0.term_ids.0", term.id)
        .assert_json_path("posts.1.id", page.id)
        .assert_json_count_at("posts", 2)
        .assert_json_count_at("terms", 1)
        .assert_json_count_at("media", 1)
        .assert_json_count_at("comments", 1)
        .assert_json_count_at("revisions", 1)
        .assert_json_missing_path("users")
        .assert_json_missing_path("site.admin_id");
    app.assert_database_count("posts", 2).await;
    Ok(())
}

#[laravel::test]
async fn export_rejects_guests_editors_and_oversized_content(app: Application) -> laravel::Result<()> {
    let user = owner(&app).await?;
    app.get("/admin/content-export")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    let editor = create!(User {
        name: "Editor",
        email: "export-editor@example.com",
        password: "long-editor-password",
        role: "editor"
    })
    .await?;
    app.get("/admin/content-export")
        .acting_as(&editor)
        .await
        .assert_forbidden();
    create!(Post {
        title: "Large",
        slug: "large-export",
        body: "x".repeat(8 * 1024 * 1024 + 1)
    })
    .await?;
    app.get("/admin/content-export")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_status(422)
        .assert_header_missing("content-disposition");
    update!(Post::query() { body: "\u{0001}".repeat(3*1024*1024) }).await?;
    app.get("/admin/content-export")
        .acting_as(&user)
        .header("Accept", "application/json")
        .await
        .assert_status(422)
        .assert_header_missing("content-disposition");
    Ok(())
}
