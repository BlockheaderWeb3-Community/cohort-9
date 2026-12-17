



use crate::utils::util::{load_storage, save_data};
use serde::{Deserialize, Serialize};
use uuid::Uuid;


#[derive(Deserialize)]
pub struct CreateNewTodoList {
    pub name: String,
    pub age: u8,
    pub sex: u8
}

#[derive(Deserialize)]
pub struct AddTodo {
    pub description: String,
}

#[derive(Deserialize)]
pub struct GetAndDeleteTodoById {
    pub id: Uuid
}

#[derive(Deserialize)]
pub struct CompleteTodo {
    pub id: Uuid
}

// #[derive(Deserialize)]
// pub struct ChangeStudentGrade {
//     pub id: Uuid,
//     pub grade: u8
// }














use crate::schema::todo::Todo;
pub struct TodoList{
    pub todos:Vec<Todo>
}


impl TodoList{

    pub fn new() -> TodoList{
        TodoList { todos: Vec::new() }
    }

//    pub fn add(&mut self, description: String) {
//         let todo = Todo::new(description);
//         self.todos.push(todo);
//     }

        pub fn add_todo(&mut self, todo: Todo) -> Result<(), String> {
            self.todos.push(todo);
            match save_data(&self.todos) {
                Ok(()) => Ok(()),
                Err(e) => Err(format!("{}", e))
            }
        }

//     pub fn remove(&mut self, index: usize) {
//         if index < self.todos.len() {
//             self.todos.remove(index);
//         }
//     }

        pub fn remove_todo(&mut self, id: Uuid) -> std::io::Result<Todo>{
            let mut file_storage = load_storage();

            let index = match file_storage.iter().position(|todo| todo.id == id) {
                Some(index) => index,
                None => return Err(std::io::Error::other("Couldn't find todo index"))
            };

            let removed_element = file_storage.remove(index);

            save_data(&file_storage)?;

            Ok(removed_element)
        }

//     pub fn complete(&mut self, index: usize) {
//         if index < self.todos.len() {
//             self.todos[index].mark_completed();
//         }
//     }

        pub fn complete(&mut self, id: Uuid) -> std::io::Result<Todo>{
            let mut file_storage = load_storage();

            let index = match file_storage.iter().position(|todo| todo.id == id) {
                Some(index) => index,
                None => return Err(std::io::Error::other("Couldn't find todo index"))
            };

            file_storage[index].mark_completed();

            let updated_todo = file_storage[index].clone();

            save_data(&file_storage)?;
            Ok(updated_todo)
        }

//    pub  fn list(&self) {
//         for i in 0..self.todos.len() {
//             let todo = &self.todos[i];
            
//             let status;
//             if todo.completed {
//                 status = "✔️";
//             } else {
//                 status = "❌";
//             }

//             println!("{}: {} [{}]", i + 1, todo.description, status);
//         }
//     }

        pub fn list_all_students(&self) -> Result<Vec<Todo>, String> {
            let file_storage = load_storage();
            
            // let y = checkout.collect();
            if file_storage.is_empty() {
                return Err("No todo created".to_string());
            }
            
            Ok(file_storage)
            
        }


}

