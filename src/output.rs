use colored::Colorize;

use crate::cli::OutputFormat;
use crate::scanner::TodoItem;

pub fn print_results(items: &[TodoItem], format: &OutputFormat, plain: bool) {
    if plain {
        colored::control::set_override(false);
    }

    match format {
        OutputFormat::Text => print_text(items),
        OutputFormat::Json => print_json(items),
    }
}

fn print_text(items: &[TodoItem]) {
    if items.is_empty() {
        println!("{}", "No TODOs found.".dimmed());
        return;
    }

    println!(
        "{} {} found\n",
        items.len().to_string().bold(),
        if items.len() == 1 { "TODO" } else { "TODOs" }
    );

    for item in items {
        let tag_colored = match item.tag.as_str() {
            "FIXME" | "BUG" | "SAFETY" => item.tag.red().bold(),
            "HACK" | "XXX" => item.tag.yellow().bold(),
            "OPTIMIZE" | "NOTE" => item.tag.cyan().bold(),
            _ => item.tag.blue().bold(),
        };

        print!("  {} {}:{}", tag_colored, item.file.dimmed(), item.line);

        if let Some(ref blame) = item.blame {
            print!(
                " ({}, {} days ago)",
                blame.author.green(),
                blame.days_ago
            );
        }

        println!();
        println!("    {}", item.message);
        println!();
    }
}

fn print_json(items: &[TodoItem]) {
    let output = serde_json::json!({
        "total": items.len(),
        "todos": items,
    });
    println!("{}", serde_json::to_string_pretty(&output).unwrap());
}
