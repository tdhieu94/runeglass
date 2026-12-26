//! Khi nào bảng kiểm giá lấy focus, trả focus và tự đóng. Chỉ là phép tính trên vị trí con trỏ,
//! không gọi Windows, nên kiểm được ở mọi máy.

use crate::Rect;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Stay,
    /// Con trỏ vừa đi vào bảng: đưa bảng lên trước.
    Enter,
    /// Con trỏ đã rời bảng sau khi vào.
    Leave,
    /// Chưa vào bảng mà con trỏ đã rời xa chỗ bấm phím.
    Away,
}

#[derive(Debug, Clone)]
pub struct Hover {
    from: (i32, i32),
    /// Đi xa hơn chừng này (pixel) thì coi là bỏ qua bảng.
    away: f64,
    moved: bool,
    entered: bool,
    /// Khoảng cách ngang tới bảng: lúc đầu và gần nhất từng đạt.
    gap: Option<(i32, i32)>,
}

impl Hover {
    pub fn new(from: (i32, i32), away: f64) -> Self {
        Self {
            from,
            away,
            moved: false,
            entered: false,
            gap: None,
        }
    }

    pub fn step(&mut self, (x, y): (i32, i32), panel: Option<Rect>, ctrl: bool) -> Step {
        let far = ((x - self.from.0) as f64).hypot((y - self.from.1) as f64);
        // Rung tay hoặc bảng hiện ngay dưới con trỏ không tính là đã đi vào bảng.
        self.moved |= far > self.away / 4.0;
        let within = |edge: i32| {
            panel.is_some_and(|r| {
                x >= r.x - edge
                    && y >= r.y - edge
                    && x < r.x + r.width + edge
                    && y < r.y + r.height + edge
            })
        };
        if self.entered {
            // Chừa một mép quanh bảng để con trỏ nằm sát cạnh không làm bảng đóng.
            if within((self.away / 2.0) as i32) {
                return Step::Stay;
            }
            self.entered = false;
            return Step::Leave;
        }
        if within(0) {
            if !self.moved {
                return Step::Stay;
            }
            self.entered = true;
            return Step::Enter;
        }
        // Đang đi về phía bảng thì chờ, không bắt giữ Ctrl.
        let off = match panel {
            Some(r) => {
                let gap = (r.x - x).max(x - (r.x + r.width)).max(0);
                let (start, best) = self.gap.unwrap_or((gap, gap));
                let best = best.min(gap);
                self.gap = Some((start, best));
                let drift = (y - self.from.1).abs() - 2 * (start - gap).max(0);
                ((gap - best) as f64).hypot(drift.max(0) as f64)
            }
            None => far,
        };
        if off > self.away && !ctrl {
            return Step::Away;
        }
        Step::Stay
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
        x: 800,
        y: 0,
        width: 460,
        height: 1080,
    });

    #[test]
    fn a_still_mouse_never_closes_the_panel() {
        // Cả khi bảng hiện ngay dưới con trỏ hoặc con trỏ nằm sát cạnh bảng.
        for x in [799, 800, 1000, 1259, 1260, 1500] {
            let mut h = Hover::new((x, 500), 40.0);
            for jitter in [0, 1, -2, 3, -3, 0] {
                assert_eq!(h.step((x + jitter, 500), PANEL, false), Step::Stay, "{x}");
            }
        }
    }

    #[test]
    fn enter_then_leave() {
        let mut h = Hover::new((1500, 500), 40.0);
        // Giữ Ctrl để đi vào bảng.
        assert_eq!(h.step((1300, 500), PANEL, true), Step::Stay);
        assert_eq!(h.step((1200, 500), PANEL, true), Step::Enter);
        assert_eq!(h.step((1100, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1265, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1290, 500), PANEL, false), Step::Leave);
    }

    #[test]
    fn moving_away_closes_unless_ctrl_is_held() {
        let mut h = Hover::new((1500, 500), 40.0);
        assert_eq!(h.step((1500, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1530, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1600, 500), PANEL, true), Step::Stay);
        assert_eq!(h.step((1600, 500), PANEL, false), Step::Away);
    }

    #[test]
    fn heading_for_the_panel_needs_no_ctrl() {
        let mut h = Hover::new((1500, 500), 40.0);
        for (x, y) in [(1500, 500), (1440, 540), (1350, 620), (1270, 700)] {
            assert_eq!(h.step((x, y), PANEL, false), Step::Stay, "{x}");
        }
        assert_eq!(h.step((1200, 720), PANEL, false), Step::Enter);
        // Đi về phía bảng rồi quay lại: đóng.
        let mut h = Hover::new((1500, 500), 40.0);
        assert_eq!(h.step((1500, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1350, 500), PANEL, false), Step::Stay);
        assert_eq!(h.step((1450, 500), PANEL, false), Step::Away);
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
