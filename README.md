# Task Manager CLI

A simple, CLI task manager written in Rust with automatic JSON persistence and corrupted save-file backup.

## Features
- **CRUD Operations:** Create tasks, view the task list, update completion status, and delete tasks by number.
- **Input Validation:** Prevents creating tasks with empty titles or descriptions and safely handles invalid menu inputs.
- **Automatic Saves:** Saves changes to `tasks.json` automatically after every modification.
- **Data Safety:** If `tasks.json` is missing or broken on startup, it backs up the broken file to `tasks_backup.json` and initializes a new list. So, you can work further, but also you can return to your broken file and figure something out.

## Getting Started

Run the application:
```bash
cargo run
```

## Context
I built this project to practice structs, methods, JSON saving/loading, and treminal I/O.

P.S. After feedback from some cool guys I learned about a lot of things including the "Newtype" pattern.
