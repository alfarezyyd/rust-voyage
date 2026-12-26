use crate::todo::{Todo};

pub struct Container {
    todos: Vec<Todo>,
}

impl Container {
    pub fn new() -> Self{
        Container {
            todos: Vec::<Todo>::new()
        }
    }

    pub  fn add(&mut self, new_todo: Todo){
        self.todos.push(new_todo)
    }

    pub fn display_all(&self) {
        for item in self.todos.iter() {
            println!("{}. {}", item.id(), item.title());
            println!("{}", item.description());
        }
    }
    
}