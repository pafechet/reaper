use anyhow::Result;

mod cli;
mod config;
mod fixer;
mod walker;
mod reporter;
mod scanner;

fn main() -> Result<()> {
    cli::run()
}
