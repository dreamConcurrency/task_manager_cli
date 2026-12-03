use std::fs::File;
use std::io::{BufWriter, Read, Write};

use crate::task::TaskList;

pub fn save_tasks(tasks: &TaskList) -> Result<(), Box<dyn std::error::Error>> {
    let file_path = "tasks.json";

    let write_file = File::create(file_path)?;
    let mut writer = BufWriter::new(write_file);

    let json_string = serde_json::to_string_pretty(tasks)?;

    writer.write_all(json_string.as_bytes())?;

    println!("Data saved");
    Ok(())
}

pub fn read_tasks() -> Result<TaskList, Box<dyn std::error::Error>> {
    let file_path = "tasks.json";

    let read_file = File::open(file_path);
    let mut contents = String::new();

    read_file?.read_to_string(&mut contents)?;

    let parsed_tasks = serde_json::from_str(&contents)?;
    Ok(parsed_tasks)
}

