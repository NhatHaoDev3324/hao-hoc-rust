pub(crate) mod add;
pub(crate) mod delete;
pub(crate) mod search;
pub(crate) mod update;
pub(crate) mod view;

use std::io::{self, BufRead, Write};

use crate::{
    cli::input::Console,
    students::{
        manager::{Manager, StudentEntry},
        model::{Gender, Score, StudentDetails},
    },
};

pub(crate) const INVALID_CHOICE: &str = "Lựa chọn không hợp lệ.";
const NOT_FOUND: &str = "Không tìm thấy sinh viên.";

fn read_name(console: &mut Console<impl BufRead, impl Write>, prompt: &str) -> io::Result<String> {
    console.ask(prompt, "Tên không được để trống.", |input| {
        (!input.is_empty()).then(|| input.to_owned())
    })
}

fn read_details(console: &mut Console<impl BufRead, impl Write>) -> io::Result<StudentDetails> {
    let name = read_name(console, "Họ và tên: ")?;
    let age = console.ask(
        "Tuổi: ",
        "Tuổi phải là số nguyên từ 1 đến 255.",
        |input| input.parse::<u8>().ok().filter(|&age| age > 0),
    )?;
    let gender = console.ask(
        "Giới tính [1] Male, [2] Female: ",
        "Giới tính không hợp lệ.",
        |input| match input {
            "1" => Some(Gender::Male),
            "2" => Some(Gender::Female),
            _ if input.eq_ignore_ascii_case("male") => Some(Gender::Male),
            _ if input.eq_ignore_ascii_case("female") => Some(Gender::Female),
            _ => None,
        },
    )?;
    let score = console.ask(
        "Điểm trung bình (0–10): ",
        "Điểm phải là số từ 0 đến 10.",
        |input| input.parse().ok().and_then(Score::new),
    )?;
    Ok(StudentDetails {
        name,
        age,
        gender,
        score,
    })
}

fn read_id(console: &mut Console<impl BufRead, impl Write>) -> io::Result<u64> {
    console.ask(
        "ID sinh viên: ",
        "ID phải là số nguyên dương.",
        |input| input.parse::<u64>().ok().filter(|&id| id > 0),
    )
}

fn select_student<'a>(
    console: &mut Console<impl BufRead, impl Write>,
    manager: &'a mut Manager,
) -> io::Result<Option<StudentEntry<'a>>> {
    let id = read_id(console)?;
    let entry = manager.entry(id);
    if let Some(entry) = &entry {
        view::write_student(&mut console.output, entry.student())?;
    } else {
        writeln!(console.output, "{NOT_FOUND}")?;
    }
    Ok(entry)
}
