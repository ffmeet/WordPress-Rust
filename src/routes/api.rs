use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/site", crate::http::handlers::site_settings::public);
    route.get("/posts/{post}/comments", crate::http::handlers::comments::index);
    route.post("/posts/{post}/comments", crate::http::handlers::comments::store);
    route.get("/version", async || {
        Json(json!({ "name": "Milu", "version": env!("CARGO_PKG_VERSION"), "laravel": laravel::VERSION }))
    });
    route.get("/pages", crate::http::handlers::posts::pages);
    route.get("/posts", crate::http::handlers::posts::index);

    route.fallback(async || laravel::abort(404));
}
