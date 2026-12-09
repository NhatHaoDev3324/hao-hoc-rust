use std::io::{self, BufRead, Write};

use crate::{cli::input::Console, students::manager::Manager};

use super::select_student;

pub(crate) fn delete(
    console: &mut Console<impl BufRead, impl Write>,
    manager: &mut Manager,
) -> io::Result<()> {
    let Some(entry) = select_student(console, manager)? else {
        return Ok(());
    };
    let id = entry.student().id;
    let confirmed = console.ask(
        "Xác nhận xóa? (y/n): ",
        "Vui lòng nhập y hoặc n.",
        |input| match input {
            "y" | "Y" => Some(true),
            "n" | "N" => Some(false),
            _ => None,
        },
    )?;
    if confirmed {
        entry.remove();
        writeln!(console.output, "Đã xóa sinh viên có ID {id}.")
    } else {
        writeln!(console.output, "Đã hủy xóa sinh viên.")
    }
}
