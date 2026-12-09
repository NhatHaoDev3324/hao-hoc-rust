pub(crate) mod input;

use std::io::{self, BufRead, Write};

use crate::{
    func::{
        INVALID_CHOICE,
        add::add,
        delete::delete,
        search::search,
        update::update,
        view::{EMPTY, display_students, statistics},
    },
    students::manager::Manager,
};

use self::input::Console;

const MENU: &str = "\nSTUDENT MANAGER\n\
    [1] Thêm sinh viên\n\
    [2] Danh sách sinh viên\n\
    [3] Tìm kiếm sinh viên\n\
    [4] Cập nhật sinh viên\n\
    [5] Xóa sinh viên\n\
    [6] Thống kê sinh viên\n\
    [0] Thoát chương trình";

pub(crate) fn run(input: impl BufRead, output: impl Write) -> io::Result<()> {
    let mut console = Console::new(input, output);
    let mut manager = Manager::default();

    loop {
        writeln!(console.output, "{MENU}")?;
        match console.read("Chọn chức năng: ")? {
            "1" => add(&mut console, &mut manager)?,
            "2" => display_students(&mut console.output, manager.students(), EMPTY)?,
            "3" => search(&mut console, &manager)?,
            "4" => update(&mut console, &mut manager)?,
            "5" => delete(&mut console, &mut manager)?,
            "6" => statistics(&mut console.output, manager.stats())?,
            "0" => return writeln!(console.output, "Đã thoát chương trình."),
            _ => writeln!(console.output, "{INVALID_CHOICE}")?,
        }
    }
}
