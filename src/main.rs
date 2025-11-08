use anyhow::{Context, Result};
use std::io::{self, Read, Write};

fn main() -> Result<()> {
    loop {
        let user_input = read_user_input_from_stdin()?;
        let evaluation_result = evaluate_user_input(user_input);
        present_evaluation_result_to_stderr(evaluation_result)?;
    }
}

// Modify the original function to accept input and output sources
fn read_user_input<R: Read, W: Write>(
    input: &mut R,
    output: &mut W
) -> Result<String> {
    write!(output, "$ ")?;
    output.flush()
        .with_context(|| "Error flushing stdout".to_string())?;

    let mut buffer = String::new();
    input.read_to_string(&mut buffer)
        .with_context(|| "Failed to read from stdin".to_string())?;

    Ok(buffer)
}

// Keep the original function as a wrapper
fn read_user_input_from_stdin() -> Result<String> {
    read_user_input(&mut io::stdin(), &mut io::stdout())
}

#[cfg(test)]
mod read_tests {
    use std::io::Cursor;
    use super::*;

    #[test]
    fn test_read_user_input() {
        let mut input = Cursor::new(b"test command\n".to_vec());
        let mut output = Vec::new();

        let result = read_user_input(&mut input, &mut output).unwrap();

        assert_eq!(result, "test command\n".to_string());
        assert_eq!(output, b"$ ".to_vec());
    }
}

fn evaluate_user_input(user_input: String) -> Option<String> {
    let opt = user_input.trim().split_whitespace().next();
    if let Some(command) = opt {
        return Some(format!("{}: command not found", command.to_string()));
    }

    None
}

#[cfg(test)]
mod eval_tests {
    use super::*;

    #[test]
    fn test_evaluate_empty_input() {
        let result = evaluate_user_input(String::from(""));
        assert_eq!(result, None);
    }

    #[test]
    fn test_evaluate_whitespace_input() {
        let result = evaluate_user_input(String::from("   "));
        assert_eq!(result, None);
    }

    #[test]
    fn test_evaluate_command_input() {
        let result = evaluate_user_input(String::from("xyz"));
        assert_eq!(result, Some("xyz: command not found".to_string()));
    }

    #[test]
    fn test_evaluate_command_with_args() {
        let result = evaluate_user_input(String::from("xyz -la"));
        assert_eq!(result, Some("xyz: command not found".to_string()));
    }

    #[test]
    fn test_evaluate_command_with_args_and_extra_whitespace() {
        let result = evaluate_user_input(String::from("   xyz    -la"));
        assert_eq!(result, Some("xyz: command not found".to_string()));
    }
}

fn present_evaluation_result_to_stderr(evaluation_result: Option<String>) -> Result<()> {
    present_evaluation_result(evaluation_result, &mut io::stderr())
}

fn present_evaluation_result<W: Write>(
    evaluation_result: Option<String>,
    output: &mut W
) -> Result<()> {
    if let Some(result) = evaluation_result {
        writeln!(output, "{}", result)?;
    }
    Ok(())
}

#[cfg(test)]
mod present_tests {
    use super::*;
    #[test]
    fn test_present_some_result() {
        let mut output = Vec::new();
        present_evaluation_result(
            Some("test result".to_string()),
            &mut output
        ).unwrap();

        assert_eq!(output, b"test result\n".to_vec());
    }

    #[test]
    fn test_present_none_result() {
        let mut output = Vec::new();
        present_evaluation_result(None, &mut output).unwrap();

        assert_eq!(output, b"".to_vec());
    }
}
    
