//! 赤狐桌宠 · 作者 Lucy
//!
//! 托盘和狐狸的右键菜单。每次状态变化都重建一次菜单，勾选和文案才跟得上。

use tauri::menu::{CheckMenuItem, Menu, MenuBuilder, MenuItem, PredefinedMenuItem, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::PetState;

fn sep(app: &AppHandle) -> tauri::Result<PredefinedMenuItem<Wry>> {
    PredefinedMenuItem::separator(app)
}

fn item(app: &AppHandle, id: &str, label: &str) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, label, true, None::<&str>)
}

/// 托盘：左键单击 = 显示/隐藏，右键 = 完整菜单
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu))?;
        return Ok(());
    }
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("赤狐桌宠")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| dispatch(app, event.id.as_ref()))
        .on_tray_icon_event(|tray, event| {
            // 只认「左键抬起」一次，避免按下/抬起各触发一次
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::toggle_visible(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let st = app.state::<PetState>();
    let set = st.set.lock().unwrap().clone();
    let hidden = *st.user_hidden.lock().unwrap();
    let sleeping = *st.sleep_kind.lock().unwrap() != crate::SLEEP_AWAKE;

    let mut sizes = SubmenuBuilder::new(app, "尺寸");
    for (id, mult, label) in [
        ("size_050", 0.5f32, "0.5x"),
        ("size_075", 0.75f32, "0.75x（默认）"),
        ("size_100", 1.0f32, "1.0x"),
        ("size_125", 1.25f32, "1.25x"),
        ("size_150", 1.5f32, "1.5x"),
    ] {
        sizes = sizes.item(&CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            (set.size - mult).abs() < 0.01,
            None::<&str>,
        )?);
    }
    let sizes = sizes.build()?;

    let mut ops = SubmenuBuilder::new(app, "透明度");
    for (id, v, label) in [
        ("op_100", 1.0f32, "100%"),
        ("op_085", 0.85f32, "85%"),
        ("op_070", 0.70f32, "70%"),
        ("op_055", 0.55f32, "55%"),
        ("op_040", 0.40f32, "40%"),
    ] {
        ops = ops.item(&CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            (set.opacity - v).abs() < 0.01,
            None::<&str>,
        )?);
    }
    let ops = ops.build()?;

    let mut fps = SubmenuBuilder::new(app, "帧率");
    for (id, v, label) in [
        ("fps_15", 15u32, "15 fps（更省电）"),
        ("fps_30", 30u32, "30 fps"),
    ] {
        fps = fps.item(&CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            set.fps == v,
            None::<&str>,
        )?);
    }
    let fps = fps.build()?;

    // 睡眠子菜单：手动开关 + 自动阈值（含当前条件文案，方便确认）
    let mut sleep = SubmenuBuilder::new(app, if sleeping { "睡眠（已入睡）" } else { "睡眠" });
    sleep = sleep.item(&item(
        app,
        "sleep_toggle",
        if sleeping { "唤醒" } else { "去睡觉" },
    )?);
    sleep = sleep.item(&sep(app)?);
    sleep = sleep.item(&MenuItem::with_id(
        app,
        "sleep_cond",
        crate::sleep_cond_text(app),
        false,
        None::<&str>,
    )?);
    for (id, m, label) in [
        ("sleep_003", 3u32, "空闲 3 分钟"),
        ("sleep_005", 5u32, "空闲 5 分钟（默认）"),
        ("sleep_010", 10u32, "空闲 10 分钟"),
        ("sleep_015", 15u32, "空闲 15 分钟"),
        ("sleep_000", 0u32, "永不自动睡"),
    ] {
        sleep = sleep.item(&CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            set.sleep_min == m,
            None::<&str>,
        )?);
    }
    let sleep = sleep.build()?;

    MenuBuilder::new(app)
        .item(&item(
            app,
            "toggle",
            if hidden { "显示狐狸" } else { "隐藏狐狸" },
        )?)
        .item(&sep(app)?)
        .item(&sleep)
        .item(&CheckMenuItem::with_id(app, "quiet", "安静模式", true, set.quiet, None::<&str>)?)
        .item(&CheckMenuItem::with_id(
            app,
            "passthrough",
            "全穿透模式（只能从托盘操作）",
            true,
            set.passthrough,
            None::<&str>,
        )?)
        .item(&sep(app)?)
        .item(&sizes)
        .item(&ops)
        .item(&fps)
        .item(&sep(app)?)
        .item(&CheckMenuItem::with_id(
            app,
            "autostart",
            "开机自启",
            true,
            set.autostart,
            None::<&str>,
        )?)
        .item(&sep(app)?)
        .item(&item(app, "about", "关于 / 隐私说明")?)
        .item(&item(app, "quit", "退出")?)
        .build()
}

