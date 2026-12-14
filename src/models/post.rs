use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Post {
    pub id: u64,
    #[default]
    pub comments_enabled: bool,
    #[default]
    pub kind: String,
    #[default]
    pub workflow: String,
    #[default]
    pub term_ids: laravel::db::Json<Vec<u64>>,
    #[default]
    pub version: u64,
    pub deleted_at: Option<Timestamp>,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
