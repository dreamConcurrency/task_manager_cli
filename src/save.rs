use std::fs::File;
use std::io::{BufWriter, Read, Write};
use anyhow::{Context, Result};

use crate::task::TaskList;

const FILE_PATH: &str = "tasks.json";

pub fn save_tasks(tasks: &TaskList) -> Result<()> {
    let write_file = File::create(FILE_PATH)
        .with_context(|| format!("The file wasn't created {}", FILE_PATH))?;
    let mut writer = BufWriter::new(write_file);

    let json_string = serde_json::to_string_pretty(tasks)
        .context("Error with serialization tasks in JSON")?;

    writer.write_all(json_string.as_bytes())?;
    writer.flush().context("Error!")?;

    //println!("Data saved");
    Ok(())
}

pub fn read_tasks() -> Result<TaskList> {
    let read_file = File::open(FILE_PATH);
    let mut contents = String::new();

    read_file?.read_to_string(&mut contents)
        .with_context(|| format!("Error! Coudn't read file {}", FILE_PATH))?;

    let parsed_tasks = serde_json::from_str(&contents)
        .with_context(|| format!("Error! File broke or has a incorrect format!"))?;
    Ok(parsed_tasks)
}

