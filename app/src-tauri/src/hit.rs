//! 赤狐桌宠 · 作者 Lucy
//!
//! 点击热区。按 fox 和 tail 的 alpha 轮廓做成 144×131 的格子，命中才算点到狐狸，
//! 没命中就把鼠标事件让给下面的窗口。

pub const GRID_W: usize = 144;
pub const GRID_H: usize = 131;
const CELL: f64 = 8.0;
pub const CANVAS_W: f64 = 1152.0;
pub const CANVAS_H: f64 = 1048.0;

const RAW: &str = include_str!("hitmask.txt");

fn cells() -> &'static [u8] {
    use std::sync::OnceLock;
    static CELLS: OnceLock<Vec<u8>> = OnceLock::new();
    CELLS.get_or_init(|| {
        RAW.bytes()
            .filter(|b| *b == b'0' || *b == b'1')
            .map(|b| if b == b'1' { 1 } else { 0 })
            .collect()
    })
}

/// 画布坐标（0..1152 / 0..1048）是否落在狐狸身上
pub fn hit(cx: f64, cy: f64) -> bool {
    if cx < 0.0 || cy < 0.0 {
        return false;
    }
    let gx = (cx / CELL) as usize;
    let gy = (cy / CELL) as usize;
    if gx >= GRID_W || gy >= GRID_H {
        return false;
    }
    cells().get(gy * GRID_W + gx).copied().unwrap_or(0) == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_is_complete() {
        // 144×131 网格必须完整读入，不能有缺行/缺列
        assert_eq!(cells().len(), GRID_W * GRID_H);
    }

    #[test]
    fn hit_on_body_and_tail() {
        assert!(hit(576.0, 520.0), "背部应是热区");
        assert!(hit(690.0, 862.0), "腹部/呼吸枢轴处应是热区");
        assert!(hit(413.0, 764.0), "眼睛处应是热区");
        assert!(hit(960.0, 548.0), "尾根处应是热区");
    }

    #[test]
    fn miss_on_transparent_corners() {
        assert!(!hit(100.0, 300.0), "左上空白必须穿透");
        assert!(!hit(80.0, 1000.0), "左下空白必须穿透");
        assert!(!hit(1120.0, 60.0), "右上空白必须穿透");
    }

    #[test]
    fn miss_outside_canvas() {
        assert!(!hit(-1.0, 500.0));
        assert!(!hit(500.0, 1200.0));
    }
}
