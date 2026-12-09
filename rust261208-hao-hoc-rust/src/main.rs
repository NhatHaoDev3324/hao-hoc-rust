mod cli;
mod func;
mod students;

use std::{
    io::{self, ErrorKind},
    process::ExitCode,
};

fn main() -> ExitCode {
    match cli::run(io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => {
            println!("\nĐã thoát chương trình.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Lỗi nhập/xuất: {error}");
            ExitCode::FAILURE
        }
    }
}
