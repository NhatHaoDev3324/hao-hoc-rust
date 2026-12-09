use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_cli(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rust261208-hao-hoc-rust"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("CLI binary should start");

    child
        .stdin
        .take()
        .expect("stdin should be piped")
        .write_all(input.as_bytes())
        .expect("input should be delivered");
    child.wait_with_output().expect("CLI should exit")
}

fn stdout(output: &Output) -> &str {
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::str::from_utf8(&output.stdout).expect("CLI output should be UTF-8")
}

#[test]
fn empty_list_and_statistics_report_empty_state() {
    let output = run_cli("2\n6\n4\n99\n5\n99\n0\n");
    let text = stdout(&output);
    assert!(text.contains("Danh sách sinh viên trống."));
    assert!(text.contains("Tổng số sinh viên: 0"));
    assert!(text.contains("Nam: 0 | Nữ: 0"));
    assert!(!text.contains("Điểm trung bình:"));
    assert_eq!(text.matches("Không tìm thấy sinh viên.").count(), 2);
    assert!(text.contains("Đã thoát chương trình."));
}

#[test]
fn invalid_menu_and_fields_retry_then_crud_and_statistics_work() {
    let input = concat!(
        "9\n", // invalid menu choice
        "1\n",
        "   \nAn\n",    // reject blank name
        "0\n256\n20\n", // reject ages outside the range
        "x\n1\n",       // reject gender, then Male
        "11\nNaN\n8\n", // reject invalid scores
        "1\nBình\n21\n2\n6\n",
        "4\n1\nAn Mới\n22\n2\n9\n", // update preserves ID
        "2\n",
        "5\n1\nmaybe\nn\n",   // invalid confirmation, then canceled deletion
        "5\n2\ny\n",          // confirmed deletion
        "1\nChi\n19\n2\n7\n", // deleted ID must not be reused
        "6\n0\n",
    );
    let output = run_cli(input);
    let text = stdout(&output);

    for expected in [
        "Lựa chọn không hợp lệ",
        "Tên không được để trống",
        "Tuổi phải là số nguyên từ 1 đến 255",
        "Giới tính không hợp lệ",
        "Điểm phải là số từ 0 đến 10",
        "Đã thêm sinh viên với ID 1.",
        "Đã thêm sinh viên với ID 2.",
        "Đã cập nhật sinh viên có ID 1.",
        "ID: 1 | Tên: An Mới | Tuổi: 22 | Giới tính: Female | Điểm: 9 | Học lực: Xuất sắc",
        "Vui lòng nhập y hoặc n.",
        "Đã hủy xóa sinh viên.",
        "Đã xóa sinh viên có ID 2.",
        "Đã thêm sinh viên với ID 3.",
        "Tổng số sinh viên: 2",
        "Nam: 0 | Nữ: 2",
        "Điểm trung bình: 8.00",
        "Điểm cao nhất:\nID: 1 | Tên: An Mới",
        "Điểm thấp nhất:\nID: 3 | Tên: Chi",
        "Xuất sắc: 1",
        "Giỏi: 0",
        "Khá: 1",
        "Trung bình: 0",
        "Yếu: 0",
    ] {
        assert!(
            text.contains(expected),
            "missing {expected:?} from output:\n{text}"
        );
    }
}

#[test]
fn searches_by_id_and_unicode_name_substring() {
    let input = concat!(
        "1\nNguyễn Ánh\n20\nFemale\n8\n",
        "1\nTrần Ánh\n21\n2\n7\n",
        "1\nHà\n22\nMale\n6\n",
        "3\n2\nÁNH\n",
        "3\n1\n3\n",
        "3\n2\nkhông-có\n",
        "3\n1\n99\n0\n",
    );
    let output = run_cli(input);
    let text = stdout(&output);
    assert!(text.contains("ID: 1 | Tên: Nguyễn Ánh"));
    assert!(text.contains("ID: 2 | Tên: Trần Ánh"));
    assert!(text.contains("ID: 3 | Tên: Hà"));
    assert_eq!(text.matches("Không tìm thấy sinh viên.").count(), 2);
}

#[test]
fn eof_during_add_prompt_exits_without_adding_a_record() {
    let output = run_cli("1\nAn\n");
    let text = stdout(&output);
    assert!(!text.contains("Đã thêm sinh viên"));
    assert!(!text.contains("ID: 1 |"));
    assert!(text.contains("Đã thoát chương trình."));
}

#[test]
fn invalid_id_is_reported_and_gender_labels_are_exact() {
    let input = "3\n1\nabc\n0\n-1\n99\n1\nA\n1\n1\n0\n1\nB\n2\n2\n10\n2\n0\n";
    let output = run_cli(input);
    let text = stdout(&output);
    assert_eq!(text.matches("ID phải là số nguyên dương").count(), 3);
    assert!(text.contains("Không tìm thấy sinh viên."));
    assert!(text.contains("ID: 1 | Tên: A | Tuổi: 1 | Giới tính: Male"));
    assert!(text.contains("ID: 2 | Tên: B | Tuổi: 2 | Giới tính: Female"));
}
