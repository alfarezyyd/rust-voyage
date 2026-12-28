mod container;
mod todo;

use std::io::{self, Write};

use crate::todo::Todo;
fn main() {
    let mut todo_container = container::Container::new();
    let mut is_exit: bool = false;
    let mut counter: usize = 1;
    while !is_exit {
        let mut choosen_activity: String = String::new();
        println!("Todo Application CLI");
        println!("Choose Menu!");
        println!("1. Display Todo");
        println!("2. Add Todo");
        println!("3. Update Todo");
        println!("4. Delete Todo");
        println!("5. Exit");
        print!("Your choose: ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut choosen_activity)
            .expect("Failed to read input");
        match choosen_activity.trim() {
            "1" => {
                todo_container.display_all();
            }
            "2" => {
                let (new_todo_title, new_todo_description) = read_todo();
                todo_container.add(Todo::new(counter, new_todo_title, new_todo_description, 0));
                println!("Success add todo!");
                counter += 1;
            }
            "3" => {
                let mut id: String = String::new();
                print!("Input number of todo: ");
                io::stdout().flush().unwrap();
                io::stdin()
                    .read_line(&mut id)
                    .expect("failed to read input");
                let parsed_id = match id.trim().parse::<usize>() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Please enter a valid number");
                        return;
                    }
                };

                match todo_container.get_index(parsed_id) {
                    Some(todo_id) => {
                        let (new_todo_title, new_todo_description) = read_todo();
                        todo_container.update(
                            todo_id,
                            Todo::new(parsed_id, new_todo_title, new_todo_description, 0),
                        );
                    }
                    None => {
                        println!("Todo with id {} not found", parsed_id)
                    }
                }
            }
            "4" => {}
            "5" => is_exit = true,
            other => {
                println!("{} is not valid input", other)
            }
        }
    }
}

fn read_todo() -> (String, String) {
    let mut new_todo_title = String::new();
    let mut new_todo_description = String::new();
    print!("Input title: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut new_todo_title)
        .expect("failed to read line");
    print!("Input description: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut new_todo_description)
        .expect("failed to read line");
    return (new_todo_title, new_todo_description);
}
