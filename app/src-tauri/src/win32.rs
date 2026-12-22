//! 赤狐桌宠 · 作者 Lucy
//!
//! 这里只包了几个系统调用：让窗口不抢焦点也不进 Alt+Tab、判断前台是不是全屏、
//! 取光标位置、读最后一次输入时间、重新置顶、弹一个关于对话框。
//! 都是 user32 的常规接口，没有键盘钩子，不截屏，不做注入。

#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// GetLastInputInfo 结构体（只含最后一次输入的 tick 时间，不含任何按键内容）
#[repr(C)]
pub struct LastInputInfo {
    pub cb_size: u32,
    pub dw_time: u32,
}

#[repr(C)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MonitorInfo {
    pub cb_size: u32,
    pub rc_monitor: Rect,
    pub rc_work: Rect,
    pub flags: u32,
}

const GWL_EXSTYLE: i32 = -20;
const WS_EX_NOACTIVATE: isize = 0x0800_0000;
const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
const WS_EX_APPWINDOW: isize = 0x0004_0000;

const HWND_TOPMOST: isize = -1;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;

const MONITOR_DEFAULTTONEAREST: u32 = 2;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONINFORMATION: u32 = 0x0000_0040;

#[link(name = "user32")]
extern "system" {
    fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
    fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetForegroundWindow() -> isize;
    fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
    fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
    fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
    fn GetClassNameW(hwnd: isize, buf: *mut u16, len: i32) -> i32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn GetLastInputInfo(lii: *mut LastInputInfo) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, ty: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}

/// 关掉激活能力并移出 Alt+Tab 列表（TOOLWINDOW），同时清掉强制上任务栏的 APPWINDOW。
/// 返回是否真的写入了样式（便于轮询自愈）。
pub fn set_no_activate(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let want = (ex | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW;
        if want != ex {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            return true;
        }
    }
    false
}

pub fn set_topmost(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn cursor_pos(p: &mut Point) -> bool {
    unsafe { GetCursorPos(p) != 0 }
}

/// 前台窗口是否处于全屏（覆盖其所在显示器）——用于自动淡出隐藏。
/// 桌面壳（Progman/WorkerW/任务栏）与本程序自身不算。
pub fn foreground_fullscreen(our_hwnd: isize) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg == 0 || fg == our_hwnd || IsWindowVisible(fg) == 0 {
            return false;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32);
        if n > 0 {
            let cls = String::from_utf16_lossy(&buf[..n as usize]);
            if matches!(
                cls.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            ) {
                return false;
            }
        }
        // 覆盖层排除：分层/透明/工具窗口都是水印、loading、悬浮层，不是真正的全屏应用
        let ex = GetWindowLongPtrW(fg, GWL_EXSTYLE);
        if ex & 0x0008_0000 != 0          // WS_EX_LAYERED
            || ex & 0x0000_0020 != 0      // WS_EX_TRANSPARENT
            || ex & WS_EX_TOOLWINDOW != 0
        {
            return false;
        }
        let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(fg, &mut r) == 0 {
            return false;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        if mon == 0 {
            return false;
        }
        let mut mi = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            rc_monitor: Rect { left: 0, top: 0, right: 0, bottom: 0 },
            rc_work: Rect { left: 0, top: 0, right: 0, bottom: 0 },
            flags: 0,
        };
        if GetMonitorInfoW(mon, &mut mi) == 0 {
            return false;
        }
        let m = mi.rc_monitor;
        // 必须与显示器矩形几乎完全重合（±2px）：最大化窗口的四边会向外多出 8px，不算全屏
        (r.left - m.left).abs() <= 2
            && (r.top - m.top).abs() <= 2
            && (r.right - m.right).abs() <= 2
            && (r.bottom - m.bottom).abs() <= 2
    }
}

pub fn message_box(hwnd: isize, caption: &str, text: &str) {
    let c: Vec<u16> = caption.encode_utf16().chain(std::iter::once(0)).collect();
    let t: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(hwnd, t.as_ptr(), c.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}

/* --------------------------- 空闲判定 / 前台窗口 --------------------------- */

/// 最后一次系统输入的时刻（GetTickCount 时间基准）。只读时间戳，读不到返回 None。
pub fn last_input_tick() -> Option<u32> {
    let mut lii = LastInputInfo {
        cb_size: std::mem::size_of::<LastInputInfo>() as u32,
        dw_time: 0,
    };
    unsafe {
        if GetLastInputInfo(&mut lii) != 0 {
            Some(lii.dw_time)
        } else {
            None
        }
    }
}

/// 两次 tick 差即空闲毫秒；对 49.7 天回绕与「读时间戳后才发生输入」的竞态做保护。
pub fn idle_from(now: u32, last: u32) -> u32 {
    let d = now.wrapping_sub(last);
    // 超过 24h 视为异常值（回绕或竞态），按「刚有输入」处理，避免误判为长空闲
    if d > 86_400_000 {
        0
    } else {
        d
    }
}

/// 系统空闲毫秒数（任意鼠标/键盘输入都会刷新）。
pub fn idle_ms() -> u32 {
    match last_input_tick() {
        Some(t) => idle_from(unsafe { GetTickCount() }, t),
        None => 0,
    }
}

pub fn foreground_hwnd() -> isize {
    unsafe { GetForegroundWindow() }
}

/// 还原前台窗口（右键菜单关闭后用，避免菜单让本程序长期占住前台）
pub fn set_foreground(hwnd: isize) {
    if hwnd != 0 {
        unsafe {
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::idle_from;

    #[test]
    fn idle_normal() {
        assert_eq!(idle_from(1000, 400), 600);
        assert_eq!(idle_from(1000, 1000), 0);
    }

    #[test]
    fn idle_wraparound_and_race() {
        // 49.7 天回绕：last 在回绕前，now 在回绕后
        assert_eq!(idle_from(50, u32::MAX - 49), 100);
        // 竞态：时间戳比「现在」还新 → 视为刚有输入
        assert_eq!(idle_from(10, 4_000_000_000), 0);
    }
}
