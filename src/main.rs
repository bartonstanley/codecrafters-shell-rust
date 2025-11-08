use anyhow::{Context, Result};
use std::io::{self, Write};

fn main() -> Result<()> {
    loop {
        let user_input = read_user_input()?;
        let evaluation_result = evaluate_user_input(user_input);
        present_evaluation_result(evaluation_result);
    }
}

fn read_user_input() -> Result<String> {
    print!("$ ");
    io::stdout()
        .flush()
        .with_context(|| "Error flushing stdout".to_string())?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .with_context(|| "Failed to read from stdin".to_string())?;

    Ok(input)
}

fn evaluate_user_input(user_input: String) -> Option<String> {
    let opt = user_input.trim().split_whitespace().next();
    if let Some(command) = opt {
        return Some(format!("{}: command not found", command.to_string()));
    }

    None
}

fn present_evaluation_result(evaluation_result: Option<String>) {
    if let Some(result) = evaluation_result {
        eprintln!("{}", result);
    }
}
