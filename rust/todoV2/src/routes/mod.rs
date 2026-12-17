use crate::handlers::{root::root, registry_handler::{init_todolist, add_todo, get_todos, complete_todo, remove_todo}};
use crate::schema::{todolist::TodoList, todo::Todo};

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub container: Arc<Mutex<Option<TodoList>>>
}

impl AppState {
    pub fn new() -> Self{
        Self { container: Arc::new(Mutex::new(None)) }
    }
}

pub async fn axum_router() -> Router {
    let state = AppState::new();

    let app = Router::new()
        // `GET /` goes to `root`
        .route("/", get(root))
        .route("/intialize", post(init_todolist))
        .route("/add-todo", post(add_todo))
        .route("/all-todos", get(get_todos))
        .route("/complete_grade", put(complete_todo))
        .route("/remove-grade", delete(remove_todo))
        .with_state(state);
        // `POST /users` goes to `create_user`
        // .route("/users", post(create_user));
    app
}