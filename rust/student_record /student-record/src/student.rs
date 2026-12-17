
// #[derive(Debug)]
// struct Student {
//     id: u32,
//     name: String,
//     age: u8,
//     score: f64,
// }

// impl Student {
//     // Creates a new student
//     fn new(id: u32, name: String, age: u8, score: f64) -> Self {
//         Self {
//             id,
//             name,
//             age,
//             score,
//         }
//     }

//     // Adds a student to the records
//     fn add_student(
//         student_records: &mut Vec<Student>,
//         new_student: Self,
//     ) -> Result<u32, String> {

//         // Check if the name is empty
//         if new_student.name.trim().is_empty() {
//             return Err("Student name cannot be empty".to_string());
//         }

//         // Check if the age is valid
//         if new_student.age < 5 || new_student.age > 100 {
//             return Err("Student age must be between 5 and 100".to_string());
//         }

//         // Check if the score is valid
//         if new_student.score < 0.0 || new_student.score > 100.0 {
//             return Err("Student score must be between 0 and 100".to_string());
//         }

//         // Check if the ID already exists
//         for existing_record in student_records.iter() {
//             if existing_record.id == new_student.id {
//                 return Err("Student ID already exists".to_string());
//             }
//         }

//         // Save the ID before moving the student
//         let new_id = new_student.id;

//         // Add the student to the vector
//         student_records.push(new_student);

//         Ok(new_id)
//     }

//     // Finds a student using their ID
//     fn find_student(
//         student_records: &[Student],
//         search_id: u32,
//     ) -> Result<&Student, String> {

//         for record in student_records {
//             if record.id == search_id {
//                 return Ok(record);
//             }
//         }

//         Err("Student not found".to_string())
//     }

//     // Calculates the average score
//     fn calculate_average_score(
//         student_records: &[Student],
//     ) -> Result<f64, String> {

//         if student_records.is_empty() {
//             return Err("No student records available".to_string());
//         }

//         let mut total_score = 0.0;

//         for record in student_records {
//             total_score += record.score;
//         }

//         let average = total_score / student_records.len() as f64;

//         Ok(average)
//     }

//     // Removes a student using their ID
//     fn remove_student(
//         student_records: &mut Vec<Student>,
//         search_id: u32,
//     ) -> Result<u32, String> {

//         for index in 0..student_records.len() {
//             if student_records[index].id == search_id {
//                 let removed_record = student_records.remove(index);

//                 return Ok(removed_record.id);
//             }
//         }

//         Err("Student not found".to_string())
//     }
// }

// fn main() {
//     // Create an empty list to store student records
//     let mut student_records: Vec<Student> = Vec::new();

//     // Create student instances
//     let student_one = Student::new(
//         1,
//         "John".to_string(),
//         20,
//         85.0,
//     );

//     let student_two = Student::new(
//         2,
//         "Mary".to_string(),
//         22,
//         90.0,
//     );

//     // Add the first student
//     let first_student_id = match Student::add_student(
//         &mut student_records,
//         student_one,
//     ) {
//         Ok(id) => id,
//         Err(error) => {
//             println!("Error adding first student: {}", error);
//             return;
//         }
//     };

//     // Add the second student
//     let second_student_id = match Student::add_student(
//         &mut student_records,
//         student_two,
//     ) {
//         Ok(id) => id,
//         Err(error) => {
//             println!("Error adding second student: {}", error);
//             return;
//         }
//     };

//     // Find the first student
//     let found_record = match Student::find_student(
//         &student_records,
//         first_student_id,
//     ) {
//         Ok(record) => record,
//         Err(error) => {
//             println!("Error finding student: {}", error);
//             return;
//         }
//     };

//     // Display the found student's details
//     println!("Found student: {:?}", found_record);

//     // Calculate the average score
//     let average_score = match Student::calculate_average_score(
//         &student_records,
//     ) {
//         Ok(average) => average,
//         Err(error) => {
//             println!("Error calculating average: {}", error);
//             return;
//         }
//     };

//     // Remove the second student
//     let removed_student_id = match Student::remove_student(
//         &mut student_records,
//         second_student_id,
//     ) {
//         Ok(id) => id,
//         Err(error) => {
//             println!("Error removing student: {}", error);
//             return;
//         }
//     };

//     // Display the results
//     println!("First student added. ID: {}", first_student_id);
//     println!("Second student added. ID: {}", second_student_id);
//     println!("Average score: {}", average_score);
//     println!("Removed student ID: {}", removed_student_id);
//     println!("Students remaining: {}", student_records.len());
// }
