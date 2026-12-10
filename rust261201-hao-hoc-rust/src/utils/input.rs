use std::io::{self, Write};

pub fn get_input(prompt: &str) -> io::Result<String> {
    let mut stdout = io::stdout().lock();
    write!(stdout, "{prompt}")?;
    stdout.flush()?;

    let mut user_input = String::new();
    if io::stdin().read_line(&mut user_input)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Không nhận được dữ liệu đầu vào",
        ));
    }

    user_input.truncate(user_input.trim_end().len());
    let leading_whitespace = user_input.len() - user_input.trim_start().len();
    user_input.drain(..leading_whitespace);

    Ok(user_input)
}
