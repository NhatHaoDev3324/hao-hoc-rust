use std::io::{self, BufRead, Write};

use crate::{cli::input::Console, students::manager::Manager};

use super::read_details;

pub(crate) fn add(
    console: &mut Console<impl BufRead, impl Write>,
    manager: &mut Manager,
) -> io::Result<()> {
    let details = read_details(console)?;
    match manager.add(details) {
        Some(id) => writeln!(console.output, "Đã thêm sinh viên với ID {id}."),
        None => writeln!(console.output, "Không thể thêm sinh viên: đã hết ID."),
    }
}
