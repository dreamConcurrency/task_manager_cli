use crate::user_io::read_user_input;

pub mod crud;
pub mod save;
pub mod task;
pub mod user_io;

use crate::crud::{create_task, delete_task, show_tasks, update_task};
use crate::save::{read_tasks, save_tasks};

fn main() {
    let mut tasks = match read_tasks() {
        Ok(file) => file,
        Err(_) => Vec::new(),
    };

    loop {
        println!("\n=== Task manager ===\n");
        println!("1 - create task");
        println!("2 - show task(s)");
        println!("3 - complete task");
        println!("4 - delete task");
        println!("5 - exit");

        let user_choice = read_user_input("Enter your choice: ");

        match user_choice {
            1 => {
                let task = create_task();
                tasks.push(task);
                let _ = save_tasks(&tasks);
            }
            2 => {
                show_tasks(&tasks);
            }
            3 => {
                update_task(&mut tasks);
                let _ = save_tasks(&tasks);
            }
            4 => {
                delete_task(&mut tasks);
                let _ = save_tasks(&tasks);
            }
            5 => break,
            _ => println!("Invalid choice! Try again!"),
        }
    }
}
