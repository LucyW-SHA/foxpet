// 赤狐桌宠 · 作者 Lucy · MIT
// 窗口、尺寸、全屏、睡眠、单实例都在这个文件里。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hit;
mod settings;
mod tray;
mod win32;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use settings::Settings;

const CANVAS_W: f64 = hit::CANVAS_W;
const CANVAS_H: f64 = hit::CANVAS_H;
/// 1.0x 时狐狸高度（<canvas 1048> 的缩放基准）：0.75x ≈ 135px
const BASE_H: f64 = 180.0;
/// 可选的 5 档倍率（托盘 & 右键菜单共用）
pub(crate) const SIZES: [f32; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];
/// 默认（重置）倍率
pub(crate) const DEFAULT_SIZE: f32 = 0.75;
/// 空闲超过该时长再进入睡眠时，先打一个哈欠（需求 2c）
const LONG_IDLE_MS: u32 = 30 * 60 * 1000;

/// 当前是否处于「鼠标事件穿透」状态，避免每帧重复写 Win32 样式
static IGNORING: AtomicBool = AtomicBool::new(true);
/// 全屏连续命中次数（避免瞬时的覆盖层/加载窗触发隐藏）
static FS_STREAK: AtomicU32 = AtomicU32::new(0);

pub struct PetState {
    pub set: Mutex<Settings>,
    pub dir: PathBuf,
    /// 用户从托盘手动隐藏
    pub user_hidden: Mutex<bool>,
    /// 全屏检测状态
    pub fs_active: Mutex<bool>,
    /// 正在拖动（拖动期间强制可点击）
    pub dragging: Mutex<bool>,
    /// 睡眠状态：0=清醒 1=自动睡（任意输入唤醒）2=手动睡（只有点击/拖动/托盘能唤醒）
    pub sleep_kind: Mutex<u8>,
    /// 入睡时刻的最后输入 tick，用于「自动睡眠被输入唤醒」判定
    pub sleep_mark: Mutex<u32>,
    /// 最近一次被唤醒的时刻（防止「刚唤醒又马上睡着」）
    pub last_wake: Mutex<Option<Instant>>,
}

pub(crate) const SLEEP_AWAKE: u8 = 0;
pub(crate) const SLEEP_AUTO: u8 = 1;
pub(crate) const SLEEP_MANUAL: u8 = 2;

#[derive(Clone, Serialize)]
pub struct PetConfig {
    pub quiet: bool,
    pub opacity: f32,
    pub fps: u32,
    pub passthrough: bool,
    pub size: f32,
    pub sleeping: bool,
}

// 尺寸

fn window_size(mult: f32) -> (f64, f64) {
    let h = (BASE_H * mult as f64).round();
    let w = (h * CANVAS_W / CANVAS_H).round();
    (w, h)
}

/// 以「旧窗口底部中心」为锚点计算新窗口左上角（逻辑像素）。
/// 已在前端画布内固定底部中心，缩放时这一锚点保持不动，视觉上不会跳位。
fn anchor_bottom_center(
    old: (f64, f64, f64, f64),
    new_w: f64,
    new_h: f64,
) -> (f64, f64) {
    let (x, y, ow, oh) = old;
    (x + (ow - new_w) / 2.0, y + (oh - new_h))
}

