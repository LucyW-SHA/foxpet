# 赤狐桌宠 · FoxPet

一只趴在桌面上的赤狐：待机呼吸、随机眨眼、耳朵 duang、鼠标视觉跟随、尾巴极轻摆。
**不抢焦点、不进 Alt+Tab、不进任务栏、全屏自动让位、零联网。**

- 视觉：**v1.0 已锁定**（`assets_v1.0/`，只读）
- 桌面端：**Tauri 2**（Rust + 系统 WebView2，安装包 4MB 左右，没有 Node / Electron 运行时）
- 当前阶段：P1（交互与系统入口：右键菜单、睡眠规则、缩放、单实例 / 快捷方式 / 自启）
- 作者：Lucy　许可：仅限个人使用，不可修改、不可出售、不可商用
- **怎么启动、怎么关闭 → 看 [`docs/使用指南.md`](docs/使用指南.md)**

---

## 这是什么

一层贴在桌面上的透明窗口，里面只有一只画好的赤狐。

除了狐狸本身，窗口其他地方都是透明的，鼠标点上去会落到底下的窗口，不会被挡住。狐狸所在的窗口不抢输入焦点，你打字时光标不会跳走；它也不在任务栏和 Alt+Tab 列表里，Alt+F4 关不掉。

全屏看视频或者打游戏时，它会自己藏起来，退出全屏再回来。

整个程序不联网，不上传任何东西。

---

## 快速开始

### 下载

安装包在右侧的 Releases 里：

1. 打开 `https://github.com/lucyw4606-collab/foxpet`；
2. 页面右侧有一块 Releases，点最新的 v1.1.0。窗口拉窄时右侧栏会收起来，直接访问 `https://github.com/lucyw4606-collab/foxpet/releases` 也一样；
3. 往下找到 Assets，里面有两个文件，按需要下一个。


- `FoxPet_1.1.0_x64-setup.exe`：安装版，会建开始菜单和桌面快捷方式；
- `foxpet.exe`：绿色版，一个文件，双击就跑。

### 安装版

1. 双击下载好的 setup.exe；
2. 如果弹出蓝色的「Windows 已保护你的电脑」，点更多信息，再点仍要运行。没买代码签名证书，是这个提示出现的原因；
3. 点下一步、安装，装完自己会启动，托盘出现狐狸图标；
4. 装的是当前用户，不需要管理员权限，也不会写进 `Program Files`。

### 绿色版

1. 把 `foxpet.exe` 放到一个固定目录，比如 `D:\Tools\FoxPet\`；
2. 双击运行；
3. 想开机自启，先放好位置再右键托盘勾上「开机自启」。自启记的是当时那个路径，之后挪文件就失效了。

### 启动和关闭

- 启动：双击 exe，或者用开始菜单、桌面快捷方式；
- 暂时收起：托盘图标左键单击，等于显示 / 隐藏切换；也可以右键托盘选「隐藏狐狸」；
- 完全退出：托盘右键 → 退出，或者右键狐狸 → 退出。托盘图标会一起消失；
- 已经开着一只时再双击 exe，不会出现第二只，只会把原来那只叫出来。

### 狐狸会做的动作

- 呼吸：身体轻微起伏，大概 4 秒一次；
- 眨眼：不定时眨一下，偶尔连眨两下；
- 鼠标视觉跟随：在一定范围内，眼神会跟着鼠标移动；
- 耳朵 duang：单击狐狸，耳朵弹一下；
- 尾巴：很轻地左右摆，幅度 1.8 度；
- 落地：拖动放下时轻轻沉一下再回弹。

### 鼠标操作

- 单击：耳朵 duang；
- 双击：睡觉 / 唤醒；
- 按住拖动：换位置，松手后记住；
- 点透明区域：穿透给下面的窗口。

### 右键狐狸

- 隐藏狐狸：只把窗口藏起来，托盘还在；
- 去睡觉 / 唤醒：手动开关睡眠；
- 安静模式：动作收敛，透明度降到 40%；
- 放大 / 缩小 / 重置尺寸：五档之间切换；
- 开机自启：开关，默认关闭；
- 退出：结束进程，托盘一起消失。

菜单不会把你正在用的窗口的焦点一直占着，也不会弹到屏幕外面。

### 托盘

- 左键单击：显示 / 隐藏；
- 右键：完整菜单，有显示隐藏、安静模式、全穿透、尺寸、透明度、帧率、睡眠、开机自启、关于、退出；
- 「关于」里能看到当前的睡眠条件和状态，比如「空闲 5 分钟后自动睡觉（当前：清醒）」。

### 睡眠

- 手动：双击狐狸，或者托盘选「去睡觉」，它就睡。醒过来要点一下狐狸，鼠标晃过去不算；
- 自动：电脑放着不动，默认 5 分钟后自己睡。可以改成 3、5、10、15 分钟，也可以关掉；
- 空闲满 30 分钟的话，会先打个哈欠再睡；
- 安静模式只是降低动态和透明度，不等于睡眠；
- 判断空闲只看系统记录的最后输入时间，不装键盘钩子，也不读按键内容。

### 尺寸

0.5x、0.75x、1.0x、1.25x、1.5x 五档，默认 0.75x。

缩放以底部中心为基准，窗口尺寸、点击热区、位置记忆一起更新，不会跳位置，也不会缩到屏幕外。位置和尺寸都写在本地的设置文件里，下次打开还在原处。

---

## 目录结构

```text
foxpet/
├─ app/
│  ├─ src/                     # 前端，纯 HTML/CSS/JS，没有框架
│  │  ├─ index.html
│  │  ├─ pet.css
│  │  ├─ pet.js                # 动作状态机、眼神、睡眠、右键
│  │  └─ assets/               # 运行时用的图层图
│  └─ src-tauri/
│     ├─ src/main.rs           # 窗口、尺寸锚点、全屏、睡眠、单实例
│     ├─ src/tray.rs           # 托盘菜单
│     ├─ src/win32.rs          # 少量系统调用
│     ├─ src/hit.rs            # 点击热区
│     ├─ src/settings.rs       # 本地设置
│     └─ tauri.conf.json
├─ assets_v1.0/                # 视觉 v1.0 归档，只读
├─ docs/                       # 使用指南和截图
├─ tools/                      # 抠图、头图这类脚本
├─ start-fox.ps1               # 编译并启动
└─ LICENSE
```

---

## 构建

需要三样：git、Rust、Visual Studio Build Tools（带 C++ 桌面开发）。

1. 装 git，`https://git-scm.com/download/win`，一路默认。装完重开终端，`git --version` 能出版本号就行；
2. 装 Rust，`https://rustup.rs`。装完重开终端，`cargo --version` 能出版本号；
3. 装 Visual Studio Build Tools，勾上「使用 C++ 的桌面开发」；
4. 克隆仓库：

   ```powershell
   git clone https://github.com/lucyw4606-collab/foxpet.git
   cd foxpet
   ```



