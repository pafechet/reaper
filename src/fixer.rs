use anyhow::Result;
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Select};
use std::path::Path;

use crate::scanner::finding::Finding;

pub fn run_fix(findings: Vec<Finding>, root: &Path) -> Result<()> {
    if findings.is_empty() {
        println!("\n  {} Nothing to fix — no dead code found!\n", "✓".green().bold());
        return Ok(());
    }

    println!(
        "\n  {} Interactive fix mode — {} dead symbol{} to review\n",
        "⚡".yellow(),
        findings.len().to_string().yellow().bold(),
        if findings.len() == 1 { "" } else { "s" }
    );
    println!("  Use arrow keys to choose an action for each finding.\n");

    let mut whitelisted: Vec<String> = Vec::new();
    let mut deleted = 0usize;
    let mut commented = 0usize;
    let mut skipped = 0usize;

    let total = findings.len();

    for (idx, finding) in findings.iter().enumerate() {
        let rel = finding
            .file
            .strip_prefix(root)
            .unwrap_or(&finding.file)
            .display()
            .to_string();

        println!(
            "  [{}/{}] {} {} {} {}",
            (idx + 1).to_string().bright_black(),
            total.to_string().bright_black(),
            match finding.kind {
                crate::scanner::finding::FindingKind::Function => " fn  ".on_blue().white(),
                crate::scanner::finding::FindingKind::Class => " cls ".on_magenta().white(),
                crate::scanner::finding::FindingKind::Variable => " var ".on_yellow().black(),
            },
            finding.name.red().bold(),
            "in".bright_black(),
            format!("{}:{}", rel, finding.line).white()
        );

        // Show context
        for (ln, line_text) in &finding.context {
            let prefix = format!("  {:>4} │ ", ln).bright_black().to_string();
            if *ln == finding.line {
                println!("{}{}", prefix, line_text.trim_end().bright_red());
            } else {
                println!("{}{}", prefix, line_text.trim_end().bright_black());
            }
        }
        println!();

        let choices = &[
            "  skip         — keep it, do nothing",
            "  delete       — remove the line(s)",
            "  comment out  — prefix with # or //",
            "  whitelist    — never flag this name again",
            "  quit         — stop fix mode",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .items(choices)
            .default(0)
            .interact_opt()?;

        match selection {
            Some(0) => {
                skipped += 1;
                println!("  {} Skipped\n", "→".bright_black());
            }
            Some(1) => {
                match delete_line(&finding.file, finding.line) {
                    Ok(_) => {
                        deleted += 1;
                        println!("  {} Deleted line {}\n", "✓".green(), finding.line);
                    }
                    Err(e) => println!("  {} Error: {e}\n", "✗".red()),
                }
            }
            Some(2) => {
                match comment_line(&finding.file, finding.line) {
                    Ok(_) => {
                        commented += 1;
                        println!("  {} Commented out line {}\n", "✓".green(), finding.line);
                    }
                    Err(e) => println!("  {} Error: {e}\n", "✗".red()),
                }
            }
            Some(3) => {
                whitelisted.push(finding.name.clone());
                skipped += 1;
                println!("  {} Added '{}' to whitelist\n", "✓".cyan(), finding.name);
            }
            Some(4) | None => {
                println!("\n  {} Quit fix mode early.\n", "→".bright_black());
                break;
            }
            _ => {}
        }
    }

    // Save whitelist additions
    if !whitelisted.is_empty() {
        save_whitelist(root, &whitelisted)?;
        println!(
            "  {} Saved {} name{} to .reaper.toml\n",
            "✓".cyan(),
            whitelisted.len(),
            if whitelisted.len() == 1 { "" } else { "s" }
        );
    }

    println!(
        "  {} Done — {} deleted, {} commented, {} skipped\n",
        "◆".green().bold(),
        deleted.to_string().green().bold(),
        commented.to_string().yellow().bold(),
        skipped.to_string().bright_black(),
    );

    Ok(())
}

fn delete_line(file: &Path, line: usize) -> Result<()> {
    let content = std::fs::read_to_string(file)?;
    let lines: Vec<&str> = content.lines().collect();
    let new_content: String = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| i + 1 != line)
        .map(|(_, l)| *l)
        .collect::<Vec<_>>()
        .join("\n");
    // Preserve trailing newline
    let new_content = if content.ends_with('\n') {
        new_content + "\n"
    } else {
        new_content
    };
    std::fs::write(file, new_content)?;
    Ok(())
}

fn comment_line(file: &Path, line: usize) -> Result<()> {
    let content = std::fs::read_to_string(file)?;
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    if let Some(target) = lines.get_mut(line - 1) {
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        let prefix = match ext {
            "py" => "# ",
            "js" | "ts" | "jsx" | "tsx" | "mjs" | "cjs" => "// ",
            _ => "# ",
        };
        *target = format!("{prefix}{target}");
    }
    let new_content = lines.join("\n");
    let new_content = if content.ends_with('\n') {
        new_content + "\n"
    } else {
        new_content
    };
    std::fs::write(file, new_content)?;
    Ok(())
}

fn save_whitelist(root: &Path, names: &[String]) -> Result<()> {
    let path = root.join(".reaper.toml");
    let existing = if path.exists() {
        std::fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let mut config: toml::Value = if existing.is_empty() {
        toml::Value::Table(toml::map::Map::new())
    } else {
        toml::from_str(&existing)?
    };
    if let Some(table) = config.as_table_mut() {
        let whitelist = table
            .entry("whitelist")
            .or_insert(toml::Value::Array(vec![]));
        if let toml::Value::Array(arr) = whitelist {
            for name in names {
                let v = toml::Value::String(name.clone());
                if !arr.contains(&v) {
                    arr.push(v);
                }
            }
        }
    }
    std::fs::write(path, toml::to_string(&config)?)?;
    Ok(())
}
