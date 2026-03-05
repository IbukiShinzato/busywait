use crate::app::{App, Function};

pub fn parse(args: Vec<String>) -> App {
    let function = args
        .iter()
        .as_slice()
        .windows(2)
        .find(|&window| window[0] == "-f")
        .map(|window| window[1].as_str())
        .unwrap_or("unknown");

    let function = match function {
        "busy" => Function::Busy,
        "sleep" => Function::Sleep,
        _ => Function::UnKnown,
    };

    App::new(function)
}
