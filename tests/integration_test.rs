use std::process::{Command, Stdio};
use std::io::{Write, BufRead, BufReader};

#[test]
fn test_shell_basic_interaction() {
    let mut process = Command::new("./target/debug/codecrafters-shell".to_string())
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start shell process");

    let mut stdin = process.stdin.take().expect("Failed to open stdin");
    let stderr = process.stderr.take().expect("Failed to open stderr");

    // Write a command to the shell
    stdin.write_all(b"unknown_command\n").expect("Failed to write to stdin");

    // Read the error message
    let mut stderr_reader = BufReader::new(stderr);
    let mut stderr_output = String::new();
    
    stderr_reader.read_line(&mut stderr_output).expect("Failed to read error message");
    assert_eq!(stderr_output, "unknown_command: command not found\n".to_string());

    // Clean up
    drop(stdin);
    process.kill().expect("Failed to kill process");
}