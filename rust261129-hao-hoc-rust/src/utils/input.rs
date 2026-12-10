use std::io;
use std::io::Write;

pub fn get_input(prompt: &str) -> Result<String, String> {
    let mut user_input = String::new();

    print!("{}", prompt);
    io::stdout().flush().map_err(|err| err.to_string())?;

    io::stdin().read_line(&mut user_input).map_err(|err| err.to_string())?;

    Ok(user_input.trim().to_string())
}