/// 把窗口左上角夹进显示器工作区，保证整窗不越界（不会缩到屏幕外）。
fn clamp_into_monitor(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    mon: (f64, f64, f64, f64),
) -> (f64, f64) {
    let (ml, mt, mw, mh) = mon;
    let min_x = ml;
    let max_x = (ml + mw - w).max(ml);
    let min_y = mt;
    let max_y = (mt + mh - h).max(mt);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

/// 取包含某逻辑点的显示器可视矩形 (left, top, w, h)；取不到时退回任一台。
fn monitor_logical_at(win: &WebviewWindow, px: f64, py: f64) -> Option<(f64, f64, f64, f64)> {
    let mons = win.available_monitors().ok()?;
    let mut fallback = None;
    for m in &mons {
        let sf = m.scale_factor();
        let p = m.position();
        let s = m.size();
        let r = (
            p.x as f64 / sf,
            p.y as f64 / sf,
            s.width as f64 / sf,
            s.height as f64 / sf,
        );
        if px >= r.0 && px < r.0 + r.2 && py >= r.1 && py < r.1 + r.3 {
            return Some(r);
        }
        if fallback.is_none() {
            fallback = Some(r);
        }
    }
    fallback
}

fn config_of(app: &AppHandle) -> PetConfig {
    let st = app.state::<PetState>();
    let (quiet, opacity, fps, passthrough, size) = {
        let s = st.set.lock().unwrap();
        (s.quiet, s.opacity, s.fps, s.passthrough, s.size)
    };
    let sleeping = *st.sleep_kind.lock().unwrap() != SLEEP_AWAKE;
    PetConfig { quiet, opacity, fps, passthrough, size, sleeping }
}

pub(crate) fn emit_config(app: &AppHandle) {
    let _ = app.emit_to("main", "pet://config", config_of(app));
}

// 建窗口

fn create_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let size = {
        let st = app.state::<PetState>();
        let s = st.set.lock().unwrap();
        s.size
    };
    let (w, h) = window_size(size);

    let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("赤狐桌宠")
        .inner_size(w, h)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .closable(false)
        .focused(false)
        .visible(false)
        .build()?;

    // 默认全穿透，等热区检测打开才可点
    let _ = win.set_ignore_cursor_events(true);
    IGNORING.store(true, Ordering::Relaxed);
    make_no_activate(&win);
    Ok(win)
}

fn hwnd_of(win: &WebviewWindow) -> isize {
    win.hwnd().map(|h| h.0 as isize).unwrap_or(0)
}

fn make_no_activate(win: &WebviewWindow) {
    win32::set_no_activate(hwnd_of(win));
}
// 位置

fn safe_logical(win: &WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> bool {
    if let Ok(mons) = win.available_monitors() {
        for m in mons {
            let sf = m.scale_factor();
            let p = m.position();
            let s = m.size();
            let ml = p.x as f64 / sf;
            let mt = p.y as f64 / sf;
            let mw = s.width as f64 / sf;
            let mh = s.height as f64 / sf;
            let ox = (x + w).min(ml + mw) - x.max(ml);
            let oy = (y + h).min(mt + mh) - y.max(mt);
            if ox >= 100.0 && oy >= 100.0 {
                return true;
            }
        }
    }
    false
}

fn default_pos(win: &WebviewWindow, w: f64, h: f64) -> (f64, f64) {
    if let Ok(Some(m)) = win.primary_monitor() {
        let sf = m.scale_factor();
        let p = m.position();
        let s = m.size();
        let ml = p.x as f64 / sf;
        let mt = p.y as f64 / sf;
        let mw = s.width as f64 / sf;
        let mh = s.height as f64 / sf;
        return (ml + mw - w - 48.0, mt + mh - h - 96.0);
    }
    (120.0, 120.0)
}

fn place_initial(win: &WebviewWindow) {
    let st = win.state::<PetState>();
    let set = st.set.lock().unwrap().clone();
    let (w, h) = window_size(set.size);
    let mut pos = None;
    if let (Some(x), Some(y)) = (set.x, set.y) {
        if safe_logical(win, x, y, w, h) {
            pos = Some((x, y));
        }
    }
    let (x, y) = pos.unwrap_or_else(|| default_pos(win, w, h));
    let _ = win.set_position(tauri::Position::Logical(LogicalPosition::new(x, y)));
}

fn save_pos(app: &AppHandle, x: f64, y: f64) {
    let st = app.state::<PetState>();
    let mut s = st.set.lock().unwrap();
    s.x = Some(x.round());
    s.y = Some(y.round());
    s.save(&st.dir);
}

// 菜单和托盘会调用的动作

/// 缩放：窗口尺寸 → 底部中心锚点 → 夹进显示器 → 同步位置记忆。
/// 热区与绘制都按「窗口矩形 → 画布」比例换算，所以窗口一变，热区自动跟随。
pub(crate) fn apply_size(app: &AppHandle, mult: f32) {
    if let Some(win) = app.get_webview_window("main") {
        let sf = win.scale_factor().unwrap_or(1.0);
        let old_pos = win.outer_position().ok();
        let old_size = win.outer_size().ok();
        let (w, h) = window_size(mult);
        let _ = win.set_size(tauri::Size::Logical(LogicalSize::new(w, h)));
        if let (Some(p), Some(sz)) = (old_pos, old_size) {
            let old = (
                p.x as f64 / sf,
                p.y as f64 / sf,
                sz.width as f64 / sf,
                sz.height as f64 / sf,
            );
            let (mut nx, mut ny) = anchor_bottom_center(old, w, h);
            // 用锚点（底部中心）所在的那台显示器做夹取，多屏也不越界
            if let Some(mon) = monitor_logical_at(&win, nx + w / 2.0, ny + h) {
                let (cx, cy) = clamp_into_monitor(nx, ny, w, h, mon);
                nx = cx;
                ny = cy;
            }
            let _ = win.set_position(tauri::Position::Logical(LogicalPosition::new(nx, ny)));
            save_pos(app, nx, ny);
        }
    }
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.size = mult;
        s.save(&st.dir);
    }
    emit_config(app);
}

