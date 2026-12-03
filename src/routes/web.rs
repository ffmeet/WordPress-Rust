use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, admin_posts};

pub fn routes(route: &mut Router) {
    route.get("/", admin::show);
    route.get("/admin", admin::show);
    route.get("/login", admin::login_page);
    route.get("/admin/status", admin::status);
    route.post("/admin/install", admin::install);
    route.post("/admin/login", admin::login);
    route.middleware(laravel::auth::Authenticate).group(|route| {
        route.post("/admin/logout", admin::logout);
        route.get("/admin/media", crate::http::handlers::media::index);
        route.post("/admin/media", crate::http::handlers::media::store);
        route.put("/admin/media/{media}", crate::http::handlers::media::update);
        route.get("/admin/terms", crate::http::handlers::terms::index);
        route.post("/admin/terms", crate::http::handlers::terms::store);
        route.post(
            "/admin/posts/{post}/publishing",
            crate::http::handlers::publications::store,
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
