// src/utils/response.rs

use serde::Serialize;
use utoipa::ToSchema;

use crate::models::todo::TodoResponse;
use crate::models::user::{AuthResponse, UserResponse};

// ─────────────────────────────────────────────
// Generic Runtime Response (no ToSchema)
// ─────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }
}

impl ApiResponse<()> {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(message.into()),
        }
    }

    pub fn message(message: impl Into<String>) -> Self {
        Self {
            success: true,
            data: None,
            message: Some(message.into()),
        }
    }
}

// ─────────────────────────────────────────────
// Concrete Types for OpenAPI (with ToSchema)
// ─────────────────────────────────────────────

use crate::models::todo::TodoResponse;

#[derive(Debug, Serialize, ToSchema)]
pub struct TodoResponseBody {
    pub success: bool,
    pub data: Option<TodoResponse>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TodoListResponseBody {
    pub success: bool,
    pub data: Option<Vec<TodoResponse>>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponseBody {
    pub success: bool,
    pub data: Option<()>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageResponseBody {
    pub success: bool,
    pub data: Option<()>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponseBody {
    pub success: bool,
    pub data: Option<UserResponse>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponseBody {
    pub success: bool,
    pub data: Option<AuthResponse>,
    pub message: Option<String>,
}