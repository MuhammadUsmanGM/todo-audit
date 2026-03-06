use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

use crate::blame::BlameInfo;

static TODO_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(TODO|FIXME|HACK|XXX|BUG|OPTIMIZE|NOTE|SAFETY)\b[:\s]*(.*)$").unwrap()
});

#[derive(Debug, Clone, serde::Serialize)]
pub struct TodoItem {
    pub file: String,
    pub line: usize,
    pub tag: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blame: Option<BlameInfo>,
}

pub fn scan_file(path: &Path) -> Vec<TodoItem> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let file_str = path.display().to_string();
    let mut items = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        if let Some(caps) = TODO_REGEX.captures(line) {
            let tag = caps[1].to_uppercase();
            let message = caps[2].trim().to_string();
            items.push(TodoItem {
                file: file_str.clone(),
                line: line_num + 1,
                tag,
                message,
                blame: None,
            });
        }
    }

    items
}
