mod cli;

use crate::cli::Cli;
use anyhow::Context;
use clap::Parser;
use drunk_lexer::tokenize;
use std::fs;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        cli::Commands::Run { path } => run(&path),
        cli::Commands::Tokenize { path } => print_tokens(&path),
    }
}

fn run(path: &Path) -> anyhow::Result<()> {
    anyhow::bail!(
        "interpreter does not exist yet, cannot run {}",
        path.display()
    )
}

fn print_tokens(path: &Path) -> anyhow::Result<()> {
    let source = fs::read_to_string(path)
        .with_context(|| format!("cannot read drunk file {}", path.display()))?;
    let tokens = tokenize(&source).map_err(anyhow::Error::msg)?;

    for token in tokens {
        println!("{:>4}  {:?}", token.line, token.kind);
    }

    Ok(())
}
