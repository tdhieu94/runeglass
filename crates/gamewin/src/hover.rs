//! Khi nào bảng kiểm giá lấy focus và trả focus. Chỉ là phép tính trên vị trí con trỏ, không gọi
//! Windows, nên kiểm được ở mọi máy. Không có bước nào đóng bảng: chỉ người chơi tự đóng.

use crate::Rect;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Stay,
    /// Con trỏ vừa đi vào bảng: đưa bảng lên trước.
    Enter,
    /// Con trỏ vừa rời bảng: trả focus cho game, bảng vẫn mở.
    Leave,
}

#[derive(Debug, Clone)]
pub struct Hover {
    from: (i32, i32),
    /// Phải đi xa hơn chừng này (pixel) mới tính là chủ động đưa chuột vào bảng.
    still: f64,
    moved: bool,
    inside: bool,
}

impl Hover {
    pub fn new(from: (i32, i32), still: f64) -> Self {
        Self {
            from,
            still,
            moved: false,
            inside: false,
        }
    }

    pub fn step(&mut self, (x, y): (i32, i32), panel: Option<Rect>) -> Step {
        let far = ((x - self.from.0) as f64).hypot((y - self.from.1) as f64);
        self.moved |= far > self.still;
        let within =
            panel.is_some_and(|r| x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height);
        let inside = within && (self.moved || self.inside);
        if inside == self.inside {
            return Step::Stay;
        }
        self.inside = inside;
        if inside {
            Step::Enter
        } else {
            Step::Leave
        }
    }
}

/// Dời bảng sang bên cạnh con trỏ nếu nó che chỗ con trỏ. Trả về cạnh trái mới.
pub fn beside_cursor(x: i32, width: i32, cursor: i32, gap: i32, area: Rect) -> i32 {
    if cursor < x || cursor >= x + width {
        return x;
    }
    let (left, right) = (cursor - gap - width, cursor + gap);
    if left >= area.x {
        left
    } else if right + width <= area.x + area.width {
        right
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL: Option<Rect> = Some(Rect {
        x: 666,
        y: 0,
        width: 460,
        height: 1080,
    });

    #[test]
    fn focus_follows_the_mouse() {
        let mut h = Hover::new((499, 484), 10.0);
        assert_eq!(h.step((600, 500), PANEL), Step::Stay);
        assert_eq!(h.step((700, 500), PANEL), Step::Enter);
        assert_eq!(h.step((720, 500), PANEL), Step::Stay);
        assert_eq!(h.step((600, 500), PANEL), Step::Leave);
        assert_eq!(h.step((700, 500), PANEL), Step::Enter);
        // Bảng hiện ngay dưới con trỏ, chuột chỉ rung nhẹ: không giành focus của game.
        let mut h = Hover::new((700, 500), 10.0);
        assert_eq!(h.step((703, 502), PANEL), Step::Stay);
    }

    #[test]
    fn the_panel_does_not_cover_the_cursor() {
        let game = Rect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert_eq!(beside_cursor(800, 460, 1500, 20, game), 800);
        assert_eq!(beside_cursor(800, 460, 1000, 20, game), 520);
        assert_eq!(beside_cursor(0, 460, 300, 20, game), 320);
        let small = Rect { width: 700, ..game };
        assert_eq!(beside_cursor(200, 460, 400, 20, small), 200);
    }
}
