use crate::task::{Task, TaskList};
use crate::user_io::read_user_input;

pub mod save;
pub mod task;
pub mod user_io;

use crate::save::{read_tasks, save_tasks};

fn main() {
    println!("Task manager - for your quick notes\n");
    let mut tasks = match read_tasks() {
        Ok(tasks) => tasks,
        Err(_) => {
            println!("Save file is broken or doesn't exist\nNew save file was created");
            let _ = std::fs::rename("tasks.json", "tasks_backup.json");
            TaskList::new()
        },
    };

    loop {
        println!("\n=== Main Menu ===\n");
        println!("1 - Create task");
        println!("2 - Show task(s)");
        println!("3 - Change task's status");
        println!("4 - Delete task");
        println!("5 - About program");
        println!("6 - Exit");

        let user_choice = read_user_input("Enter your choice: ");

        match user_choice {
            1 => {
                let task = Task::create_task();
                tasks.add_to_list(task);
            }
            2 => tasks.show_tasks(),
            3 => tasks.update_status_task(),
            4 => tasks.delete_task(),
            5 => println!("1. Create task - you cannot create a task with an empty title or description.\n\
     2. Show tasks - show all your active and completed tasks.\n\
     3. Change task status - you can update your task status to true (completed) or false (incomplete) as many times as you want.\n\
     4. Delete task - you can delete a chosen task using its number from 'Show tasks'.\n\
     5. About program - short notes about the program.\n\
     Save/Load - when you run this program for the first time, it creates a save file.\n\
     If something is wrong with your save file, it creates a new one and saves your broken file as a backup\n\
     so you can check what's wrong with your old file and fix it."),
            6 => break,
            _ => println!("Invalid choice! Try again!"),
        }
    }

    let _ = save_tasks(&tasks);
}
