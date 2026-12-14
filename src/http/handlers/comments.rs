use super::admin::authorize;
use crate::models::{Comment, Post, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

fn visible(post: &Post) -> bool {
    post.kind == "post"
        && post.workflow == "published"
        && post.deleted_at.is_none()
        && post.published_at.is_some_and(|time| time <= laravel::now().into())
}

#[laravel::input]
#[validate(anyone)]
pub struct Submission {
    #[validate(required, max_length(100))]
    author: String,
    #[validate(required, max_length(5000))]
    body: String,
    #[validate(max_length(200))]
    website: Option<String>,
}

pub async fn store(post: Post, input: ValidRequest<Submission>) -> laravel::Result<Json<serde_json::Value>> {
    laravel::abort_if(!visible(&post), 404)?;
    laravel::abort_if(!post.comments_enabled, 403)?;
    laravel::abort_if(input.website.is_some(), 422)?;
    let key = format!("comments:{}", input.request().ip());
    let limit = Limit::per_minute(3);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;
    create!(Comment {
        post_id: post.id,
        author: &input.author,
        body: &input.body
    })
    .await?;
    Ok(Json(serde_json::json!({"message":"评论已提交，等待审核。"})))
}

#[laravel::query]
pub struct Filters {
    #[default = 1]
    #[validate(min_value(1), max_value(1000000))]
    page: u32,
    status: Option<String>,
    #[validate(max_length(200))]
    search: Option<String>,
}

pub async fn index(post: Post, Query(filters): Query<Filters>) -> laravel::Result<Json<serde_json::Value>> {
    laravel::abort_if(!visible(&post), 404)?;
    let query = Comment::query().filter(Comment::post_id.eq(post.id) & Comment::status.eq("approved"));
    let total = query.clone().count().await?;
    let data = query
        .order_by(Comment::id.desc())
        .offset(u64::from(filters.page - 1) * 20)
        .limit(20)
        .get()
        .await?;
    Ok(Json(serde_json::json!({"data":data,"total":total,"page":filters.page})))
}

pub async fn admin_index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<serde_json::Value>> {
    authorize(&user).await?;
    let status = filters.status.as_deref().unwrap_or("pending");
    laravel::abort_if(!["all", "pending", "approved", "spam", "trash"].contains(&status), 400)?;
    let mut query = Comment::query();
    if status != "all" {
        query = query.filter(Comment::status.eq(status));
    }
    if let Some(search) = filters.search.filter(|s| !s.is_empty()) {
        let pattern = format!("%{search}%");
        query = query.filter(Comment::author.like(&pattern) | Comment::body.like(&pattern));
    }
    let total = query.clone().count().await?;
    let pending = Comment::query().filter(Comment::status.eq("pending")).count().await?;
    let data = query
        .order_by(Comment::id.desc())
        .offset(u64::from(filters.page - 1) * 20)
        .limit(20)
        .get()
        .await?;
    Ok(Json(
        serde_json::json!({"data":data,"total":total,"page":filters.page,"pending":pending}),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Moderation {
    status: String,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    comment: Comment,
    Valid(input): Valid<Moderation>,
) -> laravel::Result<Json<Comment>> {
    authorize(&user).await?;
    laravel::abort_if(
        !["pending", "approved", "spam", "trash"].contains(&input.status.as_str()),
        422,
    )?;
    // Restore removed comments to the review queue before allowing publication.
    laravel::abort_if(
        ["spam", "trash"].contains(&comment.status.as_str()) && input.status == "approved",
        409,
    )?;
    let affected=update!(Comment::query().filter(Comment::id.eq(comment.id)&Comment::version.eq(input.version)) {status:input.status,version+=1}).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Comment::find_or_fail(comment.id).await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Settings {
    enabled: bool,
    version: u64,
}

pub async fn settings(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Settings>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    let affected=update!(Post::query().filter(Post::id.eq(post.id)&Post::version.eq(input.version)&Post::deleted_at.is_null()) {comments_enabled:input.enabled,version+=1}).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}
