use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};
use serde::{Deserialize, Serialize};
use std::{fmt, io};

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

// All input goes through dialoguer. Each helper prints its own error and
// returns None if the terminal can't be used, so main can go back to the menu.

/// Asks for text. Empty input is refused: dialoguer asks again.
fn prompt(question: &str) -> Option<String> {
    Input::with_theme(&ColorfulTheme::default())
        .with_prompt(question)
        .interact_text()
        .inspect_err(|e| println!("Input failed: {e}")) // show the error...
        .ok() // ...then Result -> Option
}

/// Asks for a task ID. Typing something that isn't a number: dialoguer asks again.
fn prompt_id(question: &str) -> Option<u32> {
    Input::with_theme(&ColorfulTheme::default())
        .with_prompt(question)
        .interact_text()
        .inspect_err(|e| println!("Input failed: {e}"))
        .ok()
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

/// Shows the arrow-key menu.
/// Ok(None): the user pressed Esc or q. Err: the terminal can't be used.
fn get_choice() -> Result<Option<Choice>, String> {
    let labels: Vec<&str> = Choice::ALL.iter().map(|c| c.label()).collect();

    let index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("What do you want to do?")
        .items(&labels)
        .default(0)
        .interact_opt() // Some(index) on Enter, None on Esc or q
        .map_err(|e| format!("Menu failed: {e}"))?;

    Ok(index.map(|i| Choice::ALL[i]))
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
                if let Some(description) = prompt("Task description") {
                    let id = manager.add_task(description);
                    save_or_warn(&manager);
                    println!("Task added with ID {id}.");
                }
            }
            Some(Choice::View) => manager.view_tasks(),
            Some(Choice::Edit) => {
                if let Some(id) = prompt_id("Task ID to edit") {
                    if manager.get(id).is_none() {
                        println!("Task with ID {id} not found.");
                        continue;
                    }
                    if let Some(new_description) = prompt("New description") {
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
                if let Some(id) = prompt_id("Task ID to mark as done") {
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
                if let Some(id) = prompt_id("Task ID to delete") {
                    // Ask here in main, not in delete_task, so tests never wait for input.
                    let question = match manager.get(id) {
                        Some(task) => format!("Delete {task}?"),
                        None => {
                            println!("Task with ID {id} not found.");
                            continue;
                        }
                    };
                    let sure = Confirm::with_theme(&ColorfulTheme::default())
                        .with_prompt(question)
                        .default(false)
                        .interact()
                        .unwrap_or(false);
                    if !sure {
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
            // Exit, or Esc / q in the menu
            Some(Choice::Exit) | None => break,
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
