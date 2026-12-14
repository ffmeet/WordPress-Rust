use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Revision {
    pub id: u64,
    pub post_id: u64,
    pub version: u64,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub term_ids: laravel::db::Json<Vec<u64>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
