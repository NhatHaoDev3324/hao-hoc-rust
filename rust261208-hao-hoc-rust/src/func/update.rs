use std::io::{self, BufRead, Write};

use crate::{cli::input::Console, students::manager::Manager};

use super::{read_details, select_student};

pub(crate) fn update(
    console: &mut Console<impl BufRead, impl Write>,
    manager: &mut Manager,
) -> io::Result<()> {
    let Some(entry) = select_student(console, manager)? else {
        return Ok(());
    };
    let id = entry.student().id;
    writeln!(console.output, "Nhập thông tin mới:")?;
    entry.update(read_details(console)?);
    writeln!(console.output, "Đã cập nhật sinh viên có ID {id}.")
}
