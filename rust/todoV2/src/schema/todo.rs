use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: Uuid,
    pub description: String,
    pub completed: bool,
}
impl Todo {
    pub fn new(description: String) -> Todo {
        Todo {
            id: Uuid::new_v4(),
            description,
            completed: false,
        }
    }

    pub fn mark_completed(&mut self) {
        self.completed = true;
    }
}
