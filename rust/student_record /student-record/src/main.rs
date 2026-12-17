

struct Student {
    id: u32,
    name: String,
    age: u8,
    score: f64,
}

struct StudentRecords {
    students: Vec<Student>,
}

impl Student {
    fn new(id: u32, name: String, age: u8, score: f64) -> Self {
        Self {
            id,
            name,
            age,
            score,
        }
    }
}

impl StudentRecords {
    // Creates an empty student records vector
    fn new() -> Self {
        Self {
            students: Vec::new(),
        }
    }

    fn add_student(&mut self, new_student: Student) -> Result<u32, String> {

        if new_student.name.trim().is_empty() {
            return Err("Student name cannot be empty".to_string());
        }

        
        if new_student.age < 5 || new_student.age > 100 {
            return Err("Student age must be between 5 and 100".to_string());
        }

        if new_student.score < 0.0 || new_student.score > 100.0 {
            return Err("Student score must be between 0 and 100".to_string());
        }

        
        for existing_record in &self.students {
            if existing_record.id == new_student.id {
                return Err("Student ID already exists".to_string());
            }
        }

        let new_id = new_student.id;

     
        self.students.push(new_student);

        Ok(new_id)
    }


    fn find_student(&self, search_id: u32) -> Result<&Student, String> {

        for record in &self.students {
            if record.id == search_id {
                return Ok(record);
            }
        }

        Err("Student not found".to_string())
    }


    fn calculate_average_score(&self) -> Result<f64, String> {

        if self.students.is_empty() {
            return Err("No student records available".to_string());
        }

        let mut total_score = 0.0;

        for record in &self.students {
            total_score += record.score;
        }

        let average = total_score / self.students.len() as f64;

        Ok(average)
    }

    fn remove_student(&mut self, search_id: u32) -> Result<u32, String> {

        for index in 0..self.students.len() {
            if self.students[index].id == search_id {
                let removed_record = self.students.remove(index);

                return Ok(removed_record.id);
            }
        }

        Err("Student not found".to_string())
    }
}

fn main() {

    let mut records = StudentRecords::new();

    let student_one = Student::new(
        1,
        "John".to_string(),
        20,
        85.0,
    );

    let student_two = Student::new(
        2,
        "Mary".to_string(),
        22,
        90.0,
    );

  
    let first_student_id = match records.add_student(student_one) {
        Ok(id) => id,
        Err(error) => {
            println!("Error adding first student: {}", error);
            return;
        }
    };

   
    let second_student_id = match records.add_student(student_two) {
        Ok(id) => id,
        Err(error) => {
            println!("Error adding second student: {}", error);
            return;
        }
    };

   
    let found_record = match records.find_student(first_student_id) {
        Ok(record) => record,
        Err(error) => {
            println!("Error finding student: {}", error);
            return;
        }
    };

    println!("Student ID: {}", found_record.id);
    println!("Student Name: {}", found_record.name);
    println!("Student Age: {}", found_record.age);
    println!("Student Score: {}", found_record.score);


    let average_score = match records.calculate_average_score() {
        Ok(average) => average,
        Err(error) => {
            println!("Error calculating average: {}", error);
            return;
        }
    };

    let removed_student_id = match records.remove_student(second_student_id) {
        Ok(id) => id,
        Err(error) => {
            println!("Error removing student: {}", error);
            return;
        }
    };

   
    println!("First student added. ID: {}", first_student_id);
    println!("Second student added. ID: {}", second_student_id);
    println!("Average score: {}", average_score);
    println!("Removed student ID: {}", removed_student_id);
    println!("Students remaining: {}", records.students.len());
}




