use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    pub fn new(user_id: ObjectId, title: String, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            user_id,
            title,
            description,
            completed: false,
            created_at: now,
            updated_at: now,
        }
    }
}

// Request DTOs
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateTodoRequest {
    #[validate(length(min = 1, max = 200, message = "Title must be 1-200 characters"))]
    #[schema(example = "Learn Rust")]
    pub title: String,

    #[validate(length(max = 1000, message = "Description too long"))]
    #[schema(example = "Build a todo backend with Axum")]
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
pub struct UpdateTodoRequest {
    #[validate(length(min = 1, max = 200))]
    #[schema(example = "Updated title")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[validate(length(max = 1000))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[schema(example = true)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed: Option<bool>,
}

// Response DTOs
#[derive(Debug, Serialize, ToSchema)]
pub struct TodoResponse {
    #[schema(example = "507f1f77bcf86cd799439011")]
    pub id: String,

    #[schema(example = "507f1f77bcf86cd799439011")]
    pub user_id: String,

    #[schema(example = "Learn Rust")]
    pub title: String,

    #[schema(example = "Build a todo backend")]
    pub description: Option<String>,

    #[schema(example = false)]
    pub completed: bool,

    #[schema(example = "2026-03-07T10:30:00Z")]
    pub created_at: String,

    #[schema(example = "2026-03-07T10:30:00Z")]
    pub updated_at: String,
}

// Conversion: Entity -> Response
impl From<Todo> for TodoResponse {
    fn from(todo: Todo) -> Self {
        Self {
            id: todo.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            user_id: todo.user_id.to_hex(),
            title: todo.title,
            description: todo.description,
            completed: todo.completed,
            created_at: todo.created_at.to_rfc3339(),
            updated_at: todo.updated_at.to_rfc3339(),
        }
    }
}
