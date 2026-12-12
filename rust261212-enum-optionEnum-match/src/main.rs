use std::cmp::Ordering;
use std::io::{self, Write};

fn main() {
    let number = 10.cmp(&input("Enter number: ").parse::<i32>().unwrap_or(0));
    match number {
        Ordering::Less => println!("Nhỏ hơn"),
        Ordering::Equal => println!("Bằng nhau"),
        Ordering::Greater => println!("Lớn hơn"),
    }
}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut user_input = String::new();
    std::io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    user_input.trim().to_string()
}