/// 狐狸身体右键菜单（只含产品功能，不含任何调试项）
pub(crate) fn body_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let st = app.state::<PetState>();
    let set = st.set.lock().unwrap().clone();
    let sleeping = *st.sleep_kind.lock().unwrap() != crate::SLEEP_AWAKE;

    MenuBuilder::new(app)
        .item(&item(app, "hide", "隐藏狐狸（托盘常驻）")?)
        .item(&item(
            app,
            "sleep_toggle",
            if sleeping { "唤醒" } else { "去睡觉" },
        )?)
        .item(&CheckMenuItem::with_id(app, "quiet", "安静模式", true, set.quiet, None::<&str>)?)
        .item(&sep(app)?)
        .item(&item(app, "zoom_in", "放大")?)
        .item(&item(app, "zoom_out", "缩小")?)
        .item(&item(
            app,
            "size_reset",
            &format!("重置尺寸（{:.2}x）", crate::DEFAULT_SIZE),
        )?)
        .item(&sep(app)?)
        .item(&CheckMenuItem::with_id(
            app,
            "autostart",
            "开机自启",
            true,
            set.autostart,
            None::<&str>,
        )?)
        .item(&sep(app)?)
        .item(&item(app, "quit", "退出（结束进程）")?)
        .build()
}

pub(crate) fn dispatch(app: &AppHandle, id: &str) {
    match id {
        "toggle" => crate::toggle_visible(app),
        // 右键菜单里的「隐藏」：只隐藏窗口，托盘常驻
        "hide" => {
            let hidden = *app.state::<PetState>().user_hidden.lock().unwrap();
            if !hidden {
                crate::toggle_visible(app);
            }
        }
        "sleep_toggle" => crate::toggle_sleep(app),
        "quiet" => crate::toggle_quiet(app),
        "passthrough" => crate::toggle_passthrough(app),
        "autostart" => crate::toggle_autostart(app),
        "zoom_in" => crate::zoom(app, 1),
        "zoom_out" => crate::zoom(app, -1),
        "size_reset" => crate::reset_size(app),
        "size_050" => crate::apply_size(app, 0.5),
        "size_075" => crate::apply_size(app, 0.75),
        "size_100" => crate::apply_size(app, 1.0),
        "size_125" => crate::apply_size(app, 1.25),
        "size_150" => crate::apply_size(app, 1.5),
        "op_100" => crate::set_opacity(app, 1.0),
        "op_085" => crate::set_opacity(app, 0.85),
        "op_070" => crate::set_opacity(app, 0.70),
        "op_055" => crate::set_opacity(app, 0.55),
        "op_040" => crate::set_opacity(app, 0.40),
        "fps_15" => crate::set_fps(app, 15),
        "fps_30" => crate::set_fps(app, 30),
        "sleep_003" => crate::set_sleep_min(app, 3),
        "sleep_005" => crate::set_sleep_min(app, 5),
        "sleep_010" => crate::set_sleep_min(app, 10),
        "sleep_015" => crate::set_sleep_min(app, 15),
        "sleep_000" => crate::set_sleep_min(app, 0),
        "about" => crate::show_about(app),
        "quit" => crate::quit(app),
        _ => {}
    }
    let _ = build(app);
}
