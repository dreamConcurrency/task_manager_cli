use crate::save::save_tasks;
use crate::user_io::{read_string_input, read_user_input};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub description: String,
    pub is_completed: bool,
}

impl Task {
    pub fn new(title: String, description: String) -> Task {
        Task {
            title,
            description,
            is_completed: false,
        }
    }

    pub fn create_task() -> Task {
        loop {
            let title = read_string_input("Enter a title of your new task: ");
            if title.is_empty() {
                println!("Title cannot be empty! Try again!");
                continue;
            }
            let description = read_string_input("Enter a description of your new task: ");
            if description.is_empty() {
                println!("Description cannot be empty! Try again!");
                continue;
            }

            let new_task: Task = Task::new(title, description);
            println!("Task was created! Title: {}, Description: {}, Completed: {}",new_task.title, new_task.description, new_task.is_completed);
            return new_task;
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskList(Vec<Task>);

impl TaskList {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn add_to_list(&mut self, task: Task) {
        self.0.push(task);
        let _ = save_tasks(self);
    }

    pub fn show_tasks(&self) {
        println!("\n=== ALL TASKS ===");

        for (index, task) in self.0.iter().enumerate() {
            println!(
                "{}. Title: {}, Description: {}, Completed: {}",
                index + 1,
                task.title,
                task.description,
                task.is_completed
            );
        }
    }

    pub fn update_status_task(&mut self) {
        let update_user_choice = read_user_input("Enter the number of task's status you want to update: ");
        let Some(index) = usize::from(update_user_choice).checked_sub(1) else {
            println!("\nInvalid chocie! Try again!");
            return;
        }; 

        if index < self.0.len() {
            let task = &mut self.0[index];
            task.is_completed = !task.is_completed; 
            println!("\nTask was updated!");
        } else if index > self.0.len() {
            println!("\nTask wasn't found or doesn't exist!")
        }

        let _ = save_tasks(self);
    }

    pub fn delete_task(&mut self) {
        let delete_user_choice = read_user_input("Enter the number of task you want to delete: ");
        let Some(index) = usize::from(delete_user_choice).checked_sub(1) else {
            println!("\nInvalid choice! Try again!");
            return;
        };

        if index < self.0.len() {
            let _ = &self.0.remove(index);
            println!("\nTask was deleted!");
        } else if index > self.0.len() {
            println!("\nTask wasn't found or doesn't exist!")
        }

        let _ = save_tasks(self);
    }
}
