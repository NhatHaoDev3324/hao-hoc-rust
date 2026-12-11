pub struct PhanTu {
    pub x: u32,
    pub y: u32
}

impl PhanTu {
    pub fn plus(&self) -> u32 {
        self.x + self.y
    }

    pub fn minus(&self) -> u32 {
        self.x - self.y
    }

    pub fn multiply(&self) -> u32 {
        self.x * self.y
    }

    pub fn divide(&self) -> u32 {
        self.x / self.y
    }
}