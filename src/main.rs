use axum::{routing::{get, post, delete, put}, Router, response::Html};
use mongodb::{Client, options::ClientOptions, Collection};
use std::env;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

mod models;
mod endpoints;
mod utils;

use endpoints::todo::{self, AppState};
use models::todo::{CreateTodoRequest, Todo, TodoResponse, UpdateTodoRequest};
use utils::response::{ErrorResponseBody, MessageResponseBody, TodoListResponseBody, TodoResponseBody};

// OpenAPI Documentation
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Todo API",
        version = "1.0.0",
        description = "A simple Todo backend built with Rust, Axum, and MongoDB"
    ),
    paths(
        endpoints::todo::create_todo,
        endpoints::todo::get_todos,
        endpoints::todo::get_todo,
        endpoints::todo::delete_todo,
        endpoints::todo::update_todo,
    ),
    components(schemas(
        CreateTodoRequest,
        UpdateTodoRequest,
        TodoResponse,
        TodoResponseBody,
        TodoListResponseBody,
        ErrorResponseBody,
        MessageResponseBody,
    )),
    tags(
        (name = "Todos", description = "Todo management endpoints")
    )
)]
struct ApiDoc;

// MongoDB connection
async fn connect_mongodb() -> Collection<Todo> {
    let mongo_uri = env::var("MONGODB_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());

    let database_name = env::var("DATABASE_NAME")
        .unwrap_or_else(|_| "todo_app".to_string());

    let client_options = ClientOptions::parse(&mongo_uri)
        .await
        .expect("Failed to parse MongoDB URI");

    let client = Client::with_options(client_options)
        .expect("Failed to create MongoDB client");

    // Ping to test
    client
        .database("admin")
        .run_command(mongodb::bson::doc! {"ping": 1})
        .await
        .expect("Failed to connect to MongoDB");

    println!("✅ Connected to MongoDB");

    client.database(&database_name).collection::<Todo>("todos")
}

async fn openapi_json() -> axum::Json<utoipa::openapi::OpenApi> {
    axum::Json(ApiDoc::openapi())
}

async fn scalar_ui() -> Html<&'static str> {
    Html(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>Todo API - Scalar</title>
            <meta charset="utf-8" />
            <meta name="viewport" content="width=device-width, initial-scale=1" />
        </head>
        <body>
            <script id="api-reference" data-url="/openapi.json"></script>
            <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
        </body>
        </html>
        "#,
    )
}

// Routes
fn create_routes(state: AppState) -> Router {
    Router::new()
        .route("/todos", post(todo::create_todo).get(todo::get_todos))
        .route("/todos/{id}", get(todo::get_todo).delete(todo::delete_todo).put(todo::update_todo))
        .route("/openapi.json", get(openapi_json))
        .route("/docs", get(scalar_ui))
        .with_state(state)
}

// Main

#[tokio::main]
async fn main() {
    // Load .env file
    dotenvy::dotenv().ok();

    // Connect to DB
    let todos_collection = connect_mongodb().await;

    // Create shared state
    let state = AppState {
        todos: todos_collection,
    };

    // Build router
    let app = create_routes(state);

    // Get port from .env
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    println!("🚀 Server running on http://{}", addr);
    println!("📚 API docs at http://{}/docs", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}