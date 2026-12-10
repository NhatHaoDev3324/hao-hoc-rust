mod utils;

use utils::models::{HinhVuong, ChuNhat};
use utils::dien_tich::*;
use utils::chu_vi::*;

fn main() {
    let hinh_vuong = HinhVuong {
        canh: 5,
    };

    let hinh_chu_nhat = ChuNhat {
        canh_dai: 3,
        canh_rong: 4,
    };

    let dien_tich_vuong = dien_tich_hinh_vuong(&hinh_vuong);
    let chu_vi_vuong = chu_vi_hinh_vuong(&hinh_vuong);

    let dien_tich_chu_nhat = dien_tich_hinh_chu_nhat(&hinh_chu_nhat);
    let chu_vi_chu_nhat = chu_vi_hinh_chu_nhat(&hinh_chu_nhat);

    println!("Diện tích hình vuông: {}", dien_tich_vuong);
    println!("Chu vi hình vuông: {}", chu_vi_vuong);

    println!("Diện tích hình chữ nhật: {}", dien_tich_chu_nhat);
    println!("Chu vi hình chữ nhật: {}", chu_vi_chu_nhat);
}