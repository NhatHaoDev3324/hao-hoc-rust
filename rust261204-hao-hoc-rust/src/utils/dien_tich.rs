use super::models::{ChuNhat, HinhVuong};

pub fn dien_tich_hinh_vuong(kich_thuoc: &HinhVuong) -> u32 {
    kich_thuoc.canh * kich_thuoc.canh
}

pub fn dien_tich_hinh_chu_nhat(kich_thuoc: &ChuNhat) -> u32 {
    kich_thuoc.canh_dai * kich_thuoc.canh_rong
}