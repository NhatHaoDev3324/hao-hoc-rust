pub struct HinhChuNhat {
    chieu_dai: u32,
    chieu_rong: u32,
}

impl HinhChuNhat {
    pub fn new(chieu_dai: u32, chieu_rong: u32) -> Option<Self> {
        if chieu_dai == 0 || chieu_rong == 0 {
            return None;
        }
        Some(Self {
            chieu_dai,
            chieu_rong,
        })
    }

    pub fn ten_hinh(&self) -> &'static str {
        if self.chieu_dai == self.chieu_rong {
            "hình vuông"
        } else {
            "hình chữ nhật"
        }
    }

    pub fn dien_tich(&self) -> u64 {
        u64::from(self.chieu_dai) * u64::from(self.chieu_rong)
    }

    pub fn chu_vi(&self) -> u64 {
        2 * (u64::from(self.chieu_dai) + u64::from(self.chieu_rong))
    }
}

#[cfg(test)]
mod tests {
    use super::HinhChuNhat;

    #[test]
    fn canh_bang_nhau_la_hinh_vuong() {
        let hinh = HinhChuNhat::new(5, 5).unwrap();
        assert_eq!(hinh.ten_hinh(), "hình vuông");
        assert_eq!(hinh.dien_tich(), 25);
        assert_eq!(hinh.chu_vi(), 20);
    }

    #[test]
    fn khong_chap_nhan_canh_bang_khong() {
        assert!(HinhChuNhat::new(0, 5).is_none());
        assert!(HinhChuNhat::new(5, 0).is_none());
    }

    #[test]
    fn kich_thuoc_lon_nhat_khong_tran_so() {
        let hinh = HinhChuNhat::new(u32::MAX, u32::MAX).unwrap();
        assert_eq!(hinh.dien_tich(), 18_446_744_065_119_617_025);
        assert_eq!(hinh.chu_vi(), 17_179_869_180);
    }
}
