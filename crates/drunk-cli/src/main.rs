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
    let tokens = match tokenize(&source) {
        Ok(tokens) => tokens,
        Err(err) => anyhow::bail!("{}", err.render(&source)),
    };

    for token in tokens {
        let position = token.position;
        println!(
            "{:>4}:{:<3}  {:?}",
            position.line, position.column, token.kind
        );
    }

    Ok(())
}