/// 放大 / 缩小一档（右键菜单用），到顶到底不越界。
pub(crate) fn zoom(app: &AppHandle, dir: i32) {
    let cur = {
        let st = app.state::<PetState>();
        let v = st.set.lock().unwrap().size;
        v
    };
    let idx = SIZES
        .iter()
        .position(|v| (v - cur).abs() < 0.01)
        .unwrap_or(1) as i32;
    let next = (idx + dir).clamp(0, SIZES.len() as i32 - 1) as usize;
    apply_size(app, SIZES[next]);
}

/// 重置回默认 0.75x
pub(crate) fn reset_size(app: &AppHandle) {
    apply_size(app, DEFAULT_SIZE);
}

pub(crate) fn set_opacity(app: &AppHandle, v: f32) {
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.opacity = v.clamp(0.15, 1.0);
        s.save(&st.dir);
    }
    emit_config(app);
}

pub(crate) fn set_fps(app: &AppHandle, fps: u32) {
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.fps = if fps == 15 { 15 } else { 30 };
        s.save(&st.dir);
    }
    emit_config(app);
}

pub(crate) fn toggle_quiet(app: &AppHandle) {
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.quiet = !s.quiet;
        s.save(&st.dir);
    }
    emit_config(app);
}

pub(crate) fn toggle_passthrough(app: &AppHandle) {
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.passthrough = !s.passthrough;
        s.save(&st.dir);
    }
    emit_config(app);
}

// 睡眠
/*
 * 触发：手动（托盘/右键）+ 自动（系统空闲 ≥ sleep_min 分钟，默认 5，0=永不）。
 * 唤醒：任意系统输入（最后输入时间变化）或点击/拖动狐狸。
 * 只读 GetLastInputInfo 的时间戳，不装键盘钩子、不读按键内容。
 */

pub(crate) fn set_sleep_kind(app: &AppHandle, kind: u8) {
    let changed = {
        let st = app.state::<PetState>();
        let mut k = st.sleep_kind.lock().unwrap();
        if *k == kind {
            return;
        }
        *k = kind;
        if kind == SLEEP_AWAKE {
            *st.last_wake.lock().unwrap() = Some(Instant::now());
        } else {
            *st.sleep_mark.lock().unwrap() = win32::last_input_tick().unwrap_or(0);
        }
        true
    };
    if changed {
        let _ = app.emit_to(
            "main",
            "pet://sleep",
            serde_json::json!({ "sleeping": kind != SLEEP_AWAKE, "manual": kind == SLEEP_MANUAL }),
        );
        // 双击 / 点击唤醒也要让托盘菜单的「去睡觉·唤醒」跟着变
        let _ = tray::build(app);
    }
}

pub(crate) fn wake(app: &AppHandle) {
    set_sleep_kind(app, SLEEP_AWAKE);
}

