use busywait::parse::parse;
use std::env;

fn main() {
    let args: Vec<String> = env::args().into_iter().skip(1).collect();
    if args.len() % 2 != 0 {
        eprintln!("invalid arguments!");
        return;
    }

    let app = parse(args);
    app.run();
}
