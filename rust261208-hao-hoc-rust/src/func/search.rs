use std::io::{self, BufRead, Write};

use crate::{cli::input::Console, students::manager::Manager};

use super::{INVALID_CHOICE, NOT_FOUND, read_id, read_name, view::display_students};

pub(crate) fn search(
    console: &mut Console<impl BufRead, impl Write>,
    manager: &Manager,
) -> io::Result<()> {
    writeln!(console.output, "[1] Tìm theo ID\n[2] Tìm theo tên")?;
    let by_id = console.ask("Chọn cách tìm: ", INVALID_CHOICE, |input| match input {
        "1" => Some(true),
        "2" => Some(false),
        _ => None,
    })?;
    if by_id {
        let id = read_id(console)?;
        display_students(&mut console.output, manager.find_by_id(id), NOT_FOUND)
    } else {
        let name = read_name(console, "Tên cần tìm: ")?;
        display_students(&mut console.output, manager.find_by_name(&name), NOT_FOUND)
    }
}
