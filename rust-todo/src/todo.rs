pub struct Todo {
    pub id: usize,
    title: String,
    description: String,
    priority: usize,
}

impl Todo {
    pub fn new(id: usize, title: String, description: String, priority: usize) -> Self {
        Todo {
            id,
            title,
            description,
            priority,
        }
    }

    pub fn id(&self) -> usize {
        return self.id;
    }

    pub fn title(&self) -> &str {
        return self.title.trim();
    }

    pub fn description(&self) -> &str {
        return &self.description;
    }

    pub fn priority(&self) -> usize {
        return self.priority;
    }
}
