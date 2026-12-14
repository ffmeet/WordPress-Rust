use super::admin::authorize;
use crate::models::{Post, User};
use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

#[laravel::query]
pub struct Filters {
    #[default = 1]
    #[validate(min_value(1), max_value(1000000))]
    page: u32,
    #[default = 20]
    #[validate(min_value(1), max_value(100))]
    per_page: u32,
    #[validate(max_length(200))]
    search: Option<String>,
    status: Option<String>,
    kind: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<serde_json::Value>> {
    authorize(&user).await?;
    let status = filters.status.as_deref().unwrap_or("all");
    laravel::abort_if(
        !["all", "published", "draft", "scheduled", "pending", "private", "trash"].contains(&status),
        400,
    )?;
    let kind = filters.kind.as_deref().unwrap_or("post");
    laravel::abort_if(!["post", "page"].contains(&kind), 400)?;
    let active = Post::query().filter(Post::deleted_at.is_null() & Post::kind.eq(kind));
    let all = active.clone().count().await?;
    let published = active
        .clone()
        .filter(Post::published_at.le(laravel::now()) & Post::workflow.eq("published"))
        .count()
        .await?;
    let draft = active.clone().filter(Post::workflow.eq("draft")).count().await?;
    let scheduled = active
        .filter(Post::published_at.gt(laravel::now()) & Post::workflow.eq("published"))
        .count()
        .await?;
    let trash = Post::query()
        .filter(Post::deleted_at.is_not_null() & Post::kind.eq(kind))
        .count()
        .await?;
    let mut query = Post::query().filter(Post::kind.eq(kind));
    query = if status == "trash" {
        query.filter(Post::deleted_at.is_not_null())
    } else {
        query.filter(Post::deleted_at.is_null())
    };
    query = match status {
        "published" => query.filter(Post::published_at.le(laravel::now()) & Post::workflow.eq("published")),
        "draft" => query.filter(Post::workflow.eq("draft")),
        "pending" => query.filter(Post::workflow.eq("pending")),
        "private" => query.filter(Post::workflow.eq("private")),
        "scheduled" => query.filter(Post::published_at.gt(laravel::now()) & Post::workflow.eq("published")),
        _ => query,
    };
    if let Some(search) = filters.search.filter(|s| !s.is_empty()) {
        let pattern = format!("%{search}%");
        query = query.filter(Post::title.like(&pattern) | Post::slug.like(&pattern));
    }
    let total = query.clone().count().await?;
    let data = query
        .order_by(Post::id.desc())
        .offset(u64::from(filters.page - 1) * u64::from(filters.per_page))
        .limit(u64::from(filters.per_page))
        .get()
        .await?;
    Ok(Json(
        serde_json::json!({"data": data, "meta": {"page": filters.page, "per_page": filters.per_page, "total": total}, "counts": {"all": all, "published": published, "draft": draft, "scheduled": scheduled, "trash": trash}}),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(200), regex(r"^[a-z0-9]+(?:-[a-z0-9]+)*$"))]
    slug: String,
    #[validate(required, max_length(1000000))]
    body: String,
    #[validate(min_value(1))]
    version: u64,
    #[serde(default)]
    term_ids: Vec<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Version {
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<UpdatePost>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    laravel::abort_if(post.deleted_at.is_some(), 409)?;
    laravel::abort_if(
        Post::query()
            .filter(Post::slug.eq(&input.slug) & Post::id.ne(post.id))
            .exists()
            .await?,
        409,
    )?;
    laravel::db::transaction(async |_| {
    super::terms::validate_content(&post.kind, &input.term_ids).await?;
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_null()) {
        title: input.title, slug: input.slug, body: input.body, term_ids: laravel::db::Json(input.term_ids), version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    laravel::model::create!(crate::models::Revision {
        post_id: post.id, version: post.version, title: &post.title, slug: &post.slug, body: &post.body, term_ids: post.term_ids.clone()
    }).await?;
    Ok(())
    }).await?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}

pub async fn publish(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_null()) {
        published_at: laravel::now(), workflow: "published", version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}

pub async fn unpublish(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_null()) {
        published_at: None::<laravel::time::Timestamp>, workflow: "draft", version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_null()) {
        deleted_at: laravel::now(), version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}

pub async fn restore(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_not_null()) {
        deleted_at: None::<laravel::time::Timestamp>, published_at: None::<laravel::time::Timestamp>, workflow: "draft", version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}
