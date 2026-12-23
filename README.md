# 赤狐桌宠 · FoxPet

一只趴在桌面上的赤狐，会呼吸、眨眼、晃耳朵，眼神跟着鼠标动，尾巴轻轻摆。用 Tauri 2 做的，Rust + 系统自带的 WebView2，安装包 4MB 左右，不依赖 Node 或 Electron。

窗口贴在桌面上，透明的地方鼠标直接穿过去，点到下面的程序；它自己不抢焦点，不进任务栏和 Alt+Tab，Alt+F4 也关不掉。全屏看视频或打游戏时会自动躲起来，退出来再出现。整个程序不联网。

视觉稿锁在 `assets_v1.0/`，只读；现在做的是交互和系统入口这一块（右键菜单、睡眠、缩放、单实例和自启）。启动和关闭的细节见 [使用指南](docs/使用指南.md)。作者 Lucy，许可见 [LICENSE](LICENSE)。

## 下载

[Releases](https://github.com/lucyw4606-collab/foxpet/releases) 里是 v1.1.0，两个文件按需挑一个：

- `FoxPet_1.1.0_x64-setup.exe`：安装版，装完自动建桌面和开始菜单快捷方式；
- `foxpet.exe`：单文件绿色版，放到固定目录双击就跑。

安装时 Windows 可能弹「已保护你的电脑」，点「更多信息 → 仍要运行」就行——没买代码签名证书，不是别的问题。安装版只装当前用户，不需要管理员权限，也不会往 `Program Files` 里写东西。绿色版想开机自启的话，先放好位置再勾托盘里的「开机自启」，它记的是当时那个路径，之后挪文件就失效了。

## 怎么玩

| 操作 | 结果 |
|---|---|
| 单击狐狸 | 耳朵 duang 一下 |
| 双击狐狸 | 睡觉 / 唤醒 |
| 按住拖动 | 换位置，松手后记住 |
| 右键狐狸 | 隐藏、睡觉、安静模式、缩放、开机自启、退出 |
| 点透明区域 | 穿透给下面的窗口 |
| 托盘左键 | 显示 / 隐藏 |
| 托盘右键 | 完整菜单：显示隐藏、安静模式、全穿透、尺寸、透明度、帧率、睡眠、开机自启、关于、退出 |

睡眠分手动和自动：双击或右键让它睡，醒过来得点它一下，光把鼠标晃过去不算；放着不动默认 5 分钟后自己睡，可以在托盘里改成 3 / 5 / 10 / 15 分钟或关掉。一次空闲超过 30 分钟才轮到入睡的话，会先打个哈欠。空闲只看系统最后输入时间，不装键盘钩子也不读按键内容。

安静模式是把动作收敛、透明度压到 40%，不等于睡着。尺寸有 0.5x 到 1.5x 五档（默认 0.75x），以狐狸底部中心为锚点缩放，位置和尺寸都存在本地，下次打开还在原处。

托盘「关于」里能看到当前的睡眠条件和状态。已经开着一只时再双击 exe，只会把原来那只叫出来，不会开第二只。

## 目录

```text
foxpet/
├─ app/
│  ├─ src/                  # 纯 HTML/CSS/JS，没上框架
│  │  ├─ index.html
│  │  ├─ pet.css
│  │  ├─ pet.js             # 动作状态机、眼神、睡眠、右键
│  │  └─ assets/            # 运行时图层
│  └─ src-tauri/
│     ├─ src/main.rs        # 窗口、尺寸锚点、全屏、睡眠、单实例
│     ├─ src/tray.rs        # 托盘菜单
│     ├─ src/win32.rs       # 少量 Win32 调用
│     ├─ src/hit.rs         # 点击热区
│     ├─ src/settings.rs    # 本地设置
│     └─ tauri.conf.json
├─ assets_v1.0/             # 视觉 v1.0 归档，只读
├─ docs/                    # 使用指南、参考图和截图
├─ tools/                   # 抠图、主图这类脚本
├─ start-fox.ps1            # 编译并启动
└─ LICENSE
```

## 自己编译

需要 git、Rust 和 Visual Studio Build Tools（勾「使用 C++ 的桌面开发」）。前两个装完记得重开终端，`git --version` 和 `cargo --version` 能出版本号就行。

```powershell
git clone https://github.com/lucyw4606-collab/foxpet.git
cd foxpet
cargo build --release --manifest-path app/src-tauri/Cargo.toml
.\app\src-tauri\target\release\foxpet.exe
```

想打安装包还要装 Node.js，在 `app` 目录执行 `npx --yes @tauri-apps/cli@2 build`，产物在 `app/src-tauri/target/release/bundle/nsis/`。跑单元测试：

```powershell
cargo test --manifest-path app/src-tauri/Cargo.toml
```

几个实现上的取舍：点击穿透按 50ms 轮询光标，命中 144×131 的热区网格才接受点击，其余位置直接把鼠标事件让出去；全屏判定要求前台窗口和显示器矩形误差在 2 像素内且连续 3 次确认，免得加载遮罩之类的把狐狸误藏了；0.75x、30fps、空闲时实测 CPU 约 0.3%，内存 30–65MB。截图用 `PrintWindow` 抓透明窗口，放在 `docs/preview/`。

## 几点说明

- 只有 Windows 版；
- 没注册全局快捷键（比如 Ctrl+Alt+F），这种组合容易和编辑器、输入法、游戏撞车，撞上了还不好排查；
- 空闲判定靠系统输入时间，挂着下载但不动鼠标时也会睡；
- 全屏判定要求窗口和屏幕边缘基本重合，最大化的窗口不算全屏；
- 不联网、不上传、不截屏，设置只写在 `%APPDATA%\com.foxpet.desktop\settings.json`。

软件归 Lucy 所有，可以免费下载使用，也可以把原始安装包原样分享给别人；不可修改、出售或商用，代码和图片也不要拿去做别的项目。角色形象和视觉稿版权同样归 Lucy，转载引用请注明出处。完整条款见 [LICENSE](LICENSE)。
