use crate::task::{Task, TaskList};
use crate::user_io::read_user_input;

pub mod save;
pub mod task;
pub mod user_io;

use crate::save::read_tasks;

fn main() {
    let mut tasks = match read_tasks() {
        Ok(file) => file,
        Err(_) => TaskList::new(),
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
}
