use crate::models::Post;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .filter(
            Post::published_at.le(laravel::now())
                & Post::deleted_at.is_null()
                & Post::workflow.eq("published")
                & Post::kind.eq("post"),
        )
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(20)
        .get()
        .await?;
    Ok(Json(posts))
}

pub async fn pages() -> laravel::Result<Json<Vec<Post>>> {
    Ok(Json(
        Post::query()
            .filter(
                Post::published_at.le(laravel::now())
                    & Post::deleted_at.is_null()
                    & Post::workflow.eq("published")
                    & Post::kind.eq("page"),
            )
            .order_by(Post::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}
