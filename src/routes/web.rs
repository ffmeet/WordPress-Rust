use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, admin_posts};

pub fn routes(route: &mut Router) {
    route.get("/", admin::show);
    route.get("/admin", admin::show);
    route.get("/admin/assets/editor.js", admin::editor_asset);
    route.get("/login", admin::login_page);
    route.get("/admin/status", admin::status);
    route.post("/admin/install", admin::install);
    route.post("/admin/login", admin::login);
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.post("/admin/logout", admin::logout);
        route.get("/admin/content-export", crate::http::handlers::content_exports::show);
        route.get("/admin/settings", crate::http::handlers::site_settings::show);
        route.put("/admin/settings", crate::http::handlers::site_settings::update);
        route.get("/admin/profile", crate::http::handlers::users::show);
        route.put("/admin/profile", crate::http::handlers::users::profile);
        route.get("/admin/users", crate::http::handlers::users::index);
        route.post("/admin/users", crate::http::handlers::users::store);
        route.put("/admin/users/{user}", crate::http::handlers::users::update);
        route.get("/admin/comments", crate::http::handlers::comments::admin_index);
        route.put("/admin/comments/{comment}", crate::http::handlers::comments::update);
        route.put(
            "/admin/posts/{post}/discussion",
            crate::http::handlers::comments::settings,
        );
        route.get("/admin/media", crate::http::handlers::media::index);
        route.post("/admin/media", crate::http::handlers::media::store);
        route.put("/admin/media/{media}", crate::http::handlers::media::update);
        route.delete("/admin/media/{media}", crate::http::handlers::media::destroy);
        route.post(
            "/admin/media/{media}/restoration",
            crate::http::handlers::media::restore,
        );
        route.get("/admin/terms", crate::http::handlers::terms::index);
        route.post("/admin/terms", crate::http::handlers::terms::store);
        route.put("/admin/terms/{term}", crate::http::handlers::terms::update);
        route.delete("/admin/terms/{term}", crate::http::handlers::terms::destroy);
        route.post("/admin/terms/{term}/restoration", crate::http::handlers::terms::restore);
        route.post(
            "/admin/posts/{post}/publishing",
            crate::http::handlers::publications::store,
        );
        route.get("/admin/posts/{post}/revisions", crate::http::handlers::revisions::index);
        route.get(
            "/admin/posts/{post}/revisions/{revision}",
            crate::http::handlers::revisions::show,
        );
        route.get("/admin/posts", admin_posts::index);
        route.post("/admin/posts", admin::store);
        route.put("/admin/posts/{post}", admin_posts::update);
        route.delete("/admin/posts/{post}", admin_posts::destroy);
        route.post("/admin/posts/{post}/restoration", admin_posts::restore);
        route.post("/admin/posts/{post}/publication", admin_posts::publish);
        route.delete("/admin/posts/{post}/publication", admin_posts::unpublish);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
