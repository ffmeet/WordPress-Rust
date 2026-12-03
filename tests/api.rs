use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_milu_and_framework_versions(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "name": "Milu", "version": "0.1.0", "laravel": laravel::VERSION }));
}
