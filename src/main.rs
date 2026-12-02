use std::{
    fmt,
    io::{self, Write},
};

use serde::{Deserialize, Serialize};

/// Where the tasks are saved, in the folder you run the program from.
const TASKS_FILE: &str = "tasks.json";

#[derive(Serialize, Deserialize)]
struct Task {
    id: u32,
    description: String,
    done: bool,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}: {}",
            if self.done { "x" } else { " " },
            self.id,
            self.description,
        )
    }
}

#[derive(Serialize, Deserialize)]
struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    /// Finds a task by ID without changing anything.
    fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    fn new() -> Self {
        TaskList {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    /// Loads the tasks from `path`. A missing file means "no tasks yet".
    fn load(path: &str) -> Result<Self, String> {
        let data = match std::fs::read_to_string(path) {
            Ok(data) => data,
            // first run: no file yet, so start with an empty list
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(TaskList::new()),
            Err(e) => return Err(format!("Failed to read {path}: {e}")),
        };
        serde_json::from_str(&data).map_err(|e| format!("Failed to parse {path}: {e}"))
    }

    fn save(&self, path: &str) -> Result<(), String> {
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize tasks: {e}"))?;
        std::fs::write(path, data).map_err(|e| format!("Failed to write file: {e}"))
    }
}

// TaskList only changes data: it takes values and returns results.
// Asking questions and printing messages happens in main, so these methods
// can be tested without a keyboard (milestone 6).
trait TaskManager {
    fn add_task(&mut self, description: String) -> u32;
    fn view_tasks(&self);
    fn edit_task(&mut self, id: u32, new_description: String) -> Result<(), String>;
    fn delete_task(&mut self, id: u32) -> Result<(), String>;
    fn mark_task_done(&mut self, id: u32) -> Result<(), String>;
}

impl TaskManager for TaskList {
    /// Adds a task and returns its new ID.
    fn add_task(&mut self, description: String) -> u32 {
        let id = self.next_id;
        self.tasks.push(Task {
            id,
            description,
            done: false,
        });
        self.next_id += 1;
        id
    }

    fn view_tasks(&self) {
        if self.tasks.is_empty() {
            println!("No tasks available.");
            return;
        }

        for task in &self.tasks {
            println!("{}", task);
        }
    }

    fn mark_task_done(&mut self, id: u32) -> Result<(), String> {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                if task.done {
                    return Err(format!("Task with ID {id} is already marked as done."));
                }

                task.done = true;
                Ok(())
            }
            None => Err(format!("Task with ID {id} not found.")),
        }
    }

    fn delete_task(&mut self, id: u32) -> Result<(), String> {
        match self.tasks.iter().position(|t| t.id == id) {
            Some(pos) => {
                self.tasks.remove(pos);
                Ok(())
            }
            None => Err(format!("Task with ID {id} not found.")),
        }
    }

    fn edit_task(&mut self, id: u32, new_description: String) -> Result<(), String> {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(task) => {
                task.description = new_description;
                Ok(())
            }
            None => Err(format!("Task with ID {id} not found.")),
        }
    }
}

