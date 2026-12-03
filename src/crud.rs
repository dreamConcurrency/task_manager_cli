use crate::task::Task;
use crate::user_io::{read_description_input, read_user_input, read_title_input};

pub fn create_task() -> Task {
    let title = read_title_input("Enter a title of your new task: ");
    let description = read_description_input("Enter a description of your new task: ");
    let new_task: Task = Task::new(title, description);
    println!(
        "Task was created! Title: {}, Description: {}, Completed: {}",
        new_task.title, new_task.description, new_task.is_completed
    );
    new_task
}

pub fn show_tasks(tasks: &Vec<Task>) {
    let mut index = 1;
    println!("\n=== ALL TASKS ===");
    for task in tasks {
        println!(
            "{}. Title: {}, Description: {}, Completed: {}",
            index, task.title, task.description, task.is_completed
        );
        index += 1;
    }
}

pub fn update_task(tasks: &mut Vec<Task>) {
    let update_user_choice = read_user_input("Enter the number of task you want to update: ");
    let index = usize::from(update_user_choice) - 1;

    if index < tasks.len() {
        let task = &mut tasks[index];
        task.is_completed = true;
        println!("Task was updated!");
    }
}

pub fn delete_task(tasks: &mut Vec<Task>) {
    let delete_user_choice = read_user_input("Enter the number of task you want to delete: ");
    let index = usize::from(delete_user_choice) - 1;

    if index < tasks.len() {
        let _ = &tasks.remove(index);
        println!("Task was deleted!");
    }
}

