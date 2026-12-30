use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Done,
}

impl Filter {
    pub fn matches(self, todo: &Todo) -> bool {
        match self {
            Filter::All => true,
            Filter::Active => !todo.done,
            Filter::Done => todo.done,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(ix: usize) -> Self {
        match ix {
            1 => Filter::Active,
            2 => Filter::Done,
            _ => Filter::All,
        }
    }
}

fn path() -> PathBuf {
    // カレントディレクトリ直下に保存する
    PathBuf::from("todos.json")
}

pub fn load() -> Vec<Todo> {
    fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(todos: &[Todo]) {
    if let Ok(json) = serde_json::to_string_pretty(todos) {
        if let Err(e) = fs::write(path(), json) {
            eprintln!("failed to save: {e}");
        }
    }
}
