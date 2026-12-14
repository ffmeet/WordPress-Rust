use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn editor_is_served_locally_with_javascript_headers(app: Application) {
    app.get("/admin/assets/editor.js")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/javascript")
        .assert_header("x-content-type-options", "nosniff")
        .assert_see("MiluTiptap");
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("/admin/assets/editor.js")
        .assert_dont_see("__MILU_EDITOR__");
}