5. 编译：

   ```powershell
   cargo build --release --manifest-path app/src-tauri/Cargo.toml
   ```

6. 运行：

   ```powershell
   .\app\src-tauri\target\release\foxpet.exe
   ```

7. 自己打安装包还需要 Node.js，然后在 `app` 目录里执行：

   ```powershell
   npx --yes @tauri-apps/cli@2 build
   ```

   产物在 `app/src-tauri/target/release/bundle/nsis/`。


```powershell
cargo clean -p foxpet --manifest-path app/src-tauri/Cargo.toml
cargo build --release --manifest-path app/src-tauri/Cargo.toml
```

单元测试：

```powershell
cargo test --manifest-path app/src-tauri/Cargo.toml
```

---

## 验证记录

- 窗口扩展样式 `0x080801B8`：`WS_EX_NOACTIVATE`、`WS_EX_TOOLWINDOW`、`TOPMOST` 都在，`APPWINDOW` 已清，前台窗口不是它；
- 点击穿透按 50ms 轮询光标，命中 144×131 的热区网格才接受点击，其余位置设置 `set_ignore_cursor_events(true)`；
- 全屏判定要求前台窗口和显示器矩形误差在 2 像素内，并且连续 3 次确认，避免加载遮罩之类的误触发；
- 睡眠每秒判一次，读的是 `GetLastInputInfo` 的时间戳；
- 0.75x、30fps、空闲时实测：CPU 约 0.3%，内存 30MB 到 65MB 之间；
- 热区、尺寸锚点、空闲时间回绕共 10 项单元测试，`cargo test` 全部通过；
- 透明窗口本身的截图用 `PrintWindow` 抓，截好的图放在 `docs/preview/`。

---

## 已知限制

- 只支持 Windows；
- 没做全局快捷键（比如 Ctrl+Alt+F），它容易和编辑器、输入法、游戏冲突，所以默认不注册；
- 判断空闲靠系统输入时间，挂着下载但不动鼠标的时候也会睡；
- 全屏判定要求窗口和屏幕边缘基本重合，最大化的窗口不算全屏。

---

## 隐私

- 代码里没有联网的部分，不上传数据；
- 不装键盘钩子，睡眠只看系统输入时间戳；鼠标位置用光标坐标，不截屏；
- 设置存在本地：`%APPDATA%\com.foxpet.desktop\settings.json`。

---

## 许可

本软件归 Lucy 所有，保留所有权利。可以免费下载、安装、使用，也可以把原始安装包原样分享给别人；**不可以修改、不可以出售、不可以用于商业用途**，也不可以拿里面的代码和图片去做别的项目。完整条款见 [LICENSE](LICENSE)。

角色形象和视觉稿版权同样归 Lucy 所有，转载或者引用请注明出处。
