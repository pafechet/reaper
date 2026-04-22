use anyhow::Result;
use colored::Colorize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::scanner::finding::{Finding, FindingKind};

pub struct TerminalReporter;

impl TerminalReporter {
    pub fn new() -> Self {
        TerminalReporter
    }

    pub fn report(&self, findings: &[Finding], root: &Path) -> Result<()> {
        if findings.is_empty() {
            println!(
                "\n  {} No dead code found! Your codebase is clean.\n",
                "✓".green().bold()
            );
            return Ok(());
        }

        // Group findings by file
        let mut by_file: BTreeMap<&PathBuf, Vec<&Finding>> = BTreeMap::new();
        for f in findings {
            by_file.entry(&f.file).or_default().push(f);
        }

        println!();

        let mut total_fn = 0usize;
        let mut total_cls = 0usize;
        let mut total_var = 0usize;

        for (file, file_findings) in &by_file {
            // File header
            let rel = file.strip_prefix(root).unwrap_or(file);
            println!(
                "  {} {}",
                "▸".bright_blue().bold(),
                rel.display().to_string().white().bold()
            );

            for f in file_findings {
                match f.kind {
                    FindingKind::Function => total_fn += 1,
                    FindingKind::Class => total_cls += 1,
                    FindingKind::Variable => total_var += 1,
                }

                let kind_badge = match f.kind {
                    FindingKind::Function => " fn  ".on_blue().white().bold(),
                    FindingKind::Class => " cls ".on_magenta().white().bold(),
                    FindingKind::Variable => " var ".on_yellow().black().bold(),
                };
                let conf_badge = if f.confidence >= 90 {
                    format!("{}%", f.confidence).red().bold()
                } else {
                    format!("{}%", f.confidence).yellow().bold()
                };

                println!(
                    "    {} {} {} {}  {}",
                    kind_badge,
                    conf_badge,
                    format!("line {}", f.line).bright_black(),
                    f.name.red().bold(),
                    "— never referenced".bright_black().italic()
                );

                // Show context snippet
                for (ln, line_text) in &f.context {
                    let line_str = format!("{:>4} │ ", ln).bright_black().to_string();
                    if *ln == f.line {
                        println!(
                            "         {}{}",
                            line_str,
                            line_text.trim_end().bright_red()
                        );
                    } else {
                        println!(
                            "         {}{}",
                            line_str,
                            line_text.trim_end().bright_black()
                        );
                    }
                }
                println!();
            }
        }

        // Summary bar
        let total = findings.len();
        let files = by_file.len();
        println!(
            "  {} Found {} dead symbol{} across {} file{}",
            "◆".red().bold(),
            total.to_string().red().bold(),
            if total == 1 { "" } else { "s" },
            files.to_string().yellow().bold(),
            if files == 1 { "" } else { "s" },
        );
        if total_fn > 0 {
            println!("    {} functions", total_fn.to_string().blue().bold());
        }
        if total_cls > 0 {
            println!("    {} classes", total_cls.to_string().magenta().bold());
        }
        if total_var > 0 {
            println!("    {} variables", total_var.to_string().yellow().bold());
        }
        println!();
        println!(
            "  {} Run {} to interactively delete dead code.",
            "→".bright_blue(),
            "reaper fix <path>".cyan().bold()
        );
        println!();

        Ok(())
    }
}
