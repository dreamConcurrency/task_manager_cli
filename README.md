# Task Manager CLI

A simple, CLI task manager written in Rust with automatic JSON persistence and corrupted save-file backup.

## Features
- **CRUD Operations:** Create tasks, view the task list, update completion status, and delete tasks by number.
- **Input Validation:** Prevents creating tasks with empty titles or descriptions and safely handles invalid menu inputs.
- **Automatic Saves:** Saves changes to `tasks.json` automatically after every modification.
- **Data Safety:** If `tasks.json` is missing or broken on startup, it backs up the broken file to `tasks_backup.json` and initializes a new list. So, you can work further, but also you can return to your broken file and figure something out.

## Screenshots

<img width="463" height="328" alt="image" src="https://github.com/user-attachments/assets/8917f25e-493f-4782-991e-e16e4bffae60" />
<img width="1089" height="322" alt="image" src="https://github.com/user-attachments/assets/bd6c77e8-83e4-4a30-b5a0-383f06d2a3b0" />
<img width="916" height="322" alt="image" src="https://github.com/user-attachments/assets/2054051d-a4bb-4314-bccb-0179764900fc" />


## Getting Started

Run the application:
```bash
cargo run
```

## Context
I built this project to practice structs, methods, JSON saving/loading, and treminal I/O.

P.S. After feedback from some cool guys I learned about a lot of things including the "Newtype" pattern.
