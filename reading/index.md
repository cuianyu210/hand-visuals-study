---
layout: page
title: 从第一张牌，到一副能操作的手牌
subtitle: 在同一个 Godot + Rust 工程里，逐步做出布局、悬停、动画、拖动与出牌反馈。
---

<h2 id="reading-guide">工程运行效果</h2>

五张牌排成扇形。鼠标经过时，焦点牌抬起，邻牌向两侧让位；按住可以拖动，松开后按所在区域和能量决定出牌或归位。描边表示卡牌可用，短时闪光提示一次事件。

![第五章完成后的 Godot 实际画面：中间卡牌抬起，邻牌让位，上方是出牌区域](../assets/images/rust-hand-final.png)

上图为第五章的运行画面。下载的起步版只有一张静止的牌，后续章节在同一份工程上增加交互，修改集中在 `rust/src/lesson.rs`。

<div class="lesson-entry">
  <div><span class="eyebrow">00 / FIRST CARD</span><h3>运行第一张牌</h3><p>下载工程、编译、改一个标题，然后在 Godot 里看到它。</p></div>
  <a class="button button-primary" href="{{ '/reading/00-first-card.html' | relative_url }}">从第 0 步开始 <span aria-hidden="true">→</span></a>
</div>

| 阶段 | 修改内容 | 运行效果 |
| --- | --- | --- |
| [00 第一张牌](00-first-card.html) | 运行起步工程，修改牌面标题 | 自己命名的牌出现在窗口中。 |
| [01 排成一副手牌](01-layout.html) | 从一张扩成五张，再计算弧线与角度 | 五张牌左右对称地排成扇形。 |
| [02 让鼠标指向的牌展开](02-hover.html) | 从基础姿态叠加焦点偏移 | 焦点牌抬起、邻牌让位，移开就恢复。 |
| [03 让变化平滑起来](03-motion.html) | 让当前姿态逐帧追赶目标 | 快速扫过几张牌也能连续过渡。 |
| [04 拿起、放回与打出](04-drag.html) | 先让牌跟手与归位，再接上出牌判断 | 拖到出牌区可以打出，其他位置松开会归位。 |
| [05 看清可用状态和事件](05-highlight-and-scenes.html) | 分开持续描边和短时闪光 | 能看出哪些牌可用，也能察觉一次操作的结果。 |

`checkpoints` 目录保存各章完成时的 `lesson.rs`，可用于对照或恢复。替换前保留自己的改动；恢复方法见各章末尾。

## 工程结构

| 所在位置 | 职责 |
| --- | --- |
| `lesson.rs` | 布局、焦点、运动、出牌与外观规则。 |
| `model.rs` | 定义姿态、出牌结果等数据类型，以及命中和区域判断。 |
| `lib.rs` | 保存手牌与拖动状态，接收 Godot 输入并绘制结果。 |

例如鼠标从第二张移到第三张时，输入处理更新焦点，`focus` 根据这个焦点计算新的姿态，`advance` 让牌靠近目标。修改抬高距离时，不需要重写鼠标事件或绘制代码。

<h2 id="design-map">从输入到画面</h2>

<ol class="principle-flow" aria-label="从输入到画面的设计流程">
  <li><span>01 / 输入</span><strong>鼠标与键盘事件</strong><p>指针移动、按下、松开，或按下取消键。</p></li>
  <li><span>02 / 状态</span><strong>焦点与拖动对象</strong><p>当前焦点、拖动对象，以及手牌顺序。</p></li>
  <li><span>03 / 目标</span><strong>目标姿态</strong><p>由布局或拖动提供唯一的目标姿态。</p></li>
  <li><span>04 / 表现</span><strong>移动与反馈</strong><p>逐帧移动，显示可用描边与事件闪光。</p></li>
</ol>

## 完整操作检查

运行第五章的版本，先移动鼠标看悬停和归位，再拿起一张牌，按 Esc 取消。切换到无能量状态后尝试出牌，牌应该返回；恢复能量后再次出牌，手牌数量减少，剩余的牌重新排列。最后按 R 重置，整个流程应该还能再做一次。

## 工程与参考资料

- [下载起步工程](../assets/downloads/hand-notes-godot-rust.zip)：包含起步版、各章对照文件与运行说明。
- [原案例源码附录](../original/index.html)：Godot/C#、场景与 Shader 快照，供核对原案例使用。
- [快照校验清单](../manifest.json)：记录原文件来源与 SHA-256。

实操使用本教程独立的 Rust 工程；附录中的原项目快照依赖其他类与资源，不能直接作为这份工程运行。
