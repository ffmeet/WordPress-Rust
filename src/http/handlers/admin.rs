use crate::models::{Post, Site, User};
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::view::Html;

pub async fn show(request: Request) -> laravel::Result<Html> {
    let token = request.session()?.token();
    Ok(Html::raw(
        include_str!("../../../resources/admin.html")
            .replace("__MILU_CSS__", include_str!("../../../resources/admin/ui.css"))
            .replace("__MILU_NAV__", include_str!("../../../resources/admin/navigation.js"))
            .replace("__MILU_JS__", include_str!("../../../resources/admin/app.js"))
            .replace("__CSRF__", &token),
    ))
}

#[laravel::auth::page(login)]
pub async fn login_page(request: Request) -> laravel::Result<Html> {
    show(request).await
}

pub async fn status() -> laravel::Result<Json<serde_json::Value>> {
    let site = Site::find(1).await?;
    Ok(Json(
        serde_json::json!({"installed": site.is_some(), "site": site.map(|s| s.title)}),
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct Installation {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, min_length(12))]
    password: Password,
}

pub async fn install(Valid(input): Valid<Installation>) -> laravel::Result<Json<Site>> {
    let site = laravel::db::transaction(async |_| {
        laravel::abort_if(Site::find(1).await?.is_some(), 409)?;
        let user = create!(User {
            name: &input.name,
            email: &input.email,
            password: &input.password
        })
        .await?;
        let site = create!(Site {
            id: 1_u64,
            title: &input.title,
            admin_id: user.id
        })
        .await?;
        Ok(site)
    })
    .await?;
    Ok(Json(site))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn login(auth: Auth<User>, input: ValidRequest<Login>) -> laravel::Result<Json<serde_json::Value>> {
    let key = format!("login:{}", input.request().ip());
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;
    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        laravel::validation::invalid!(email => "邮箱或密码不正确");
    };
    laravel::abort_if(user.disabled, 403)?;
    auth.login(&user).await?;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<serde_json::Value>> {
    auth.logout().await?;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub(super) async fn authorize(user: &User) -> laravel::Result<()> {
    let site = Site::find_or_fail(1).await?;
    let user = User::find_or_fail(user.id).await?;
    laravel::abort_if(
        user.disabled || (site.admin_id != user.id && user.role != "editor"),
        403,
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct PostInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(200), regex(r"^[a-z0-9]+(?:-[a-z0-9]+)*$"), unique(Post::slug))]
    slug: String,
    #[validate(required, max_length(1000000))]
    body: String,
    #[serde(default = "default_kind")]
    kind: String,
    #[serde(default)]
    term_ids: Vec<u64>,
}

fn default_kind() -> String {
    "post".into()
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PostInput>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let post = laravel::db::transaction(async |_| {
        super::terms::validate_content(&input.kind, &input.term_ids).await?;
        let default_comments = Site::find_or_fail(1).await?.default_comments;
        let post = create!(Post {
            comments_enabled: input.kind == "post" && default_comments,
            title: input.title,
            slug: input.slug,
            body: input.body,
            kind: input.kind,
            term_ids: laravel::db::Json(input.term_ids)
        })
        .await?;
        Ok(post)
    })
    .await?;
    Ok(Json(post))
}

pub async fn editor_asset() -> laravel::http::Response {
    include_str!("../../../resources/admin/tiptap.bundle.js")
        .with_header("content-type", "text/javascript; charset=utf-8")
        .with_header("cache-control", "no-cache")
        .with_header("x-content-type-options", "nosniff")
        .into_response()
}
