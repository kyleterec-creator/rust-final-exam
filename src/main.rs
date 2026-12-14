// Student Information Management System
use std::io::{self, Write};

// Data for one student
struct Student {
    name: String,
    id: String,
    course: String,
}

// Shows a message and reads one line from the user.
// Exits cleanly if the input stream is closed (Ctrl+D / Ctrl+Z).
fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    if bytes == 0 {
        println!("\nInput closed. Goodbye!");
        std::process::exit(0);
    }

    input.trim().to_string()
}

// Keeps asking until the user types something
fn read_required(prompt: &str) -> String {
    loop {
        let value = read_input(prompt);
        if value.is_empty() {
            println!("This field cannot be empty. Please try again.");
        } else {
            return value;
        }
    }
}

// Returns the student with the given ID, if there is one (ignores letter case)
fn find_student<'a>(students: &'a [Student], id: &str) -> Option<&'a Student> {
    for student in students {
        if student.id.eq_ignore_ascii_case(id) {
            return Some(student);
        }
    }
    None
}

fn print_student(student: &Student) {
    println!("Name      : {}", student.name);
    println!("Student ID: {}", student.id);
    println!("Course    : {}", student.course);
}

fn add_student(students: &mut Vec<Student>) {
    println!("\n--- Add Student ---");
    let name = read_required("Enter name: ");
    let id = read_required("Enter student ID: ");

    // Student IDs must be unique
    if find_student(students, &id).is_some() {
        println!("A student with ID '{}' already exists. Nothing was added.", id);
        return;
    }

    let course = read_required("Enter course: ");
    students.push(Student { name, id, course });
    println!("Student added successfully!");
}

fn display_students(students: &[Student]) {
    println!("\n--- All Student Records ---");
    if students.is_empty() {
        println!("No student records yet.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nRecord #{}", index + 1);
        print_student(student);
    }
    println!("\nTotal students: {}", students.len());
}

fn search_student(students: &[Student]) {
    println!("\n--- Search Student ---");
    let id = read_required("Enter student ID: ");

    match find_student(students, &id) {
        Some(student) => {
            println!("\nStudent found:");
            print_student(student);
        }
        None => println!("No student found with ID '{}'.", id),
    }
}

fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n===== Student Information Management System =====");
        println!("1. Add student");
        println!("2. Display all students");
        println!("3. Search student by ID");
        println!("4. Exit");

        let choice = read_input("Choose an option (1-4): ");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 4."),
        } 
        
        read_input("\nPress Enter to continue...");
    }
}
