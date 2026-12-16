// src/main.rs

mod manager;
mod student;

use manager::{add_student, calculate_average_score, find_student, remove_student};
use student::Student;

fn main() {
    let mut students: Vec<Student> = Vec::new();

    
    let s1 = Student { id: 1, name: String::from("Ada"), age: 20, score: 88.5 };
    let s2 = Student { id: 2, name: String::from("Tunde"), age: 22, score: 71.5 };
    println!("Add Ada: {:?}", add_student(&mut students, s1));
    println!("Add Tunde: {:?}", add_student(&mut students, s2));


    let bad_name = Student { id: 3, name: String::from(""), age: 19, score: 70.0 };
    let bad_age = Student { id: 4, name: String::from("Bola"), age: 4, score: 70.0 };
    let bad_score = Student { id: 5, name: String::from("Chidi"), age: 21, score: 105.0 };
    println!("Empty name: {:?}", add_student(&mut students, bad_name));
    println!("Bad age: {:?}", add_student(&mut students, bad_age));
    println!("Bad score: {:?}", add_student(&mut students, bad_score));

    
    println!("Find ID 1: {:?}", find_student(&students, 1));
    println!("Find ID 99: {:?}", find_student(&students, 99));


    println!("Average score: {:?}", calculate_average_score(&students));

    println!("Remove ID 2: {:?}", remove_student(&mut students, 2));
    println!("Remove ID 99: {:?}", remove_student(&mut students, 99));
}