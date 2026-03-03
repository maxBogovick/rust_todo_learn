use crate::model::{CreateTodoRequest, Todo, TodoResponse, TodosResponse};
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router, routing::get};
use std::collections::HashMap;
use std::os::macos::raw::stat;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use tokio::sync::Mutex;

mod model;

#[derive(Clone)]
struct AppState {
    todos: Arc<Mutex<HashMap<u32, Todo>>>,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        todos: Arc::new(Mutex::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/start", get(start_app))
        .route("/todo", post(create_todo))
        .route("/todos", get(get_all_todos))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind TCP listener");

    println!("Server is running on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("failed to start axum server");
}

async fn start_app() -> &'static str {
    "Axum is connected"
}

async fn get_all_todos(State(state): State<AppState>) -> Json<TodosResponse> {
    let todos = state.todos.lock().await;
    // HashMap -> 1, Todo
    // HashMap.iter -> vec((k,v)) -> v -> TodoResponse -> collect -> vec<TodoResponse>
    let result = todos
        .iter()
        .map(|(_, value)| TodoResponse::new(value.clone()))
        .collect();
    //vec<TodoResponse> -> TodosResponse -> Json
    Json(TodosResponse { todos: result })
}

/// {name, description}
async fn create_todo(State(state): State<AppState>, Json(request): Json<CreateTodoRequest>) {
    let todo = Todo::new(
        COUNTER.fetch_add(1, SeqCst) as u32,
        request.name,
        request.description,
    );
    let id = todo.get_id();
    let mut todos = state.todos.lock().await;
    todos.insert(id, todo);
    println!("success created new todo with {:?}", id);
}
static COUNTER: AtomicUsize = AtomicUsize::new(0);
