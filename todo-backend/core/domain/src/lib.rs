pub mod api;
pub mod enums;
pub mod structs;

use enums::TaskStatus;
use structs::{done::Done, pending::Pending};

#[derive(Debug, Clone)]
pub enum ItemTypes {
    Pending(Pending),
    Done(Done),
}

pub fn todo_factory(title: &str, status: TaskStatus) -> ItemTypes {
    match status {
        TaskStatus::Pending => ItemTypes::Pending(Pending::new(title)),
        TaskStatus::Done => ItemTypes::Done(Done::new(title)),
    }
}
