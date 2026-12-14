use crate::models::{Comment, Media, Post, Revision, Site, Term, User};
use laravel::auth::Authenticated;
use laravel::http::{Download, IntoResponse};
use laravel::prelude::*;

const MAX_ROWS: i64 = 10_000;
const MAX_TEXT_BYTES: i64 = 8 * 1024 * 1024;
const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    super::users::owner(&user).await?;
    let bytes = laravel::db::transaction(async |_| {
        let rows = laravel::db::query!("SELECT (SELECT COUNT(*) FROM posts) + (SELECT COUNT(*) FROM revisions) + (SELECT COUNT(*) FROM comments) + (SELECT COUNT(*) FROM terms) + (SELECT COUNT(*) FROM media)")
            .scalar::<i64>().await?.unwrap_or(0);
        if rows > MAX_ROWS {
            laravel::validation::invalid!(export => "内容超过当前同步导出上限（共 10000 条记录），未生成导出文件。");
        }
        let text_bytes = laravel::db::query!("SELECT COALESCE(SUM(bytes), 0) FROM (
            SELECT length(CAST(title AS BLOB)) + length(CAST(slug AS BLOB)) + length(CAST(body AS BLOB)) + length(CAST(term_ids AS BLOB)) AS bytes FROM posts
            UNION ALL SELECT length(CAST(title AS BLOB)) + length(CAST(slug AS BLOB)) + length(CAST(body AS BLOB)) + length(CAST(term_ids AS BLOB)) FROM revisions
            UNION ALL SELECT length(CAST(author AS BLOB)) + length(CAST(body AS BLOB)) FROM comments
            UNION ALL SELECT length(CAST(name AS BLOB)) + length(CAST(slug AS BLOB)) FROM terms
            UNION ALL SELECT length(CAST(name AS BLOB)) + length(CAST(path AS BLOB)) + length(CAST(alt AS BLOB)) FROM media
        )").scalar::<i64>().await?.unwrap_or(0);
        if text_bytes > MAX_TEXT_BYTES {
            laravel::validation::invalid!(export => "内容超过当前同步导出上限（共 10000 条记录、8 MiB 原始文本），未生成导出文件。");
        }
        let site = Site::find_or_fail(1).await?;
        let document = serde_json::json!({
            "format": "milu.content", "schema_version": 1,
            "milu_version": env!("CARGO_PKG_VERSION"), "exported_at": laravel::now(),
            "site": {"title":site.title,"description":site.description,"default_comments":site.default_comments},
            "posts": Post::query().order_by(Post::id).get().await?,
            "terms": Term::query().order_by(Term::id).get().await?,
            "media": Media::query().order_by(Media::id).get().await?,
            "comments": Comment::query().order_by(Comment::id).get().await?,
            "revisions": Revision::query().order_by(Revision::id).get().await?,
            "includes_media_files": false,
        });
        let bytes = serde_json::to_vec(&document)?;
        if bytes.len() > MAX_FILE_BYTES {
            laravel::validation::invalid!(export => "生成的 JSON 超过 16 MiB，未生成导出文件。");
        }
        Ok(bytes)
    }).await?;
    Ok(Download::new("milu-content-v1.json", bytes)
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff")
        .into_response())
}
