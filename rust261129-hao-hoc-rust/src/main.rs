mod utils;

fn main() -> Result<(), String> {
    println!("=== TÍNH ĐIỂM TRUNG BÌNH ===");
    println!("Nhập điểm nguyên từ 0 đến 10 cho mỗi môn.");

    // let tạo biến; dấu ? trả lỗi ra ngoài nếu việc nhập thất bại.
    let ten = utils::get_input("Tên của bạn: ")?;

    // Vec là danh sách có thể thêm phần tử; mut cho phép thay đổi biến.
    let mut danh_sach_diem = Vec::new();

    // for lần lượt lấy từng tên môn trong mảng.
    for mon in ["Toán", "Văn", "Anh"] {
        let du_lieu = utils::get_input(&format!("Điểm môn {mon}: "))?;

        // parse chuyển chuỗi thành i32 (số nguyên có dấu 32 bit).
        // match xử lý cả trường hợp hợp lệ lẫn nhập sai.
        let diem = match du_lieu.parse::<i32>() {
            Ok(so) if (0..=10).contains(&so) => so,
            _ => return Err(format!("Điểm môn {mon} phải là số nguyên từ 0 đến 10.")),
        };

        danh_sach_diem.push(diem);
    }

    // & cho hàm sum mượn danh sách, không chuyển quyền sở hữu.
    let tong = utils::sum(&danh_sach_diem);

    // Chuyển sang f64 để phép chia giữ được phần thập phân.
    let trung_binh = f64::from(tong) / danh_sach_diem.len() as f64;

    // if là biểu thức: kết quả của nhánh được gán cho xep_loai.
    let xep_loai = if trung_binh >= 8.0 {
        "Giỏi"
    } else if trung_binh >= 6.5 {
        "Khá"
    } else if trung_binh >= 5.0 {
        "Trung bình"
    } else {
        "Cần cố gắng"
    };

    println!("\nKết quả của {ten}:");
    println!("Các điểm: {danh_sach_diem:?}"); // :? in danh sách để xem.
    println!("Điểm trung bình: {trung_binh:.2}"); // .2 giữ 2 chữ số thập phân.
    println!("Xếp loại minh họa: {xep_loai}");

    Ok(())
}
