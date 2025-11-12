use std::collections::HashMap;
use std::io::Write;
use std::sync::LazyLock;
use anyhow::Result;

static INTRINSIC_MAP: LazyLock<IntrinsicMap> = LazyLock::new(|| {
    let mut map: IntrinsicMap = HashMap::new();

    map.insert("echo".to_string(), Intrinsics::handle_echo);
    map.insert("exit".to_string(), Intrinsics::handle_exit);
    map.insert("type".to_string(), Intrinsics::handle_type);

    map
});

type IntrinsicFn = fn(arguments: Vec<String>, output: &mut dyn Write, _errput: &mut dyn Write) -> Result<Option<i32>>;
pub type IntrinsicMap = HashMap<String, IntrinsicFn>;

pub struct Intrinsics;

impl Intrinsics {
    pub fn get(name: &str) -> Option<&IntrinsicFn> {
        INTRINSIC_MAP.get(name)
    }

    fn handle_exit(_arguments: Vec<String>, _output: &mut dyn Write, _errput: &mut dyn Write) -> Result<Option<i32>> {
        Ok(Some(0))
    }
    fn handle_echo(arguments: Vec<String>, output: &mut dyn Write, _errput: &mut dyn Write) -> Result<Option<i32>> {
        writeln!(output, "{}", arguments.join(" "))?;

        Ok(None)
    }

    fn handle_type(arguments: Vec<String>, output: &mut dyn Write, _errput: &mut dyn Write) -> Result<Option<i32>> {
        for argument in &arguments {
            let f = INTRINSIC_MAP.get(argument);
            if f.is_some() {
                writeln!(output, "{} is a shell builtin", argument)?;
            } else {
                writeln!(output, "{} not found", argument)?;
            }
        };

        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    #[test]
    fn test_get_existing_intrinsic() {
        let intrinsic = Intrinsics::get("echo");
        assert!(intrinsic.is_some());

        let intrinsic = Intrinsics::get("exit");
        assert!(intrinsic.is_some());

        let intrinsic = Intrinsics::get("type");
        assert!(intrinsic.is_some());
    }

    #[test]
    fn test_get_nonexistent_intrinsic() {
        let intrinsic = Intrinsics::get("nonexistent");
        assert!(intrinsic.is_none());
    }

    #[test]
    fn test_handle_echo_single_argument() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = vec!["hello".to_string()];
        let result = Intrinsics::handle_echo(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"hello\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_echo_multiple_arguments() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = vec!["hello".to_string(), "world".to_string()];
        let result = Intrinsics::handle_echo(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"hello world\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_echo_empty_arguments() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = Vec::new();
        let result = Intrinsics::handle_echo(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_exit() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = Vec::new();
        let result = Intrinsics::handle_exit(args, &mut output, &mut error)?;

        assert_eq!(result, Some(0));
        assert_eq!(output, b"".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_type_existing_command() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = vec!["echo".to_string()];
        let result = Intrinsics::handle_type(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"echo is a shell builtin\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_type_nonexistent_command() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = vec!["nonexistent".to_string()];
        let result = Intrinsics::handle_type(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"nonexistent not found\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_type_multiple_commands() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = vec!["echo".to_string(), "nonexistent".to_string(), "exit".to_string()];
        let result = Intrinsics::handle_type(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"echo is a shell builtin\nnonexistent not found\nexit is a shell builtin\n".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }

    #[test]
    fn test_handle_type_no_arguments() -> Result<()> {
        let mut output = Vec::new();
        let mut error = Vec::new();

        let args = Vec::new();
        let result = Intrinsics::handle_type(args, &mut output, &mut error)?;

        assert_eq!(result, None);
        assert_eq!(output, b"".to_vec());
        assert_eq!(error, b"".to_vec());

        Ok(())
    }
}
