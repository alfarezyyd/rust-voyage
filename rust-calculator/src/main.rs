use std::io::{self, Write};
fn main() {
    let mut first_number = String::new();
    let mut second_number = String::new();
    let mut operation = String::new();
    println!("Calculator Program");
    print!("Enter the first number: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut first_number)
        .expect("Failed to read input");
    print!("Enter the second number: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut second_number)
        .expect("Failed to read input");

    let first_number: f64 = first_number
        .trim()
        .parse()
        .expect("Please enter a valid number");
    let second_number: f64 = second_number
        .trim()
        .parse()
        .expect("Please enter a valid number");

    println!("first number: {}", first_number);
    println!("second number: {}", second_number);
    println!("Select an operation:");
    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");
    print!("Enter your choice: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut operation)
        .expect("Failed to read input");
    match operation.trim() {
        "1" => {
            println!("Hasilnya adalah {}", first_number + second_number)
        }
        "2" => {
            println!("Hasilnya adalah {}", first_number - second_number)
        }
        "3" => {
            println!("Hasilnya adalah {}", first_number * second_number)
        }
        "4" => {
            println!("Hasilnya adalah {}", first_number / second_number)
        }
        _ => println!("Pilihan tidak valid"),
    }
}
