# 手牌实验 / Godot + Rust

这个工程从一张静止的卡牌开始。跟着教程修改 `rust/src/lesson.rs`，逐步加上排列、悬停和拖动。各章做完后的文件放在 `checkpoints/`，遇到问题可以拿来对照。

## 环境

- Godot **4.5.1 标准版**；工程以 Godot 4.5 API 编译。
- Rust **1.94 或更新的 stable 工具链**。
- Windows 使用 `stable-x86_64-pc-windows-msvc`，并安装 Visual Studio Build Tools 的“使用 C++ 的桌面开发”（提供本地链接器；课程代码使用 Rust）。
- `godot` crate 固定为 `0.5.6`，依赖版本由 `Cargo.lock` 记录。

## 第一次运行

在本文件所在的工程根目录打开终端：

```powershell
cd rust
cargo build --locked
```

首次编译会下载并构建绑定库。看到 `Finished dev profile` 后，在 Godot 项目管理器中导入本工程的 `godot/project.godot`，进入编辑器并按 **F5**。

窗口显示 `First card`，输出面板显示 `Hand Notes: Rust loaded; stage 0`，说明扩展已加载。把 `rust/src/lesson.rs` 中 `CARD_TITLE` 改成 `My first card`，停止游戏，重新执行 `cargo build --locked`，再按 F5，卡牌标题就会改变。

每次修改 Rust 后都需要重新编译并重新运行游戏。工程关闭了扩展热重载；如修改了 `lib.rs` 中的 Godot 类定义，关闭并重新打开 Godot 编辑器。

## 逐章继续

| 章节 | 修改内容 | 完成对照 |
| --- | --- | --- |
| 00 | 改个牌名，看看重新编译后能不能显示出来 | `checkpoints/00-first-card.rs` |
| 01 | `layout` 生成扇形，`CARD_COUNT = 5` | `checkpoints/01-layout.rs` |
| 02 | `focus` 抬高焦点牌、让邻牌让位 | `checkpoints/02-hover.rs` |
| 03 | `advance` 让卡牌慢慢移到新位置 | `checkpoints/03-motion.rs` |
| 04 | `release` 决定出牌或归位 | `checkpoints/04-drag.rs` |
| 05 | `feedback` 分别控制常亮的边框和短暂的闪光 | `checkpoints/05-feedback.rs` |

对照文件可以直接替换 `rust/src/lesson.rs`。例如，想回到第三章做完时的版本，就在工程根目录运行：

```powershell
Copy-Item checkpoints/03-motion.rs rust/src/lesson.rs
cd rust
cargo clean -p hand_notes
cargo build --locked
```

替换会覆盖你改过的标题和参数，先留一份自己的文件。平时按章节修改相应的函数就好，卡住了再用完整文件恢复。

## 操作与画面约定

- **R**：恢复初始牌数、能量与计数；`CARD_COUNT` 支持 0–8 张，超过 8 张按 8 张显示。
- 第 2 章起：移动鼠标悬停。焦点牌最后绘制，以免被邻牌遮住。
- 第 4 章起：左键按住拖动，松开时指针在上方矩形内即可出牌；矩形外松开、按 **Esc** 或窗口失焦都会归位。
- 第 5 章起：卡牌左上角右侧数字为费用，能量初始为 3。成功出牌消耗能量；**E** 在 0 和 3 之间切换；**F** 闪亮焦点牌，没有焦点时闪亮第一张。
- 实验画布为 1280×720，窗口缩放保持比例。手牌局部原点为 `(640, 560)`，Y 轴向下，旋转单位为度。出牌区为画布坐标 `x = 260…1020, y = 110…330`，判定使用指针位置。
- 第 4 章暂时不限制费用；第 5 章加入能量条件，无法出牌时返回手牌并闪亮一次。

## 文件分工

每章要改的函数都在 `lesson.rs`。`model.rs` 定义数据类型，并判断鼠标有没有点中卡牌；`lib.rs` 处理输入、保存卡牌的位置和目标，再把它们画出来，拖动结束后的处理也在这里。`godot/main.tscn` 中只有一个 `HandTable` 节点。卡面直接用代码绘制，不需要另外准备图片或购买素材。

## 常见问题

| 现象 | 检查位置 |
| --- | --- |
| 提示 `link.exe` 找不到 | 安装 MSVC C++ Build Tools 后重启终端，并使用 Rust MSVC 工具链。 |
| Godot 提示找不到扩展库 | 先在 `rust` 目录执行 `cargo build --locked`；Windows 文件应位于 `rust/target/debug/hand_notes.dll`。保持 `godot` 和 `rust` 两个目录相邻。 |
| `HandTable` 不是有效类型 | 确认 Godot 版本至少 4.5、扩展编译成功，然后重新打开项目让编辑器扫描。 |
| 修改后画面没变 | 保存 `lesson.rs`，停止旧游戏，重新编译，再 F5。确认编辑的是起步工程里的文件，而非 `checkpoints/` 对照文件。 |
| 编译提示 DLL 被占用 | 停止游戏；仍被占用时关闭 Godot 编辑器再编译。 |
| 下载依赖暂时失败 | 网络恢复后重试同一条 `cargo build --locked` 命令。 |

## 验证

在工程的 `rust` 目录执行 `cargo test --locked`。测试会检查牌数变化后的排列、移开鼠标后的恢复、按时间计算的移动、出牌条件，以及描边和闪光会不会互相影响，不需要启动 Godot。

原案例的 C# 文件保存在仓库的 `original/` 目录，下载包里是这份教程使用的 Rust 工程。

下面的 Godot 检查脚本可以测试第 0 步和第 5 步的版本。先按上方步骤在 Godot 编辑器中导入并运行工程一次，关闭编辑器后，在本文件所在目录执行（把 `godot` 替换为你的 Godot 可执行文件路径）：

```sh
godot --headless --path godot --script ../tests/engine-smoke.gd
```

第 0 步检查节点加载和单张牌位置；第 5 步还会检查悬停、出牌、费用限制、事件消退、取消与失焦恢复。测试成功显示 `Engine smoke: PASS (0 failures)`。引擎检查脚本使用 GDScript 向运行中的 Rust 节点注入输入，实际交互逻辑仍由 Rust 实现。

这组版本已在 Windows 上通过编辑器导入和游戏运行检查。不过，本机第一次用无界面的编辑器导入时，文件扫描完成后会在退出时崩溃。第一次请从普通编辑器导入，再运行上面的无界面检查命令。
