mod utils;

use crate::utils::hinh_chu_nhat::HinhChuNhat;

fn main() {
    let hinh = HinhChuNhat::new(12, 13).expect("Hai cạnh phải lớn hơn 0");
    println!("Đây là {}.", hinh.ten_hinh());
    println!("Diện tích: {}", hinh.dien_tich());
    println!("Chu vi: {}", hinh.chu_vi());
}
