use crate::models::{Post, Revision, User};
use laravel::auth::Authenticated;
use laravel::prelude::*;

pub async fn index(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Json<serde_json::Value>> {
    super::admin::authorize(&user).await?;
    let revisions = Revision::query()
        .filter(Revision::post_id.eq(post.id))
        .order_by(Revision::version.desc())
        .limit(50)
        .get()
        .await?;
    Ok(Json(
        serde_json::json!({"data": revisions.into_iter().map(|r| serde_json::json!({"id":r.id,"version":r.version,"title":r.title,"created_at":r.created_at})).collect::<Vec<_>>()}),
    ))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    post: Post,
    revision: Revision,
) -> laravel::Result<Json<Revision>> {
    super::admin::authorize(&user).await?;
    laravel::abort_if(revision.post_id != post.id, 404)?;
    Ok(Json(revision))
}
