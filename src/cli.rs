use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use crate::{
    config::Config,
    fixer::run_fix,
    reporter::{html::HtmlReporter, json_reporter::JsonReporter, terminal::TerminalReporter},
    scanner::Scanner,
};

#[derive(Parser)]
#[command(
    name = "reaper",
    about = "🔍 A blazing-fast dead code finder for Git repositories",
    version,
    author,
    long_about = "reaper scans your Git repository for unused functions, classes, and\nvariables using AST analysis. It supports Python and JavaScript/TypeScript."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a repository for dead code
    Scan {
        /// Path to the repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output format
        #[arg(short, long, default_value = "terminal")]
        format: OutputFormat,

        /// Open HTML report in browser after generation
        #[arg(long, default_value_t = false)]
        open: bool,

        /// Minimum confidence level to report (0-100)
        #[arg(long, default_value_t = 60)]
        min_confidence: u8,

        /// Output file for html/json formats
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Interactively review and fix dead code
    Fix {
        /// Path to the repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Minimum confidence level to report (0-100)
        #[arg(long, default_value_t = 80)]
        min_confidence: u8,
    },
}

#[derive(ValueEnum, Clone, Debug)]
pub enum OutputFormat {
    Terminal,
    Html,
    Json,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan {
            path,
            format,
            open,
            min_confidence,
            output,
        } => {
            let config = Config::load(&path)?;
            let scanner = Scanner::new(path.clone(), config, min_confidence);
            let findings = scanner.scan()?;

            match format {
                OutputFormat::Terminal => {
                    let reporter = TerminalReporter::new();
                    reporter.report(&findings, &path)?;
                }
                OutputFormat::Html => {
                    let out = output.unwrap_or_else(|| path.join("reaper-report.html"));
                    let reporter = HtmlReporter::new();
                    reporter.report(&findings, &path, &out)?;
                    println!("📄 Report saved to: {}", out.display());
                    if open {
                        open::that(&out)?;
                    }
                }
                OutputFormat::Json => {
                    let reporter = JsonReporter::new();
                    if let Some(out) = output {
                        let json = reporter.to_string(&findings)?;
                        std::fs::write(&out, json)?;
                        println!("✅ JSON saved to: {}", out.display());
                    } else {
                        reporter.print(&findings)?;
                    }
                }
            }

            // Exit code 1 if findings exist (useful for CI)
            if !findings.is_empty() {
                std::process::exit(1);
            }
        }
        Commands::Fix { path, min_confidence } => {
            let config = Config::load(&path)?;
            let scanner = Scanner::new(path.clone(), config, min_confidence);
            let findings = scanner.scan()?;
            run_fix(findings, &path)?;
        }
    }

    Ok(())
}