pub(crate) fn toggle_sleep(app: &AppHandle) {
    let st = app.state::<PetState>();
    let kind = *st.sleep_kind.lock().unwrap();
    if kind != SLEEP_AWAKE {
        // 睡着时任何一次「切换」= 唤醒
        set_sleep_kind(app, SLEEP_AWAKE);
        return;
    }
    // 刚唤醒 700ms 内忽略「再睡」：双击睡着后连点两下 = 只唤醒，不会又睡回去
    let recent = st
        .last_wake
        .lock()
        .unwrap()
        .map(|t| t.elapsed() < Duration::from_millis(700))
        .unwrap_or(false);
    if recent {
        return;
    }
    set_sleep_kind(app, SLEEP_MANUAL);
}

pub(crate) fn set_sleep_min(app: &AppHandle, min: u32) {
    {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.sleep_min = min;
        s.save(&st.dir);
    }
}

/// 托盘中「当前睡眠条件」的可读文案（禁用项，只做确认）
pub(crate) fn sleep_cond_text(app: &AppHandle) -> String {
    let st = app.state::<PetState>();
    let min = {
        let s = st.set.lock().unwrap();
        s.sleep_min
    };
    let kind = *st.sleep_kind.lock().unwrap();
    let awake = match kind {
        SLEEP_MANUAL => "已入睡·手动",
        SLEEP_AUTO => "已入睡·自动",
        _ => "清醒",
    };
    if min == 0 {
        format!("自动睡眠：永不（当前：{awake}）")
    } else {
        format!("自动睡眠：空闲 {min} 分钟后（当前：{awake}）")
    }
}

/// 每秒判定一次空闲：到点入睡（长时间空闲先哈欠），有输入就醒来。
fn spawn_sleep_watch(app: AppHandle) {
    std::thread::spawn(move || {
        let mut yawned_silent = false; // 「永不」模式下只哈欠一次
        loop {
            std::thread::sleep(Duration::from_millis(1000));
            let (kind, mark) = {
                let st = app.state::<PetState>();
                let kind = *st.sleep_kind.lock().unwrap();
                let mark = *st.sleep_mark.lock().unwrap();
                (kind, mark)
            };
            let now_tick = win32::last_input_tick().unwrap_or(0);
            if kind == SLEEP_MANUAL {
                // 手动睡：只等用户点击/拖动/托盘唤醒，鼠标移动不打扰
                continue;
            }
            if kind == SLEEP_AUTO {
                // 自动睡：任意系统输入（哪怕只是动一下鼠标）即唤醒
                if now_tick != mark {
                    wake(&app);
                }
                continue;
            }
            let min = {
                let st = app.state::<PetState>();
                let s = st.set.lock().unwrap();
                s.sleep_min
            };
            let idle = win32::idle_ms();
            if min == 0 {
                // 睡眠关闭：空闲 ≥30 分钟只打一次哈欠，不去睡（安静模式不打扰）
                let quiet = {
                    let st = app.state::<PetState>();
                    let s = st.set.lock().unwrap();
                    s.quiet
                };
                if idle >= LONG_IDLE_MS && !yawned_silent && !quiet {
                    yawned_silent = true;
                    let _ = app.emit_to("main", "pet://yawn", serde_json::json!({}));
                } else if idle < LONG_IDLE_MS {
                    yawned_silent = false;
                }
                continue;
            }
            let th = min.saturating_mul(60_000);
            if idle >= th {
                // 需求 2c：一次空闲已超过 30 分钟再进入睡眠时，先哈欠再睡
                if idle >= LONG_IDLE_MS {
                    let _ = app.emit_to("main", "pet://yawn", serde_json::json!({}));
                    std::thread::sleep(Duration::from_millis(1100));
                    if win32::idle_ms() < th {
                        continue; // 哈欠期间用户回来了，不睡
                    }
                }
                set_sleep_kind(&app, SLEEP_AUTO);
            }
        }
    });
}

pub(crate) fn toggle_autostart(app: &AppHandle) {
    use tauri_plugin_autostart::ManagerExt;
    let on = {
        let st = app.state::<PetState>();
        let mut s = st.set.lock().unwrap();
        s.autostart = !s.autostart;
        let on = s.autostart;
        s.save(&st.dir);
        on
    };
    let al = app.autolaunch();
    if on {
        let _ = al.enable();
    } else {
        let _ = al.disable();
    }
}

