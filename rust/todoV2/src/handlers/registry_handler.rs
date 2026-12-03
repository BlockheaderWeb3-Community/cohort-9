use crate::schema::todolist::{self, AddTodo, CreateNewTodoList, GetAndDeleteTodoById, CompleteTodo,  TodoList};
use crate::schema::todo::{self, Todo};
use crate::routes::AppState;

use crate::utils::util::{load_storage, save_data};

use tracing_subscriber::registry;
use uuid::Uuid;

use axum::extract::State;
use axum::{Json, http::StatusCode};
pub async fn init_todolist(
    // this argument tells axum to parse the request body
    // as JSON into a `CreateUserPayload` type
    State(state): State<AppState>
) -> Result<(StatusCode, String), String> {
    let mut storage = state.container.lock().unwrap();
    *storage = Some(TodoList::new());

    match *storage {
        Some(_) => Ok((StatusCode::CREATED, format!("==== TodoList iniialized === "))),
        None =>  Err("Failed to initialize registry".to_string())
    }   
}

// #[axum::debug_handler]
pub async fn add_todo(
    State(state): State<AppState>,
    Json(payload): Json<AddTodo>
) -> Result<(StatusCode, Json<Todo>), String> {
    let todo = {
        let mut storage = state.container.lock().unwrap();
        
        match storage.as_mut() {
            Some(todo_list) => {
                let created_todo = Todo::new(payload.description);

                match todo_list.add_todo(created_todo.clone()) {
                    Ok(()) => (),
                    Err(e) => return Err(e)
                }

                created_todo
            },
            None => return Err("Registry Not Initialized".to_string())
        }
    };
    
    Ok((StatusCode::FOUND, Json(todo)))
}


pub async fn get_todos(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<Vec<Todo>>), String> {
    let todo = {
        let storage = state.container.lock().unwrap();
        
        match storage.as_ref() {
            Some(_) => {
                let file_storage = load_storage();
                // let student_vec: Vec<&Entity> = file_storage.iter().filter(|entity| entity.role == Role::Student).collect();

                if file_storage.is_empty() {
                    return Err("Not students".to_string())
                } 
                
                // let owned_student_vec: Vec<Entity> = student_vec.into_iter().cloned().collect();

                file_storage
            },
            None => return Err("Registry Not Initialized".to_string())
        }
    };
        
    Ok((StatusCode::FOUND, Json(todo)))
}

// pub async fn get_student_by_id(    
//     State(state): State<AppState>,
//     Json(payload): Json<GetAndDeleteStudentById>
// ) -> Result<(StatusCode, Json<Entity>), String> {
    
//     let student = {
//         let store = state.container.lock().unwrap();
        
//         match store.as_ref() {
//             Some(registry) => {
//                match registry.get_student_by_id(payload.id){
//                     Some(student) => student.clone(),
//                     None => return Err("Can't find student".to_string())
//                 }
//             },
//             None => return Err("Registry not initialized".to_string())
//         }
//     };

    
//     Ok((StatusCode::FOUND, Json(student)))
// }

pub async fn complete_todo(
    State(state): State<AppState>,
    Json(payload): Json<CompleteTodo>
) -> Result<(StatusCode, Json<Todo>), String> {
    
    let todo = {
        let mut store = state.container.lock().unwrap();
        
        match store.as_mut() {
            Some(todolist) => {
                match todolist.complete(payload.id) {
                    Ok(completed_todo) => completed_todo,
                    Err(_) => return Err("Todo not found, maybe an incorrect id".to_string())
                }

            },
            None => return Err("Not initialized".to_string())

        }
    };
    
    Ok((StatusCode::FOUND, Json(todo)))

}


pub async fn remove_todo(
    State(state): State<AppState>,
    Json(payload): Json<GetAndDeleteTodoById>
) -> Result<(StatusCode, Json<Todo>), String> {

    let todo = {
        let mut store = state.container.lock().unwrap();


        match store.as_mut() {
            Some(todo) => {
                match todo.remove_todo(payload.id) {
                    Ok(removed_todo) => removed_todo,
                    Err(_) => return Err("Can't find todo to remove".to_string())
                }
            }
            None => return Err("Not initialiazed".to_string())
        }
    };

    Ok((StatusCode::FOUND, Json(todo)))
    
}