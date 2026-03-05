use crate::{busy, sleep};

pub enum Function {
    Busy,
    Sleep,
    UnKnown,
}

pub struct App {
    function: Function,
}

impl App {
    pub fn new(function: Function) -> Self {
        App { function }
    }

    pub fn run(&self) {
        match self.function {
            Function::Busy => busy::run(),
            Function::Sleep => sleep::run(),
            Function::UnKnown => {
                eprintln!("invalid argments!");
                eprintln!("help: cargo run -f <busy or sleep>");
            }
        }
    }
}
