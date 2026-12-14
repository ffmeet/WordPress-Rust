use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Comment {
    pub id: u64,
    pub post_id: u64,
    pub author: String,
    pub body: String,
    #[default]
    pub status: String,
    #[default]
    pub version: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
