use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Term {
    pub id: u64,
    pub deleted_at: Option<Timestamp>,
    #[default]
    pub version: u64,
    pub name: String,
    pub slug: String,
    pub kind: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