/// Prints the question and returns the trimmed answer.
fn prompt(question: &str) -> String {
    print!("{question}");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

/// Asks for a task ID. Prints "Invalid ID." and returns None if it isn't a number.
fn prompt_id(question: &str) -> Option<u32> {
    match prompt(question).parse::<u32>() {
        Ok(id) => Some(id),
        Err(_) => {
            println!("Invalid ID.");
            None
        }
    }
}

/// One menu option. The order of `Choice::ALL` is the order in the menu.
#[derive(Clone, Copy)]
enum Choice {
    Add,
    View,
    Edit,
    Delete,
    Done,
    Exit,
}

impl Choice {
    /// Every option, in menu order: option 1 is ALL[0], and so on.
    /// This is the only place the order is defined.
    const ALL: [Choice; 6] = [
        Choice::Add,
        Choice::View,
        Choice::Edit,
        Choice::Delete,
        Choice::Done,
        Choice::Exit,
    ];

    /// The text shown in the menu.
    fn label(&self) -> &str {
        match self {
            Choice::Add => "Add task",
            Choice::View => "View tasks",
            Choice::Edit => "Edit task",
            Choice::Delete => "Delete task",
            Choice::Done => "Mark task as done",
            Choice::Exit => "Exit",
        }
    }
}

/// The menu on one line: "(1) Add task | (2) View tasks | ..."
fn menu_line() -> String {
    Choice::ALL
        .iter()
        .enumerate()
        .map(|(i, choice)| format!("({}) {}", i + 1, choice.label()))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Asks for a menu choice.
/// Err: no input at all (ctrl+d). Ok(None): not a valid choice.
fn get_choice() -> Result<Option<Choice>, String> {
    print!("Enter your choice: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input).unwrap();
    if bytes == 0 {
        return Err("No input received. Exiting.".to_string());
    }

    // "3" -> 3 -> ALL[2]. Anything else (not a number, 0, too big) -> None.
    let choice = input
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .and_then(|i| Choice::ALL.get(i).copied());
    Ok(choice)
}

/// Saves after a change. A failed save prints a warning; the change stays in memory.
fn save_or_warn(list: &TaskList) {
    if let Err(e) = list.save(TASKS_FILE) {
        println!("Warning: {e}");
    }
}

fn main() {
    // Broken file: stop instead of starting empty, so the next save
    // doesn't overwrite the tasks in it.
    let mut manager = match TaskList::load(TASKS_FILE) {
        Ok(list) => list,
        Err(e) => {
            println!("Error: {e}");
            println!("Fix or move {TASKS_FILE}, then run again.");
            return;
        }
    };

    loop {
        println!("{}", "-".repeat(70));
        println!("{}", menu_line());

        let choice = match get_choice() {
            Ok(choice) => choice,
            Err(e) => {
                println!("{e}");
                break;
            }
        };

        println!();

        match choice {
            Some(Choice::Add) => {
                let description = prompt("Enter task description: ");
                if description.is_empty() {
                    println!("Task description cannot be empty.");
                } else {
                    let id = manager.add_task(description);
                    save_or_warn(&manager);
                    println!("Task added with ID {id}.");
                }
            }
            Some(Choice::View) => manager.view_tasks(),
            Some(Choice::Edit) => {
                if let Some(id) = prompt_id("Enter task ID to edit: ") {
                    let new_description = prompt("Enter new task description: ");
                    if new_description.is_empty() {
                        println!("Task description cannot be empty.");
                    } else {
                        match manager.edit_task(id, new_description) {
                            Ok(()) => {
                                save_or_warn(&manager);
                                println!("Task {id} updated.");
                            }
                            Err(e) => println!("{e}"),
                        }
                    }
                }
            }
            Some(Choice::Done) => {
                if let Some(id) = prompt_id("Enter task ID to mark as done: ") {
                    match manager.mark_task_done(id) {
                        Ok(()) => {
                            save_or_warn(&manager);
                            println!("Task {id} marked as done.");
                        }
                        Err(e) => println!("{e}"),
                    }
                }
            }
            Some(Choice::Delete) => {
                if let Some(id) = prompt_id("Enter task ID to delete: ") {
                    // Ask here in main, not in delete_task, so tests never wait for input.
                    match manager.get(id) {
                        None => {
                            println!("Task with ID {id} not found.");
                            continue;
                        }
                        Some(task) => {
                            println!("Are you sure you want to delete the following task?");
                            println!("{task}");
                        }
                    }
                    if prompt("Type 'yes' to confirm: ").to_lowercase() != "yes" {
                        println!("Deletion cancelled.");
                        continue;
                    }

                    match manager.delete_task(id) {
                        Ok(()) => {
                            save_or_warn(&manager);
                            println!("Task {id} deleted.");
                        }
                        Err(e) => println!("{e}"),
                    }
                }
            }
            Some(Choice::Exit) => break,
            None => println!("Invalid choice, please try again."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_not_reused_after_delete() {
        let mut list = TaskList::new();
        list.add_task("A".to_string());
        list.add_task("B".to_string());
        list.delete_task(2).unwrap();
        assert_eq!(list.add_task("C".to_string()), 3);
    }

    #[test]
    fn mark_task_done_twice() {
        let mut list = TaskList::new();
        let id = list.add_task("A".to_string());
        assert!(list.mark_task_done(id).is_ok());
        assert!(list.mark_task_done(id).is_err());
    }

    #[test]
    fn edit_task_changes_description() {
        let mut list = TaskList::new();
        let id = list.add_task("A".to_string());
        assert!(list.edit_task(id, "B".to_string()).is_ok());
        assert_eq!(list.tasks[0].description, "B");
    }

    #[test]
    fn delete_task_removes_task() {
        let mut list = TaskList::new();
        let id = list.add_task("A".to_string());
        assert!(list.delete_task(id).is_ok());
        assert!(list.tasks.is_empty());
    }

    #[test]
    fn delete_nonexistent_task_returns_error() {
        let mut list = TaskList::new();
        assert!(list.delete_task(999).is_err());
    }
}
