---
layout: page
title: 00 让第一张牌出现在屏幕上
starter: true
subtitle: 编译一次 Rust，运行一次 Godot，再把卡牌标题改成自己的名字。
outcome: 屏幕上出现一张牌，标题来自你刚刚修改的 Rust 文件。
---

起步工程只有一张静止的牌。后续章节会在同一个工程中加入扇形排列、悬停、动画、拖动和出牌反馈。

## 工具与版本

工程使用 **Godot 4.5.1 标准版**和 **Rust 1.94 或更新的稳定版**。依赖固定为 `godot` crate  `0.5.6` 版本与 `api-4-5` 接口。Godot 负责窗口、绘制和输入，Rust 负责卡牌的状态与变化。

1. 从 [Godot 4.5.1 下载页](https://godotengine.org/download/archive/4.5.1-stable/) 获取与你的系统匹配的标准版，解压后可以直接启动。
2. 按 [Rust 安装页](https://www.rust-lang.org/tools/install) 安装稳定工具链。Windows 使用默认的 MSVC 工具链；安装器若提示缺少编译工具，安装 Visual Studio Build Tools 的“使用 C++ 的桌面开发”工作负载，并包含 Windows SDK。装完重新打开终端。

在终端分别运行：

```sh
rustc --version
cargo --version
```

两条命令都应返回版本号，`rustc` 的版本至少为 `1.94`。

## 1. 拿到起步工程

<a class="lesson-download" href="{{ '/assets/downloads/hand-notes-godot-rust.zip' | relative_url }}" download>下载 Godot + Rust 起步工程 <span aria-hidden="true">↓</span></a>

把压缩包完整解压到一个容易找到的目录，例如 Windows 的 `D:\hand-notes-practice`。解压后应能在同一层看到 `godot`、`rust` 和 `checkpoints` 三个文件夹：

```text
hand-notes-practice/
├─ godot/
│  ├─ project.godot          Godot 项目入口
│  ├─ main.tscn              主场景
│  └─ hand_notes.gdextension Rust 动态库的加载配置
├─ rust/
│  ├─ Cargo.toml             依赖与编译配置
│  ├─ Cargo.lock             固定依赖版本
│  └─ src/
│     ├─ lib.rs              窗口内的绘制与输入接线
│     ├─ model.rs            数据类型与命中判断
│     └─ lesson.rs           接下来逐章修改的文件
└─ checkpoints/             每章完成时的 lesson.rs
```

如果已经克隆了网站仓库，这份工程就在仓库的 `practice` 目录，无需再下载。

## 2. 编译，然后打开 Godot

导入 Godot 项目前，先编译 Rust 动态库。在解压目录的 `rust` 文件夹打开终端。Windows 可以进入这个文件夹，在资源管理器地址栏输入 `powershell` 后回车。执行：

```sh
cargo build --locked
```

第一次编译会下载依赖，终端需要联网。等待出现 `Finished`，且没有 `error:`。Windows 下此时应能找到 `rust/target/debug/hand_notes.dll`；其他系统会生成对应的动态库。

接着打开 Godot 项目管理器，选择“导入”，定位到解压目录中的 `godot/project.godot`，导入并编辑。打开后按 **F5** 运行整个项目。主场景已经设置好，屏幕上应出现一张标题为 `First card` 的卡牌。

![起步版运行画面：深色桌面下方只有一张 First card](../assets/images/rust-first-card.png)

起步版尚未启用悬停与拖动，鼠标经过或按住卡牌都不会改变画面。

## 3. 给它取个名字

按 **F8** 停止游戏。用文本编辑器打开 `rust/src/lesson.rs`，找到：

```rust
pub const CARD_TITLE: &str = "First card";
```

把引号中的内容改成 `My first card`，保存。先使用英文，可以避免不同系统后备字体对中文显示的影响。

回到刚才的 `rust` 终端，重新执行 `cargo build --locked`。成功后回到 Godot 按 **F5**。牌面现在应显示 `My first card`。

新标题出现在牌面上，说明 Godot 加载了这次编译的动态库。

修改 Rust 后，按“F8 停止游戏 → 修改并保存 → `cargo build --locked` → F5 重新运行”的顺序操作。通常可以保持 Godot 编辑器打开，F5 会启动使用新编译结果的游戏窗口。若修改了 Rust 注册类或扩展加载配置，先关闭编辑器，编译后再重新打开 `godot/project.godot`。

## 常见问题

| 看到的现象 | 先检查这里 |
| --- | --- |
| `cargo` 或 `rustc` 不是可识别的命令 | 安装完成后关闭旧终端，重新打开，再执行版本检查。 |
| 提示 Rust 版本太低 | 执行 `rustup update stable`，再检查 `rustc --version`。 |
| Windows 提示找不到 `link.exe` 或 Windows SDK | 补装前面的 C++ 桌面开发工具和 Windows SDK，重新打开终端。 |
| 下载依赖失败 | 检查终端能否访问 crates.io，恢复网络后重试同一条编译命令。不要删除 `Cargo.lock`。 |
| Godot 提示找不到动态库或 `HandTable` | 确认编译成功；`godot` 与 `rust` 必须保持相邻。关闭 Godot，编译后重新打开项目；扩展未加载时不要覆盖保存主场景。 |
| Windows 编译提示 DLL 正被占用 | 先停止游戏；仍被占用时，关闭 Godot 编辑器，编译后重新打开 `godot/project.godot`。 |
| 标题还是旧的 | 确认改的是 `rust/src/lesson.rs`，而不是 `checkpoints` 下的对照文件；确认保存和重新编译都成功。 |

## 文件之间的关系

`Cargo.toml` 把 Rust 工程编译成动态库；`hand_notes.gdextension` 告诉 Godot 到哪里加载它。`lib.rs` 注册一个名为 `HandTable` 的节点，`main.tscn` 使用这个节点作为主场景。节点在运行时读取卡牌数据，并调用 `lesson.rs` 中的规则得到画面。

手牌的排列由 `lesson.rs` 中的 `layout` 函数决定。

## 恢复到检查点

需要恢复起步状态时，先备份当前文件并停止游戏。用 `checkpoints/00-first-card.rs` 替换 `rust/src/lesson.rs`，然后在 `rust` 目录依次运行：

```sh
cargo clean -p hand_notes
cargo build --locked
```

复制文件可能保留旧的修改时间，让 Cargo 误用缓存；第一条命令只清理本项目的编译产物，依赖缓存会保留。编译成功后回到 Godot，按 F5。这个检查点会恢复单张牌的起步状态；后面的对照文件分别对应各章的完成状态，恢复时也执行这两条命令。

继续：[01 从顺序到姿态](01-layout.html)。

<details>
<summary>需要查工具的配置说明时</summary>
<p><a href="https://godot-rust.github.io/book/intro/setup.html">godot-rust 工具准备</a>、<a href="https://godot-rust.github.io/book/intro/hello-world.html">GDExtension 工程接线</a>与<a href="https://godot-rust.github.io/book/toolchain/godot-version.html">Godot API 版本选择</a>是对应的官方资料。</p>
</details>