pub(crate) fn toggle_visible(app: &AppHandle) {
    let hidden = {
        let st = app.state::<PetState>();
        let mut h = st.user_hidden.lock().unwrap();
        *h = !*h;
        *h
    };
    if let Some(win) = app.get_webview_window("main") {
        if hidden {
            let _ = win.hide();
        } else {
            let _ = win.show();
            win32::set_topmost(hwnd_of(&win));
        }
        // 隐藏时让前端停掉动画定时器（暂停渲染）
        let _ = app.emit_to("main", "pet://hide", serde_json::json!({ "hidden": hidden }));
    }
}

pub(crate) fn show_about(app: &AppHandle) {
    let hwnd = app
        .get_webview_window("main")
        .map(|w| hwnd_of(&w))
        .unwrap_or(0);
    let st = app.state::<PetState>();
    let min = st.set.lock().unwrap().sleep_min;
    let kind = *st.sleep_kind.lock().unwrap();
    let state = match kind {
        SLEEP_MANUAL => "已入睡（手动）",
        SLEEP_AUTO => "已入睡（自动）",
        _ => "清醒",
    };
    let cond = if min == 0 {
        format!("自动睡眠已关闭（当前：{state}）")
    } else {
        format!("空闲 {min} 分钟后自动睡觉（当前：{state}）")
    };
    let text = format!(
        "赤狐桌宠 v1.1 (P1)\n\n\
         作者：Lucy\n\n\
         视觉 v1.0 （assets_v1.0，只读）\n\n\
         【隐私与安全】\n\
         - 无需联网、零遥测、零数据收集\n\
         - 无需管理员权限，设置仅保存在本地 settings.json\n\n\
         【操作说明】\n\
         - 左键单击：耳朵duang ，双击：睡觉/唤醒 ， 按住拖动：移动位置\n\
         - 右键狐狸：隐藏 / 睡觉 / 安静 / 尺寸 调节/ 开机自启 / 退出\n\
         - 托盘左键：显示/隐藏，托盘右键：完整菜单\n\n\
         【自动睡眠】\n\
         {cond}\n\
         注：空闲判定只读系统「最后输入时间」，不监听任何按键内容。"
    );
    win32::message_box(hwnd, "赤狐桌宠", &text);
}

pub(crate) fn quit(app: &AppHandle) {
    {
        let st = app.state::<PetState>();
        let s = st.set.lock().unwrap();
        s.save(&st.dir);
    }
    app.exit(0);
}

// 后台轮询

fn spawn_watch(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tick: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(50));
            tick = tick.wrapping_add(1);
            let Some(win) = app.get_webview_window("main") else {
                continue;
            };
            hit_test(&app, &win);
            if tick % 10 == 0 {
                // 自愈：显示/调整尺寸后 tao 可能把扩展样式写回，定期补一次
                win32::set_no_activate(hwnd_of(&win));
            }
        }
    });
}

/// 全屏检测单独一条线程：里面有等待淡出的 sleep，不能跟点击热区挤在一起。
fn spawn_fs_watch(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(250));
        if let Some(win) = app.get_webview_window("main") {
            fs_check(&app, &win);
        }
    });
}

fn hit_test(app: &AppHandle, win: &WebviewWindow) {
    let st = app.state::<PetState>();
    let passthrough = st.set.lock().unwrap().passthrough;
    let dragging = *st.dragging.lock().unwrap();

    let mut want_ignore = true;
    if !passthrough && !dragging {
        let mut pt = win32::Point { x: 0, y: 0 };
        if win32::cursor_pos(&mut pt) {
            if let (Ok(pos), Ok(size)) = (win.outer_position(), win.outer_size()) {
                let rx = pt.x - pos.x;
                let ry = pt.y - pos.y;
                if rx >= 0
                    && ry >= 0
                    && (rx as u32) < size.width
                    && (ry as u32) < size.height
                    && size.width > 0
                    && size.height > 0
                {
                    let cx = rx as f64 / size.width as f64 * CANVAS_W;
                    let cy = ry as f64 / size.height as f64 * CANVAS_H;
                    if hit::hit(cx, cy) {
                        want_ignore = false;
                    }
                }
            }
        }
    }

    if want_ignore != IGNORING.swap(want_ignore, Ordering::Relaxed) {
        let _ = win.set_ignore_cursor_events(want_ignore);
    }
}

