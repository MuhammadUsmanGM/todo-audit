use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize)]
pub struct BlameInfo {
    pub author: String,
    pub date: String,
    pub days_ago: u64,
}

pub fn blame_line(file: &Path, line: usize) -> Option<BlameInfo> {
    let output = Command::new("git")
        .args([
            "blame",
            "-L",
            &format!("{line},{line}"),
            "--porcelain",
            &file.display().to_string(),
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut author = String::new();
    let mut timestamp: i64 = 0;

    for line in text.lines() {
        if let Some(name) = line.strip_prefix("author ") {
            author = name.to_string();
        } else if let Some(ts) = line.strip_prefix("author-time ") {
            timestamp = ts.parse().unwrap_or(0);
        }
    }

    if author.is_empty() || timestamp == 0 {
        return None;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let days_ago = ((now - timestamp) / 86400).max(0) as u64;

    let date = format_timestamp(timestamp);

    Some(BlameInfo {
        author,
        date,
        days_ago,
    })
}

fn format_timestamp(ts: i64) -> String {
    let days_since_epoch = ts / 86400;
    let mut y = 1970i64;
    let mut remaining = days_since_epoch;

    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        y += 1;
    }

    let months = if is_leap(y) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut m = 0;
    for (i, &days) in months.iter().enumerate() {
        if remaining < days {
            m = i + 1;
            break;
        }
        remaining -= days;
    }

    let d = remaining + 1;
    format!("{y:04}-{m:02}-{d:02}")
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn get_current_git_user() -> Option<String> {
    let output = Command::new("git")
        .args(["config", "user.name"])
        .output()
        .ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}
