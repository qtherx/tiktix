use serde_json::json;
use std::env;
use todo_core_data::jsonfile::{delete_item, get_all, get_item, save_item};
use todo_core_domain::{ItemTypes, enums::TaskStatus, todo_factory};

const FILE_PATH: &str = "target/tasks.json";

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: cargo run -p todo-server -- <create|get|edit|delete> <title>");
        return;
    }

    let command = args[1].as_str();
    let title = args[2].as_str();

    match command {
        "create" => {
            let item = todo_factory(title, TaskStatus::Pending);
            if let ItemTypes::Pending(pending) = item {
                save_item(
                    FILE_PATH,
                    &pending.super_struct.title,
                    json!(pending.super_struct.status.to_string()),
                );
                println!("Created task: {title}");
            }
        }
        "get" => match get_item(FILE_PATH, title) {
            Some(status) => println!("{title}: {status}"),
            None => println!("Task not found: {title}"),
        },
        "edit" => {
            let item = todo_factory(title, TaskStatus::Done);
            if let ItemTypes::Done(done) = item {
                save_item(
                    FILE_PATH,
                    &done.super_struct.title,
                    json!(done.super_struct.status.to_string()),
                );
                println!("Marked task as done: {title}");
            }
        }
        "delete" => {
            delete_item(FILE_PATH, title);
            println!("Deleted task: {title}");
        }
        _ => println!(
            "Unknown command: {command}. All tasks: {:?}",
            get_all(FILE_PATH)
        ),
    }
}
