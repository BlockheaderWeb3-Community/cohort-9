
mod data_structure;
mod main_flow;
use data_structure::{todo_struct::Todo, todolist_struct::TodoList};
use main_flow::flow::activity;
use std::io::{self, Write};

fn main() {
    activity();
}


