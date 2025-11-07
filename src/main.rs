use anyhow::{Context, Result};
use std::io::{self, Write};

fn main() -> Result<()> {
    print!("$ ");
    io::stdout()
        .flush()
        .with_context(|| "Error flushing stdout".to_string())?;

    let command = get_input()?;
    if let Some(command) = command {
        eprintln!("{}: command not found", command);
    }

    Ok(())
}

fn get_input() -> Result<Option<String>> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .with_context(|| "Failed to read from stdin".to_string())?;

    let opt = input.trim().split_whitespace().next();
    if let Some(command) = opt {
        return Ok(Some(command.to_string()));
    }

    Ok(None)
}
