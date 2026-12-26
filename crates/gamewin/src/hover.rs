//! Khi nào bảng kiểm giá lấy focus, trả focus và tự đóng. Chỉ là phép tính trên vị trí con trỏ và
//! nút chuột trái, không gọi Windows, nên kiểm được ở mọi máy.

use crate::Rect;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Stay,
    /// Con trỏ vừa đi vào bảng: đưa bảng lên trước.
    Enter,
    /// Con trỏ vừa rời bảng: trả focus cho game, bảng vẫn mở.
    Leave,
    /// Người chơi bấm chuột trái ra ngoài bảng.
    ClickOutside,
}

#[derive(Debug, Clone)]
pub struct Hover {
    from: (i32, i32),
    /// Phải đi xa hơn chừng này (pixel) mới tính là chủ động đưa chuột vào bảng.
    still: f64,
    moved: bool,
    inside: bool,
    button: bool,
}

impl Hover {
    /// `button`: nút trái đang được giữ sẵn lúc bảng hiện, lần giữ đó không tính là bấm.
    pub fn new(from: (i32, i32), still: f64, button: bool) -> Self {
        Self {
            from,
            still,
            moved: false,
            inside: false,
            button,
        }
    }

    pub fn step(&mut self, (x, y): (i32, i32), panel: Option<Rect>, button: bool) -> Step {
        let far = ((x - self.from.0) as f64).hypot((y - self.from.1) as f64);
        self.moved |= far > self.still;
        let within =
            panel.is_some_and(|r| x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height);
        let pressed = button && !self.button;
        self.button = button;
        if pressed && !within {
            return Step::ClickOutside;
        }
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
    fn moving_the_mouse_never_closes_the_panel() {
        // Đường chuột thật trong log ngày 2026-12-26: bản cũ đóng bảng ở điểm cuối.
        for path in [
            [(499, 484), (700, 500), (572, 526)],
            [(496, 484), (498, 560), (501, 614)],
            [(504, 513), (430, 540), (359, 565)],
            [(502, 495), (900, 800), (1210, 1079)],
        ] {
            let mut h = Hover::new(path[0], 10.0, false);
            for at in path {
                assert_ne!(h.step(at, PANEL, false), Step::ClickOutside);
            }
        }
    }

    #[test]
    fn focus_follows_the_mouse() {
        let mut h = Hover::new((499, 484), 10.0, false);
        assert_eq!(h.step((600, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((700, 500), PANEL, false), Step::Enter);
        assert_eq!(h.step((720, 500), PANEL, true), Step::Stay);
        assert_eq!(h.step((720, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((600, 500), PANEL, false), Step::Leave);
        assert_eq!(h.step((700, 500), PANEL, false), Step::Enter);
        // Bảng hiện ngay dưới con trỏ, chuột chỉ rung nhẹ: không giành focus của game.
        let mut h = Hover::new((700, 500), 10.0, false);
        assert_eq!(h.step((703, 502), PANEL, false), Step::Stay);
    }

    #[test]
    fn a_new_click_outside_closes_it() {
        let mut h = Hover::new((499, 484), 10.0, true);
        // Nút đang giữ sẵn, hoặc bấm trong bảng rồi kéo ra ngoài: không tính.
        assert_eq!(h.step((499, 484), PANEL, true), Step::Stay);
        assert_eq!(h.step((499, 484), PANEL, false), Step::Stay);
        assert_eq!(h.step((700, 500), PANEL, true), Step::Enter);
        assert_eq!(h.step((600, 500), PANEL, true), Step::Leave);
        assert_eq!(h.step((600, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((600, 500), PANEL, true), Step::ClickOutside);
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
