use super::models::{ChuNhat, HinhVuong};
pub fn chu_vi_hinh_vuong(kich_thuoc: &HinhVuong) -> u32 {
    kich_thuoc.canh * 4
}

pub fn chu_vi_hinh_chu_nhat(kich_thuoc: &ChuNhat) -> u32 {
    (kich_thuoc.canh_dai + kich_thuoc.canh_rong) * 2
}