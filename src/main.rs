use anyhow::{Context, Result};
use std::io::{self, BufRead, Read, Write};
use std::process;
use crate::EvalResult::Failure;

#[derive(Debug)]
#[derive(PartialEq)]
enum EvalResult {
    Failure(String),
    Exit(i32),
    NoOp
}

fn main() -> Result<()> {
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    
    loop {
        let user_input = read_user_input(&mut stdin, &mut stdout)?;
        let evaluation_result = evaluate_user_input(user_input);
        if let EvalResult::Exit(code) = evaluation_result {
            process::exit(code);
        }
        present_evaluation_result(evaluation_result, &mut stdout, &mut stderr);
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

    let mut reader = io::BufReader::new(input);
    let mut buffer = String::new();
    reader.read_line(&mut buffer)
        .with_context(|| "Failed to read from stdin".to_string())?;

    Ok(buffer)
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

fn evaluate_user_input(user_input: String) -> EvalResult {
    let opt = user_input.trim().split_whitespace().next();
        
    if let Some(command) = opt {
        if command == "exit" {
            EvalResult::Exit(0)
        } else {
            Failure(format!("{}: command not found", command))
        }
    } else {
        EvalResult::NoOp
    }
}

#[cfg(test)]
mod eval_tests {
    use super::*;

    #[test]
    fn test_evaluate_empty_input() {
        let result = evaluate_user_input(String::from(""));
        assert_eq!(result, EvalResult::NoOp);
    }

    #[test]
    fn test_evaluate_whitespace_input() {
        let result = evaluate_user_input(String::from("   "));
        assert_eq!(result, EvalResult::NoOp);
    }

    #[test]
    fn test_evaluate_command_input() {
        let result = evaluate_user_input(String::from("xyz"));
        assert_eq!(result, Failure("xyz: command not found".to_string()));
    }

    #[test]
    fn test_evaluate_command_with_args() {
        let result = evaluate_user_input(String::from("xyz -la"));
        assert_eq!(result, Failure("xyz: command not found".to_string()));
    }

    #[test]
    fn test_evaluate_command_with_args_and_extra_whitespace() {
        let result = evaluate_user_input(String::from("   xyz    -la"));
        assert_eq!(result, Failure("xyz: command not found".to_string()));
    }
}


fn present_evaluation_result<O: Write, E: Write>(evaluation_result: EvalResult, _: &mut O, stderr: &mut E) {
    match evaluation_result {
        Failure(result) => {
            writeln!(stderr, "{}", result).unwrap();
        },
        _ => {}
    }
}

#[cfg(test)]
mod present_tests {
    use super::*;
    #[test]
    fn test_present_failure_result() {
        let mut output = Vec::new();
        let mut error = Vec::new();
        present_evaluation_result(
            Failure("test result".to_string()), &mut output, &mut error);

        assert_eq!(output, b"".to_vec());
        assert_eq!(error, b"test result\n".to_vec());
    }

    #[test]
    fn test_present_none_result() {
        let mut output = Vec::new();
        let mut error = Vec::new();
        present_evaluation_result(EvalResult::NoOp, &mut output, &mut error);

        assert_eq!(output, b"".to_vec());
        assert_eq!(error, b"".to_vec());
    }
}
    
