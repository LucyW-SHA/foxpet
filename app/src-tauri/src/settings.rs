// 赤狐桌宠 · 作者 Lucy
// 设置就存一个本地 JSON，不联网也不上传。

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// 全部设置仅保存在本地 JSON，不联网、不上传。
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 显示倍率：0.5 / 0.75 / 1.0 / 1.25 / 1.5
    pub size: f32,
    /// 不透明度 0.15 ~ 1.0
    pub opacity: f32,
    /// 安静模式
    pub quiet: bool,
    /// 开机自启（默认关）
    pub autostart: bool,
    /// 全穿透模式（只能从托盘操作）
    pub passthrough: bool,
    /// 渲染帧率 15 / 30
    pub fps: u32,
    /// 自动睡眠：系统空闲多少分钟后入睡；0 = 永不
    pub sleep_min: u32,
    /// 上次位置（逻辑像素，窗口左上角）
    pub x: Option<f64>,
    pub y: Option<f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            size: 0.75,
            opacity: 1.0,
            quiet: false,
            autostart: false,
            passthrough: false,
            fps: 30,
            sleep_min: 5,
            x: None,
            y: None,
        }
    }
}

impl Settings {
    pub fn load(dir: &Path) -> Self {
        let p = dir.join("settings.json");
        fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) {
        let _ = fs::create_dir_all(dir);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(dir.join("settings.json"), s);
        }
    }
}
