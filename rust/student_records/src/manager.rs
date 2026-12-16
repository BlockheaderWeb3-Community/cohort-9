

use crate::student::Student;


pub fn add_student(students: &mut Vec<Student>, student: Student) -> Result<(), String> {
    if student.name.trim().is_empty() {
        return Err(String::from("Student name cannot be empty."));
    }

    if student.age < 5 || student.age > 100 {
        return Err(String::from("Age must be between 5 and 100."));
    }

    if student.score < 0.0 || student.score > 100.0 {
        return Err(String::from("Score must be between 0 and 100."));
    }

    students.push(student);
    Ok(())
}


pub fn find_student(students: &Vec<Student>, id: u32) -> Result<&Student, String> {
    for student in students {
        if student.id == id {
            return Ok(student);
        }
    }

    Err(format!("Student with ID {} was not found.", id))
}


pub fn calculate_average_score(students: &Vec<Student>) -> Option<f64> {
    if students.is_empty() {
        return None;
    }

    let mut total: f64 = 0.0;
    for student in students {
        total += student.score;
    }

    let count = students.len() as f64;
    Some(total / count)
}


pub fn remove_student(students: &mut Vec<Student>, id: u32) -> Result<Student, String> {
    for i in 0..students.len() {
        if students[i].id == id {
            let removed = students.remove(i);
            return Ok(removed);
        }
    }

    Err(format!("Cannot remove: student with ID {} does not exist.", id))
}