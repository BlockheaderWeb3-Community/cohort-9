use crate::student::Student;

pub struct StudentManager {
    students: Vec<Student>,
}

impl StudentManager {
    // Create a new StudentManager
    pub fn new() -> Self {
        Self {
            students: Vec::new(),
        }
    }

    // Add a student
    pub fn add_student(
        &mut self,
        id: u32,
        name: String,
        age: u8,
        score: f64,
    ) -> Result<(), String> {

        if name.trim().is_empty() {
            return Err(String::from("Student name cannot be empty"));
        }

        if age < 5 || age > 100 {
            return Err(String::from("Student age must be between 5 and 100"));
        }

        if !score.is_finite() || score < 0.0 || score > 100.0 {
            return Err(String::from("Student score must be between 0 and 100"));
        }

        let student = Student {
            id,
            name,
            age,
            score,
        };

        self.students.push(student);

        Ok(())
    }

    // Find a student
    pub fn find_student(&self, id: u32) -> Result<&Student, String> {
        self.students
            .iter()
            .find(|student| student.id == id)
            .ok_or(String::from("Student not found"))
    }

    // Calculate average score
    pub fn calculate_average_score(&self) -> Result<f64, String> {
        if self.students.is_empty() {
            return Err(String::from("No students available"));
        }

        let total: f64 = self.students
            .iter()
            .map(|student| student.score)
            .sum();

        let count = self.students.len();

        let average = total / count as f64;

        Ok(average)
    }

    // Remove a student
    pub fn remove_student(&mut self, id: u32) -> Result<Student, String> {
        let index = self.students
            .iter()
            .position(|student| student.id == id)
            .ok_or(String::from("Student not found"))?;

        let removed_student = self.students.remove(index);

        Ok(removed_student)
    }

    // Display all students
    pub fn display_students(&self) {
        if self.students.is_empty() {
            println!("No student records available.");
            return;
        }

        for student in &self.students {
            println!(
                "ID: {}, Name: {}, Age: {}, Score: {}",
                student.id,
                student.name,
                student.age,
                student.score
            );
        }
    }
}