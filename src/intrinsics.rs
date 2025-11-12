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
