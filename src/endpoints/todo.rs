use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use mongodb::{bson::doc, bson::oid::ObjectId, bson::to_document, Collection, options::{FindOneAndUpdateOptions, ReturnDocument}};
use validator::Validate;

use crate::models::todo::{CreateTodoRequest, Todo, TodoResponse, UpdateTodoRequest};
use crate::utils::response::{
    ApiResponse, ErrorResponseBody, MessageResponseBody, 
    TodoListResponseBody, TodoResponseBody,
};

// App State
// #[derive(Clone)]
// pub struct AppState {
//     pub todos: Collection<Todo>,
// }

use crate::endpoints::auth::AppState;

// Resposne wrapper
// #[derive(serde::Serialize)]
// pub struct ApiResponse<T: serde::Serialize> {
//     pub success: bool,
//     pub data: Option<T>,
//     pub message: Option<String>,
// }

// impl<T: serde::Serialize> ApiResponse<T> {
//     pub fn success(data: T) -> Self {
//         Self {
//             success: true,
//             data: Some(data),
//             message: None,
//         }
//     }
// }

// impl ApiResponse<()> {
//     pub fn error(message: impl Into<String>) -> Self {
//         Self {
//             success: false,
//             data: None,
//             message: Some(message.into()),
//         }
//     }
// }

// Handlers

// Post /todos
#[utoipa::path(
    post,
    path = "/todos",
    tag = "Todos",
    request_body = CreateTodoRequest,
    responses(
        (status = 201, description = "Todo created", body = TodoResponseBody),
        (status = 400, description = "Validation error", body = ErrorResponseBody),
        (status = 500, description = "Server error", body = ErrorResponseBody)
    )
)]
pub async fn create_todo(
    State(state): State<AppState>,
    Json(body): Json<CreateTodoRequest>,
) -> Result<(StatusCode, Json<ApiResponse<TodoResponse>>), (StatusCode, Json<ApiResponse<()>>) > {
    // Validate
    if let Err(errors) = body.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error(format!("{}", errors))),
        ));
    }

    let user_id = ObjectId::new();

    let todo = Todo::new(user_id, body.title, body.description);

    let result = state.todos.insert_one(&todo).await;

    match result {
        Ok(insert_result) => {
            let mut saved_todo = todo;
            saved_todo.id = insert_result.inserted_id.as_object_id();

            Ok((
                StatusCode::CREATED,
                Json(ApiResponse::success(TodoResponse::from(saved_todo))),
            ))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        ))
    }
}

// Get /todos
#[utoipa::path(
    get,
    path = "/todos",
    tag = "Todos",
    responses(
        (status = 200, description = "List of todos", body = TodoListResponseBody),
        (status = 500, description = "Server error", body = ErrorResponseBody)
    )
)]
pub async fn get_todos(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<TodoResponse>>>, (StatusCode, Json<ApiResponse<()>>)> {

    let cursor = state.todos.find(doc! {}).await;

    match cursor {
        Ok(mut cursor) => {
            let mut todos = Vec::new();
            while cursor.advance().await.unwrap_or(false) {
                if let Ok(todo) = cursor.deserialize_current() {
                    todos.push(TodoResponse::from(todo));
                }
            }
            Ok(Json(ApiResponse::success(todos)))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )),
    }
}

// Get /todos/:id
#[utoipa::path(
    get,
    path = "/todos/{id}",
    tag = "Todos",
    params(
        ("id" = String, Path, description = "Todo ID")
    ),
    responses(
        (status = 200, description = "Todo found", body = TodoResponseBody),
        (status = 400, description = "Invalid ID", body = TodoResponseBody),
        (status = 404, description = "Not found", body = ErrorResponseBody)
    )
)]
pub async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<TodoResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let object_id = ObjectId::parse_str(&id).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error("Invalid ID format")),
        )
    })?;

    let result = state.todos.find_one(doc! { "_id": object_id }).await;

    match result {
        Ok(Some(todo)) => Ok(Json(ApiResponse::success(TodoResponse::from(todo)))),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Todo not found")),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )),
    }
}

// Update /todos/:id
#[utoipa::path(
    put,
    path = "/todos/{id}",
    tag = "Todos",
    params(
        ("id" = String, Path, description = "Todo ID")
    ),
    request_body = UpdateTodoRequest,
    responses (
        (status = 200, description = "Updated todo", body = MessageResponseBody),
        (status = 400, description = "Invalid ID", body = ErrorResponseBody),
        (status = 404, description = "Todo not found", body = ErrorResponseBody),
        (status = 500, description = "Server Error", body = ErrorResponseBody)
    )
)]
pub async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateTodoRequest>,
) -> Result<Json<ApiResponse<TodoResponse>>, (StatusCode, Json<ApiResponse<()>>)> {
    let object_id = ObjectId::parse_str(&id).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error("Invalid format ID"))
        )
    })?;

    let body_doc = to_document(&body).unwrap();

    let options = FindOneAndUpdateOptions::builder()
        .return_document(ReturnDocument::After)
        .build();

    let result = state.todos
        .find_one_and_update(doc! {"_id": object_id}, doc! {"$set": body_doc})
        .with_options(options)
        .await;

    match result {
        Ok(Some(todo)) => Ok(Json(ApiResponse {
            success: true,
            data: Some(TodoResponse::from(todo)),
            message: Some("Update successfully!.".into()),
        })),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Todo not found")),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )),
    }
}

// Delete /todos/:id
#[utoipa::path(
    delete,
    path = "/todos/{id}",
    tag = "Todos",
    params(
        ("id" = String, Path, description = "Todo ID")
    ),
    responses(
        (status = 200, description = "Todo deleted", body = MessageResponseBody),
        (status = 404, description = "Not found", body = ErrorResponseBody)
    )
)]
pub async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<ApiResponse<()>>)> {
    let object_id = ObjectId::parse_str(&id).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::error("Invalid ID format")),
        )
    })?;

    let result = state.todos.delete_one(doc! { "_id": object_id}).await;

    match result {
        Ok(delete_result) => {
            if delete_result.deleted_count == 0 {
                Err((
                    StatusCode::NOT_FOUND,
                    Json(ApiResponse::error("Todo not found")),
                ))
            } else {
                Ok(Json(ApiResponse{
                    success: true,
                    data: None,
                    message: Some("Deleted successfully".into()),
                }))
            }
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )),
    }
}