

mod student;
mod student_manager;

use student_manager::StudentManager;

fn main() {
    let mut manager = StudentManager::new();

    // Add students
    println!("Adding students...");

    match manager.add_student(1, String::from("Levi"), 25, 85.5) {
        Ok(()) => println!("Student added successfully!"),
        Err(error) => println!("Error: {}", error),
    }

    match manager.add_student(2, String::from("John"), 22, 90.0) {
        Ok(()) => println!("Student added successfully!"),
        Err(error) => println!("Error: {}", error),
    }

    // Display students
    println!("\n--- Student Records ---");
    manager.display_students();

    // Find a student
    println!("\n--- Finding Student ---");

    match manager.find_student(1) {
        Ok(student) => println!("Found student: {:?}", student),
        Err(error) => println!("Error: {}", error),
    }

    // Calculate average score
    println!("\n--- Average Score ---");

    match manager.calculate_average_score() {
        Ok(average) => println!("Average score: {:.2}", average),
        Err(error) => println!("Error: {}", error),
    }

    // Remove a student
    println!("\n--- Removing Student ---");

    match manager.remove_student(2) {
        Ok(student) => println!("Removed student: {:?}", student),
        Err(error) => println!("Error: {}", error),
    }

    // Display remaining students
    println!("\n--- Remaining Students ---");
    manager.display_students();
}













// Student Record Management System
// Build a simple application that manages student records while handling possible errors.
// Requirements:

// Create a Student struct with:
// id: u32
// name: String
// age: u8
// score: f64
// Implement the following functions:
// add_student()
// find_student()
// calculate_average_score()
// remove_student()
// Your application must handle the following situations:
// A student cannot be added if their name is empty.
// A student cannot be added if their age is below 5 or above 100.
// A student's score must be between 0 and 100.
// Searching for a nonexistent student should return an appropriate error.
// Removing a nonexistent student should also return an error.