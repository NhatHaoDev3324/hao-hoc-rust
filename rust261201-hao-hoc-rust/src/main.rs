mod utils;

use std::process::ExitCode;

use utils::input::get_input;

fn main() -> ExitCode {
    println!("bot: What is your name?");

    let name = match get_input("me: ") {
        Ok(value) => value,
        Err(error) => {
            eprintln!("system: Lỗi: {error}");
            return ExitCode::FAILURE;
        }
    };

    println!("bot: Xin chào {name}");
    ExitCode::SUCCESS
}
