//use rust_todo::todo_struct::Todo;
//use rust_todo::todolist_struct::TodoList;
// this should be methods that should be called on the Todo struct

//mod lib;
// use rust_todo::data_structure::todolist_struct::TodoList;
mod data_structure;
mod main_flow;
use data_structure::{todo_struct::Todo, todolist_struct::TodoList};
use main_flow::flow::activity;
use std::io::{self, Write};

fn main() {
    activity();
}
