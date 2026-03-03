use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Todo {
    id: u32,
    name: String,
    description: String,
    status: TodoStatus,
}

#[derive(Debug, Clone)]
pub enum TodoStatus {
    Created,
    InProgress,
    Canceled,
    Completed,
}

impl Todo {
    pub fn new(id: u32, name: String, description: String) -> Self {
        Self {
            id,
            name,
            description,
            status: TodoStatus::Created
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }
}

#[derive(Deserialize)]
pub struct CreateTodoRequest {
    pub name: String,
    pub description: String,
}
#[derive(Serialize)]
pub struct TodoResponse {
    pub id: u32,
    pub name: String,
    pub description: String,
}
#[derive(Serialize)]
pub struct TodosResponse {
    pub todos: Vec<TodoResponse>,
}

impl TodoResponse {
    pub fn new(todo: Todo) -> Self {
        Self {
            id: todo.id,
            name: todo.name,
            description: todo.description,
        }
    }
}


