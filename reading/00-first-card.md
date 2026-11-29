---
layout: page
title: 00 让第一张牌出现在屏幕上
starter: true
subtitle: 先让 Godot 显示一张牌，再给它换个名字。
outcome: 运行后，就能看到你给卡牌起的新名字。
---

先把起步工程运行起来，窗口里会出现一张静止的牌。这一节给它换个名字，后面再接着做扇形排列、悬停、动画、拖动和出牌反馈。

## 工具与版本

准备 **Godot 4.5.1 标准版**和 **Rust 1.94 或更新的稳定版**。工程已经把 `godot` crate 固定在 `0.5.6`，使用 `api-4-5` 接口。Godot 负责打开窗口、画出卡牌和接收输入，卡牌怎样排列、怎样移动则写在 Rust 中。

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

把压缩包完整解压，例如放到 Windows 的 `D:\hand-notes-practice`。打开后，`godot`、`rust` 和 `checkpoints` 三个文件夹应该放在一起：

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

如果你已经克隆了网站仓库，直接打开其中的 `practice` 目录即可，不用再下载。

## 2. 编译，然后打开 Godot

先编译 Rust，再把项目导入 Godot。在解压目录的 `rust` 文件夹打开终端；Windows 下可以在资源管理器地址栏输入 `powershell` 后回车。执行：

```sh
cargo build --locked
```

第一次编译需要联网下载依赖，等终端出现 `Finished`，并且没有 `error:`，就可以继续。Windows 下会生成 `rust/target/debug/hand_notes.dll`，其他系统也会生成对应的动态库。

打开 Godot 项目管理器，点击“导入”，选中解压目录里的 `godot/project.godot`，然后进入编辑器。主场景已经设好，按 **F5** 就能运行，窗口里应该出现一张写着 `First card` 的牌。

![起步版运行画面：深色桌面下方只有一张 First card](../assets/images/rust-first-card.png)

现在把鼠标移上去，或者按住卡牌，它都还不会动。悬停和拖动会在后面几章加入。

## 3. 给它取个名字

按 **F8** 停止游戏。用文本编辑器打开 `rust/src/lesson.rs`，找到：

```rust
pub const CARD_TITLE: &str = "First card";
```

把引号里的内容改成 `My first card`，保存。这里先用英文，免得系统缺少合适的中文后备字体，影响牌面显示。

回到刚才的 `rust` 终端，再执行一次 `cargo build --locked`。编译成功后回到 Godot 按 **F5**，牌上的文字就应该换成 `My first card`。

看到新名字，就说明 Godot 已经用上你刚编译的 Rust 代码了。

后面修改 Rust 时也按这个顺序来：F8 停止游戏，改好并保存，执行 `cargo build --locked`，再按 F5 运行。通常不用关闭 Godot 编辑器，F5 启动的游戏会加载新编译的代码。如果改的是 Rust 注册类或扩展加载配置，就要先关掉编辑器，编译后再打开 `godot/project.godot`。

## 常见问题

| 看到的现象 | 先检查这里 |
| --- | --- |
| `cargo` 或 `rustc` 不是可识别的命令 | 安装后把旧终端关掉，重新打开，再查看版本号。 |
| 提示 Rust 版本太低 | 先执行 `rustup update stable`，再用 `rustc --version` 查看。 |
| Windows 提示找不到 `link.exe` 或 Windows SDK | 补装上面提到的 C++ 桌面开发工具和 Windows SDK，再打开新终端。 |
| 下载依赖失败 | 检查终端能否访问 crates.io，恢复网络后重试同一条编译命令。不要删除 `Cargo.lock`。 |
| Godot 提示找不到动态库或 `HandTable` | 先看 Rust 是否编译成功，`godot` 和 `rust` 是否仍放在一起。关闭 Godot，编译后再打开项目。扩展还没加载时，不要覆盖保存主场景。 |
| Windows 编译提示 DLL 正被占用 | 先停止游戏；仍被占用时，关闭 Godot 编辑器，编译后重新打开 `godot/project.godot`。 |
| 标题还是旧的 | 看看改的是不是 `rust/src/lesson.rs`，有没有保存并重新编译。不要改到 `checkpoints` 里的对照文件。 |

## 文件之间的关系

Cargo 按 `Cargo.toml` 里的配置，把 Rust 代码编译成动态库。Godot 再根据 `hand_notes.gdextension` 找到并加载它。

`lib.rs` 向 Godot 注册了 `HandTable` 节点，`main.tscn` 把它放进主场景。运行时，这个节点读取卡牌数据，调用 `lesson.rs` 中的函数，再把牌画出来。

下一节要改的 `layout` 也在 `lesson.rs` 里，它决定每张牌放在哪里。

## 恢复到检查点

如果想回到起步状态，先备份自己改过的文件，停止游戏，再用 `checkpoints/00-first-card.rs` 替换 `rust/src/lesson.rs`。然后在 `rust` 目录依次执行：

```sh
cargo clean -p hand_notes
cargo build --locked
```

先清理一次这个项目，是因为复制来的文件可能保留原来的修改时间，Cargo 便可能继续使用旧的编译结果。已经下载的依赖不会被删掉。编译成功后回到 Godot 按 F5，就会回到只有一张牌的起步版。

后面每章都有一个对照文件。用它们恢复时，也先执行上面这两条命令。

继续：[01 从顺序到姿态](01-layout.html)。

<details>
<summary>需要查工具的配置说明时</summary>
<p><a href="https://godot-rust.github.io/book/intro/setup.html">godot-rust 工具准备</a>、<a href="https://godot-rust.github.io/book/intro/hello-world.html">GDExtension 工程接线</a>与<a href="https://godot-rust.github.io/book/toolchain/godot-version.html">Godot API 版本选择</a>是对应的官方资料。</p>
</details>
