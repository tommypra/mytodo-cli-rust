use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Quest {
    pub created_at: String,
    pub name: String,
    pub is_done: bool,
    pub completed_at: Option<String>,
    pub priority: Priority,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct QuestHub {
    pub main: Vec<Quest>,
    pub archived: Vec<Quest>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Priority {
    URGENT,
    NORMAL,
}