fn fs_check(app: &AppHandle, win: &WebviewWindow) {
    let st = app.state::<PetState>();
    let fs = win32::foreground_fullscreen(hwnd_of(win));
    if fs {
        // 连续 3 次（≈750ms）确认才淡出，避免 loading/水印层抖动
        if FS_STREAK.fetch_add(1, Ordering::Relaxed) + 1 < 3 {
            return;
        }
    } else {
        FS_STREAK.store(0, Ordering::Relaxed);
    }
    {
        let mut active = st.fs_active.lock().unwrap();
        if fs == *active {
            return;
        }
        *active = fs;
    }
    if fs {
        // 0.3s 淡出后隐藏；独占全屏本身不可覆盖，这里直接让位
        let _ = app.emit_to("main", "pet://fs", serde_json::json!({ "active": true }));
        std::thread::sleep(Duration::from_millis(320));
        let _ = win.hide();
    } else if !*st.user_hidden.lock().unwrap() {
        let _ = win.show();
        win32::set_topmost(hwnd_of(win));
        std::thread::sleep(Duration::from_millis(40));
        let _ = app.emit_to("main", "pet://fs", serde_json::json!({ "active": false }));
    }
}

// 拖动

fn spawn_drag_watch(app: AppHandle) {
    std::thread::spawn(move || {
        let Some(win) = app.get_webview_window("main") else {
            return;
        };
        let start = win.outer_position().ok();
        let sf = win.scale_factor().unwrap_or(1.0);
        let mut last = start;
        let mut stable = 0;
        let t0 = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(80));
            let cur = win.outer_position().ok();
            if cur == last {
                stable += 1;
            } else {
                stable = 0;
                last = cur;
            }
            if stable >= 5 || t0.elapsed() > Duration::from_secs(10) {
                break;
            }
        }
        let moved = match (start, last) {
            (Some(a), Some(b)) => (a.x - b.x).abs() > 2 || (a.y - b.y).abs() > 2,
            _ => false,
        };
        if let Some(p) = last {
            save_pos(&app, p.x as f64 / sf, p.y as f64 / sf);
        }
        {
            let st = app.state::<PetState>();
            *st.dragging.lock().unwrap() = false;
        }
        let _ = app.emit_to("main", "pet://drag-end", serde_json::json!({ "moved": moved }));
    });
}

// 前端能调的命令

/// 一次 IPC 同时取回光标与窗口几何（物理像素），前端用它算注视方向。
#[derive(Serialize)]
pub struct Probe {
    pub cx: i32,
    pub cy: i32,
    pub wx: i32,
    pub wy: i32,
    pub ww: u32,
    pub wh: u32,
}

#[tauri::command]
fn pet_probe(app: AppHandle) -> Option<Probe> {
    let win = app.get_webview_window("main")?;
    let mut pt = win32::Point { x: 0, y: 0 };
    if !win32::cursor_pos(&mut pt) {
        return None;
    }
    let pos = win.outer_position().ok()?;
    let size = win.outer_size().ok()?;
    Some(Probe {
        cx: pt.x,
        cy: pt.y,
        wx: pos.x,
        wy: pos.y,
        ww: size.width,
        wh: size.height,
    })
}

#[tauri::command]
fn get_config(app: AppHandle) -> PetConfig {
    config_of(&app)
}

#[tauri::command]
fn begin_drag(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        {
            let st = app.state::<PetState>();
            *st.dragging.lock().unwrap() = true;
        }
        let _ = win.start_dragging();
        spawn_drag_watch(app.clone());
    }
}

/// 点击/拖动狐狸即唤醒（任意输入唤醒由空闲线程负责，这里保证即时响应）
#[tauri::command]
fn pet_wake(app: AppHandle) {
    wake(&app);
}

