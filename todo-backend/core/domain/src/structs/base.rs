use crate::enums::TaskStatus;

#[derive(Debug, Clone)]
pub struct Base {
    pub title: String,
    pub status: TaskStatus,
}
