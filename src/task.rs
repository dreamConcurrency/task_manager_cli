use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub description: String,
    pub is_completed: bool,
}

impl Task {
    pub fn new(title: String, description: String) -> Task {
        Task {
            title: title,
            description: description,
            is_completed: false,
        }
    }
}
