use axum::{
    extract::State,
    http::StatusCode,
    Json
};
use mongodb::bson::doc;
use validator::Validate;

use crate::core::{create_token, hash_password, verify_password, Config};
use crate::models::user::{AuthResponse, LoginRequest, RegisterRequest, User, UserResponse};
use crate::utils::response::{ApiResponse, AuthResponseBody, ErrorResponseBody, UserResponseBody};

// ============================
// App State
// ============================
use mongodb::Collection;
use crate::models::todo::Todo;

#[derive(Clone)]
pub struct AppState {
    pub todos: Collection<Todo>,
    pub users: Collection<User>,
    pub config: Config,
}

// ============================
// Register
// ============================
#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = UserResponseBody),
        (status = 400, description = "Validation error", body = ErrorResponseBody),
        (status = 409, description = "Email already exists", body = ErrorResponseBody),
        (status = 500, description = "Server error", body = ErrorResponseBody)
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<ApiResponse<UserResponse>>), (StatusCode, Json<ApiResponse<()>>)> {
    // validat input
    if let Err(errors) = body.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error(format!("{}", errors))),
        ));
    }

    // Check if email already exists
    let existing = state
        .users
        .find_one(doc! { "email": &body.email})
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Database error: {}", e))),
            )
        })?;

    if existing.is_some() {
        return Err((
            StatusCode::CONFLICT,
            Json(ApiResponse::error("Email alreadt registered")),
        ))
    }

    // Hash password
    let password_hash = hash_password(&body.password).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Failed to hash password: {}", e)))
        )
    })?;

    // Create user
    let user = user::new(body.email, password_hash);

    // Save to database
    let result = state.users.insert_one(&user).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )
 
    })?;

    // Return response
    let mut saved_user = user;
    saved_user.id = result.inserted_id.as_object_id();

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(UserResponse::from(saved_user))),
    ))
}
// ==============================
// Login
// ==============================

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login sucessful", body = AuthResponseBody),
        (status = 400, description = "Validation error", body = ErrorResponseBody),
        (status = 401, description = "Invalid credentials", body = ErrorResponseBody),
        (status = 500, description = "Server error", body = ErrorResponseBody),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    // Validate input
    if let Err(errors) = body.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error(format!("{}", errors))),
        ));
    }

    // Find user by email
    let user = state
        .users
        .find_one(doc! { "email": &body.email})
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Database error: {}", e))),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::error("Invalid email or password")),
            )
        })?;

        // Verify password
        if !verify_password(&body.password, &user.password_hash) {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(ApiResponse::error("Invalid email or password"))
            ));
        }

        // Generate JWT token
        let user_id = user.id.map(|oid| oid.to_hex()).unwrap_or_default();

        let token = create_token(
            &user_id,
            &state.config.jwt_secret,
            state.config.jwt_expiry_hours,
        )
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Failed to create token: {}", e))),
            )
        })?;

        Ok(Json(ApiResponse::success(AuthResponse {
            user: UserResponse::from(user),
            token,
        })))
}