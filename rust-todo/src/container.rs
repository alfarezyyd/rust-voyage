use crate::todo::Todo;

pub struct Container {
    todos: Vec<Todo>,
}

impl Container {
    pub fn new() -> Self {
        Container {
            todos: Vec::<Todo>::new(),
        }
    }

    pub fn add(&mut self, new_todo: Todo) {
        self.todos.push(new_todo)
    }

    pub fn display_all(&self) {
        for item in self.todos.iter() {
            println!("{}. {}", item.id(), item.title());
            println!("{}", item.description());
        }
    }

    pub fn get_index(&self, id: usize) -> Option<usize> {
        for (index, todo) in self.todos.iter().enumerate() {
            if todo.id == id {
                return Some(index);
            }
        }
        return None;
    }

    pub fn update(&mut self, id: usize, new_todo: Todo) {
        self.todos[id] = new_todo
    }

    pub fn delete(&mut self, id: usize) {
        let index = self.get_index(id);
        match index {
            Some(id) => {
                let deleted_member = self.todos.remove(id);
                println!("{} successfully deleted", deleted_member.title())
            }
            None => {
                println!("Data not found")
            }
        }
    }
}
