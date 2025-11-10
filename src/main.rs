use anyhow::{Context, Result};
use std::io::{self, BufRead, Read, Write};
use std::process;

type ParsedUserInput = Option<(String, String)>;

fn main() -> Result<()> {
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();

    loop {
        let user_input = read_user_input(&mut stdin, &mut stdout)?;
        let parsed_user_input = parse_user_input(user_input);
        let evaluation_result = evaluate_user_input(parsed_user_input, &mut stdout, &mut stderr);
        if let Some(code) = evaluation_result {
            process::exit(code);
        }
        // present_evaluation_result(evaluation_result, &mut stdout, &mut stderr);
    }
}

fn read_user_input<R: Read, W: Write>(input: &mut R, output: &mut W) -> Result<String> {
    write!(output, "$ ")?;
    output
        .flush()
        .with_context(|| "Error flushing stdout".to_string())?;

    let mut reader = io::BufReader::new(input);
    let mut buffer = String::new();
    reader
        .read_line(&mut buffer)
        .with_context(|| "Failed to read from stdin".to_string())?;

    Ok(buffer)
}

#[cfg(test)]
mod read_tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_read_user_input() {
        let mut input = Cursor::new(b"test command\n".to_vec());
        let mut output = Vec::new();

        let result = read_user_input(&mut input, &mut output).unwrap();

        assert_eq!(result, "test command\n".to_string());
        assert_eq!(output, b"$ ".to_vec());
    }
}

fn parse_user_input(user_input: String) -> ParsedUserInput {
    if user_input.is_empty() {
        return None;
    }

    let mut split_whitespace = user_input.trim().split_whitespace();
    let command_opt = split_whitespace.next();
    if let Some(command) = command_opt {
        let arguments = split_whitespace.collect::<Vec<&str>>().join(" ");
        Some((String::from(command), arguments))
    } else {
        None
    }
}

#[cfg(test)]
mod parse_tests {
    use super::*;

    #[test]
    fn test_parse_empty_string() {
        let result = parse_user_input(String::from(""));
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_whitespace_only() {
        let result = parse_user_input(String::from("     "));
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_command_only() {
        let result = parse_user_input(String::from("command"));
        assert_eq!(result, Some((String::from("command"), String::from(""))));
    }

    #[test]
    fn test_parse_command_with_parameter() {
        let result = parse_user_input(String::from("command parameter"));
        assert_eq!(result, Some((String::from("command"), String::from("parameter"))));
    }

    #[test]
    fn test_parse_command_with_multiple_parameters_and_extra_whitespace() {
        let result = parse_user_input(String::from("command      parameter1    parameter2       parameter3   "));
        assert_eq!(result, Some((String::from("command"), String::from("parameter1 parameter2 parameter3"))));
    }

    #[test]
    fn test_parse_command_with_newline() {
        let result = parse_user_input(String::from("command\n"));
        assert_eq!(result, Some((String::from("command"), String::from(""))));
    }

    #[test]
    fn test_parse_command_with_tabs() {
        let result = parse_user_input(String::from("command\tparameter"));
        assert_eq!(result, Some((String::from("command"), String::from("parameter"))));
    }

    #[test]
    fn test_parse_command_with_leading_and_trailing_whitespace() {
        let result = parse_user_input(String::from("   command   "));
        assert_eq!(result, Some((String::from("command"), String::from(""))));
    }
}

fn evaluate_user_input<O: Write, E: Write>(
    parsed_user_input: ParsedUserInput,
    stdout: &mut O,
    stderr: &mut E,
) -> Option<i32> {
    if let Some((command, arguments)) = parsed_user_input {
        match &command[..] {
            "exit" => Some(0),
            "echo" => {
                writeln!(stdout, "{}", arguments).unwrap();
                None
            }
            _ => {
                writeln!(stderr, "{}: command not found", command).unwrap();
                None
            }
        }
    } else {
        None
    }
}

#[cfg(test)]
mod eval_tests {
    use super::*;

    #[test]
    fn test_evaluate_empty_input() {
        let result = evaluate_user_input(
            Some((String::from(""), String::from(""))),
            &mut io::stdout(),
            &mut io::stdout(),
        );
        assert_eq!(result, None);
    }

    #[test]
    fn test_evaluate_whitespace_input() {
        let result = evaluate_user_input(
            Some((String::from("    "), String::from(""))),
            &mut io::stdout(),
            &mut io::stdout(),
        );
        assert_eq!(result, None);
    }

    #[test]
    fn test_evaluate_unknown_command_input() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("xyz"), String::from(""))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, None);
        assert_eq!(stderr, b"xyz: command not found\n".to_vec());
    }

    #[test]
    fn test_evaluate_unknown_command_input_with_args() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("xyz"), String::from("-la"))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, None);
        assert_eq!(stderr, b"xyz: command not found\n".to_vec());
    }

    #[test]
    fn test_evaluate_command_with_args_and_extra_whitespace() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("xyz"), String::from("-la"))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, None);
        assert_eq!(stderr, b"xyz: command not found\n".to_vec());
    }

    #[test]
    fn test_evaluate_exit_command() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("exit"), String::from(""))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, Some(0));
    }

    // New tests for echo command
    #[test]
    fn test_echo_with_single_argument() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("echo"), String::from("hello"))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, None);
        assert_eq!(stdout, b"hello\n".to_vec());
        assert_eq!(stderr, b"".to_vec());
    }

    #[test]
    fn test_echo_with_multiple_arguments() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        let result = evaluate_user_input(
            Some((String::from("echo"), String::from("hello world"))),
            &mut stdout,
            &mut stderr,
        );

        assert_eq!(result, None);
        assert_eq!(stdout, b"hello world\n".to_vec());
        assert_eq!(stderr, b"".to_vec());
    }
}

// fn present_evaluation_result<O: Write, E: Write>(
//     evaluation_result: EvalResult,
//     _: &mut O,
//     stderr: &mut E,
// ) {
//     match evaluation_result {
//         Failure(result) => {
//             writeln!(stderr, "{}", result).unwrap();
//         }
//         _ => {}
//     }
// }

// #[cfg(test)]
// mod present_tests {
//     use super::*;
//     #[test]
//     fn test_present_failure_result() {
//         let mut output = Vec::new();
//         let mut error = Vec::new();
//         present_evaluation_result(Failure("test result".to_string()), &mut output, &mut error);
//
//         assert_eq!(output, b"".to_vec());
//         assert_eq!(error, b"test result\n".to_vec());
//     }
//
//     #[test]
//     fn test_present_none_result() {
//         let mut output = Vec::new();
//         let mut error = Vec::new();
//         present_evaluation_result(EvalResult::NoOp, &mut output, &mut error);
//
//         assert_eq!(output, b"".to_vec());
//         assert_eq!(error, b"".to_vec());
//     }
// }
