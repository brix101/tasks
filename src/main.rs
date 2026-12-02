use std::io::{self, Write};

struct Task {
    id: u32,
    description: String,
    done: bool,
}

trait TaskManager {
    fn add_task(&mut self, description: String);
    fn view_tasks(&self);
    fn mark_task_done(&mut self, id: u32);
    fn delete_task(&mut self, id: u32);
}

struct TaskList {
    tasks: Vec<Task>,
}

impl TaskManager for TaskList {
    fn add_task(&mut self, description: String) {
        let id = self.tasks.len() as u32 + 1;
        let task = Task {
            id,
            description,
            done: false,
        };
        self.tasks.push(task);
        println!("Task added with ID {}", id);
    }

    fn view_tasks(&self) {
        for task in &self.tasks {
            println!(
                "{}: {} [{}]",
                task.id,
                task.description,
                if task.done { "Done" } else { "Not Done" }
            );
        }
    }

    fn mark_task_done(&mut self, id: u32) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.done = true;
        } else {
            println!("Task with ID {} not found.", id);
        }
    }

    fn delete_task(&mut self, id: u32) {
        if let Some(pos) = self.tasks.iter().position(|t| t.id == id) {
            self.tasks.remove(pos);
        } else {
            println!("Task with ID {} not found.", id);
        }
    }
}

fn main() {
    let mut list = TaskList { tasks: Vec::new() };
    let manager: &mut dyn TaskManager = &mut list;

    loop {
        println!("(1) Add task");
        println!("(2) View tasks");
        println!("(3) Mark task as done");
        println!("(4) Delete task");
        println!("(5) Exit");
        print!("Enter your choice: ");

        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim().parse::<u32>().unwrap_or(0);

        match choice {
            1 => {
                print!("Enter task description: ");
                io::stdout().flush().unwrap();
                let mut description = String::new();
                io::stdin().read_line(&mut description).unwrap();
                manager.add_task(description.trim().to_string());
            }
            2 => {
                manager.view_tasks();
            }
            3 => {
                print!("Enter task ID to mark as done: ");
                io::stdout().flush().unwrap();
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).unwrap();
                if let Ok(id) = id_str.trim().parse::<u32>() {
                    manager.mark_task_done(id);
                } else {
                    println!("Invalid ID.");
                }
            }
            4 => {
                print!("Enter task ID to delete: ");
                io::stdout().flush().unwrap();
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).unwrap();
                if let Ok(id) = id_str.trim().parse::<u32>() {
                    manager.delete_task(id);
                } else {
                    println!("Invalid ID.");
                }
            }
            5 => break,
            _ => println!("Invalid choice, please try again."),
        }
    }
}
