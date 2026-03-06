mod blame;
mod cli;
mod output;
mod scanner;

use clap::Parser;
use ignore::WalkBuilder;

use cli::Cli;
use scanner::TodoItem;

fn main() {
    let args = Cli::parse();

    let mut todos: Vec<TodoItem> = Vec::new();

    let walker = WalkBuilder::new(&args.path)
        .hidden(true)
        .git_ignore(true)
        .build();

    for entry in walker.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        if let Some(ref glob) = args.file {
            let name = path.display().to_string();
            if !name.contains(glob) {
                continue;
            }
        }

        let items = scanner::scan_file(path);
        todos.extend(items);
    }

    // Filter by tag type
    if let Some(ref tag) = args.tag_type {
        let tag_upper = tag.to_uppercase();
        todos.retain(|t| t.tag == tag_upper);
    }

    // Attach blame info when needed
    let needs_blame = args.stale.is_some() || args.mine || args.author.is_some();
    if needs_blame {
        for todo in &mut todos {
            let path = std::path::Path::new(&todo.file);
            todo.blame = blame::blame_line(path, todo.line);
        }
    }

    // Filter by --stale
    if let Some(days) = args.stale {
        todos.retain(|t| t.blame.as_ref().is_some_and(|b| b.days_ago >= days));
    }

    // Filter by --mine
    if args.mine {
        if let Some(user) = blame::get_current_git_user() {
            todos.retain(|t| t.blame.as_ref().is_some_and(|b| b.author == user));
        }
    }

    // Filter by --author
    if let Some(ref author_name) = args.author {
        let lower = author_name.to_lowercase();
        todos.retain(|t| {
            t.blame
                .as_ref()
                .is_some_and(|b| b.author.to_lowercase().contains(&lower))
        });
    }

    output::print_results(&todos, &args.format, args.plain);
}