/// 双击 / 右键「去睡觉·唤醒」统一走 Rust 状态，前端只听事件
#[tauri::command]
fn pet_toggle_sleep(app: AppHandle) {
    toggle_sleep(&app);
}

/// 狐狸身体右键菜单：原生弹出，弹出前记住前台窗口，关闭后还原，避免长期抢占焦点。
#[tauri::command]
fn show_menu(app: AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let prev = win32::foreground_hwnd();
    if let Ok(menu) = tray::body_menu(&app) {
        let _ = win.popup_menu(&menu);
    }
    // TrackPopupMenu 会尝试 SetForegroundWindow(本窗口)，结束后把前台还给原来的程序
    if prev != 0 && prev != hwnd_of(&win) {
        win32::set_foreground(prev);
    }
    // 菜单过程可能让扩展样式被改写，补一次
    make_no_activate(&win);
    win32::set_topmost(hwnd_of(&win));
}

// 入口

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            // 二次启动：只唤起已有实例，不新建进程
            let st = app.state::<PetState>();
            *st.user_hidden.lock().unwrap() = false;
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                win32::set_topmost(hwnd_of(&win));
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![
            get_config,
            pet_probe,
            begin_drag,
            pet_wake,
            pet_toggle_sleep,
            show_menu
        ])
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let set = Settings::load(&dir);
            app.manage(PetState {
                set: Mutex::new(set.clone()),
                dir,
                user_hidden: Mutex::new(false),
                fs_active: Mutex::new(false),
                dragging: Mutex::new(false),
                sleep_kind: Mutex::new(SLEEP_AWAKE),
                sleep_mark: Mutex::new(0),
                last_wake: Mutex::new(None),
            });

            {
                use tauri_plugin_autostart::ManagerExt;
                let al = app.autolaunch();
                if set.autostart {
                    let _ = al.enable();
                } else {
                    let _ = al.disable();
                }
            }

            let win = create_window(app.handle())?;
            place_initial(&win);
            tray::build(app.handle())?;
            let _ = win.show();
            win32::set_no_activate(hwnd_of(&win));
            win32::set_topmost(hwnd_of(&win));
            spawn_watch(app.handle().clone());
            spawn_sleep_watch(app.handle().clone());
            spawn_fs_watch(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("赤狐桌宠启动失败");
}

#[cfg(test)]
mod tests {
    use super::{anchor_bottom_center, clamp_into_monitor, SIZES};

    #[test]
    fn anchor_keeps_bottom_center() {
        // 旧窗口 135x123 @(1000,800) → 放大到 180x164：底部中心不动
        let old = (1000.0, 800.0, 135.0, 123.0);
        let (nx, ny) = anchor_bottom_center(old, 180.0, 164.0);
        assert!((nx + 90.0 - (1000.0 + 67.5)).abs() < 1e-6);
        assert!((ny + 164.0 - (800.0 + 123.0)).abs() < 1e-6);
    }

    #[test]
    fn anchor_same_size_is_identity() {
        let old = (640.0, 480.0, 135.0, 123.0);
        assert_eq!(anchor_bottom_center(old, 135.0, 123.0), (640.0, 480.0));
    }

    #[test]
    fn clamp_keeps_window_inside_monitor() {
        let mon = (0.0, 0.0, 1600.0, 1000.0);
        assert_eq!(clamp_into_monitor(-50.0, -40.0, 200.0, 200.0, mon), (0.0, 0.0));
        assert_eq!(
            clamp_into_monitor(1500.0, 950.0, 200.0, 200.0, mon),
            (1400.0, 800.0)
        );
        // 窗口比屏幕还大：贴左上，不产生负坐标
        assert_eq!(clamp_into_monitor(30.0, 30.0, 2000.0, 1200.0, mon), (0.0, 0.0));
        // 屏幕内不动
        assert_eq!(
            clamp_into_monitor(300.0, 400.0, 200.0, 200.0, mon),
            (300.0, 400.0)
        );
    }

    #[test]
    fn size_steps_monotonic_with_default_inside() {
        for w in SIZES.windows(2) {
            assert!(w[0] < w[1]);
        }
        assert!(SIZES.contains(&super::DEFAULT_SIZE));
    }
}
