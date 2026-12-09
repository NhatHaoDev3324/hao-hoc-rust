use std::io::{self, Write};

use crate::students::{
    manager::Stats,
    model::{AcademicRank, Student},
};

pub(crate) const EMPTY: &str = "Danh sách sinh viên trống.";

pub(crate) fn display_students<'a>(
    output: &mut impl Write,
    students: impl IntoIterator<Item = &'a Student>,
    empty_message: &str,
) -> io::Result<()> {
    let mut found = false;
    for student in students {
        write_student(output, student)?;
        found = true;
    }
    if !found {
        writeln!(output, "{empty_message}")?;
    }
    Ok(())
}

pub(super) fn write_student(output: &mut impl Write, student: &Student) -> io::Result<()> {
    let details = &student.details;
    writeln!(
        output,
        "ID: {} | Tên: {} | Tuổi: {} | Giới tính: {} | Điểm: {} | Học lực: {}",
        student.id,
        details.name,
        details.age,
        details.gender,
        details.score.value(),
        details.score.rank()
    )
}

pub(crate) fn statistics(output: &mut impl Write, stats: Option<Stats<'_>>) -> io::Result<()> {
    if let Some(stats) = &stats {
        writeln!(output, "Tổng số sinh viên: {}", stats.total)?;
        writeln!(
            output,
            "Nam: {} | Nữ: {}",
            stats.male_count, stats.female_count
        )?;
        writeln!(output, "Điểm trung bình: {:.2}", stats.average_score)?;
        writeln!(output, "Điểm cao nhất:")?;
        write_student(output, stats.highest)?;
        writeln!(output, "Điểm thấp nhất:")?;
        write_student(output, stats.lowest)?;
    } else {
        writeln!(output, "{EMPTY}\nTổng số sinh viên: 0\nNam: 0 | Nữ: 0")?;
    }
    writeln!(output, "Số lượng theo học lực:")?;
    for rank in AcademicRank::ALL {
        let count = stats.as_ref().map_or(0, |stats| stats.rank_count(rank));
        writeln!(output, "{rank}: {count}")?;
    }
    Ok(())
}
