use std::{
    fmt,
    io::{self, Write},
};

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

struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    fn new() -> Self {
        TaskList {
            tasks: Vec::new(),
            next_id: 1,
        }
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

fn main() {
    let mut manager = TaskList::new();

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
                            Ok(()) => println!("Task {id} updated."),
                            Err(e) => println!("{e}"),
                        }
                    }
                }
            }
            Some(Choice::Done) => {
                if let Some(id) = prompt_id("Enter task ID to mark as done: ") {
                    match manager.mark_task_done(id) {
                        Ok(()) => println!("Task {id} marked as done."),
                        Err(e) => println!("{e}"),
                    }
                }
            }
            Some(Choice::Delete) => {
                if let Some(id) = prompt_id("Enter task ID to delete: ") {
                    match manager.delete_task(id) {
                        Ok(()) => println!("Task {id} deleted."),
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
}
