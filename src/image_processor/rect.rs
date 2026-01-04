/// 矩形区域定义，用于高效区域操作
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// 创建新的矩形区域
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }

    /// 检查点是否在矩形内
    pub fn contains(&self, point: (u32, u32)) -> bool {
        point.0 >= self.x && point.0 < self.x + self.width &&
        point.1 >= self.y && point.1 < self.y + self.height
    }

    /// 获取矩形边界
    pub fn bounds(&self) -> (u32, u32, u32, u32) {
        (self.x, self.y, self.x + self.width - 1, self.y + self.height - 1)
    }

    /// 与另一个矩形求交集
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);

        if x2 > x1 && y2 > y1 {
            Some(Rect::new(x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }
}
