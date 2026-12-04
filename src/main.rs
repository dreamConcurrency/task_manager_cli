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
        println!("1 - create task");
        println!("2 - show task(s)");
        println!("3 - complete task");
        println!("4 - delete task");
        println!("5 - exit");

        let user_choice = read_user_input("Enter your choice: ");

        match user_choice {
            1 => {
                let task = Task::create_task();
                tasks.add_to_list(task);
            }
            2 => tasks.show_tasks(),
            3 => tasks.update_task(),
            4 => tasks.delete_task(),
            5 => break,
            _ => println!("Invalid choice! Try again!"),
        }
    }

    let _ = save_tasks(&tasks);
}
