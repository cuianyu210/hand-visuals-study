---
layout: page
title: 02 焦点如何改变整副手牌
chapter: 2
subtitle: 指向一张牌，让它抬起、转正，再让左右邻牌腾出阅读空间。
category: 交互
---

鼠标指向一张牌时，它会抬起、转正并放大；左右邻牌向两侧移动，露出更多牌面。鼠标移开后，整副手牌回到原来的扇形。

打开上一节的 `rust/src/lesson.rs`，保留 `layout`。把 `STAGE` 改为 `2`，`CARD_COUNT` 保持为 `5`。

## 抬起焦点牌

起步工程已经负责命中检测，并把当前焦点传给 `focus`。参数 `focused` 的类型是 `Option<usize>`：`None` 表示没有焦点，`Some(2)` 表示当前指向索引为 2 的牌。

将 `focus` 替换为：

```rust
pub fn focus(mut base: Pose, index: usize, focused: Option<usize>) -> Pose {
    let Some(selected) = focused else { return base };
    if index == selected {
        base.y -= 70.0;
        base.angle = 0.0;
        base.scale = 1.0;
    }
    base
}
```

在 Godot 按 **F8** 停止游戏，然后在 `rust` 目录运行：

```sh
cargo build --locked
```

编译成功后回到 Godot 按 **F5**。把鼠标放到中间的牌上：它应该向上抬起并放大。再指向边上的牌：它除了抬起，还会转正。把鼠标移出手牌，牌应恢复原来的位置、角度和大小。

此时姿态会立即切换，还没有平滑过渡。

## 让邻牌腾出空间

焦点牌放大后，两侧的牌可能挡住它的边缘。让左侧的牌继续向左、右侧的牌继续向右，并按与焦点的距离减弱偏移。

在 `focus` 中加入邻牌偏移：

```rust
pub fn focus(mut base: Pose, index: usize, focused: Option<usize>) -> Pose {
    let Some(selected) = focused else { return base };
    if index == selected {
        base.y -= 70.0;
        base.angle = 0.0;
        base.scale = 1.0;
    } else {
        let distance = index.abs_diff(selected) as f32;
        let weight = (1.0 - distance / 4.0).max(0.0);
        base.x += if index < selected { -80.0 * weight } else { 80.0 * weight };
    }
    base
}
```

再次停止游戏，编译后回到 Godot 按 F5。先指向中间的牌，观察两边同时让位；再指向最左侧的牌，观察右侧的牌向外移动。离焦点越远，偏移越小，相隔四张及以上时不再移动。

`80.0` 控制让位幅度。可以暂时把两侧的 `80.0` 都改为 `0.0`，比较有无让位时的阅读空间，再恢复。抬起高度改变 Y，让位幅度改变 X，两者可以分别调整。

## 为什么每次都从基础姿态开始

函数收到的 `base` 来自上一节的 `layout`，它不包含上一次悬停的结果。鼠标进入时，在基础姿态上叠加偏移；鼠标离开时，直接返回基础姿态。

如果把已经抬高的姿态再次当作 `base`，每次刷新都会再减去 70，牌就会不断向上漂。每次都根据基础姿态和当前焦点重新计算，便能在鼠标离开时恢复布局，无需记住之前加过多少偏移。

运行层也会把焦点牌绘制到其他牌前面，避免它被邻牌遮住。抬起、让位和绘制顺序使用同一份焦点状态。

## 运行检查

- 指向边上的牌，它会抬高、转正、放大，并显示在邻牌前方。
- 指向中间的牌，左边向左让位，右边向右让位。
- 鼠标连续扫过五张牌，始终只有一张焦点牌。
- 移到手牌区域之外，所有牌都回到第一章的扇形。

| 看到的现象 | 先检查这里 |
| --- | --- |
| 鼠标移上去没有变化 | `STAGE` 是否为 `2`，是否保存、停止游戏，再编译并按 F5。 |
| 牌越抬越高 | `base` 应来自本次基础布局，不能使用上一帧的悬停结果作为基线。 |
| 所有邻牌都向右移动 | 检查 `base.x` 的两个分支，焦点左侧必须使用负偏移。 |
| 移开鼠标后仍然放大 | `None` 分支应直接返回 `base`，不要保留旧焦点的结果。 |

完整对照文件：[02-hover.rs](../practice/checkpoints/02-hover.rs)。需要恢复时，先停止游戏，再用它替换 `rust/src/lesson.rs`。在 `rust` 目录依次执行 `cargo clean -p hand_notes`、`cargo build --locked`，回到 Godot 按 F5，即可回到包含前两章成果的版本。清理本项目可避免复制检查点后误用旧缓存，依赖缓存仍会保留。

## 从鼠标输入到焦点状态

一次焦点变化会重新安排整副手牌。把焦点集中保存，再让每张牌根据同一份状态计算姿态，可以避免卡牌直接修改邻居。

以后添加键盘左右选择时，只要更新同一个焦点，就可以复用抬起、让位和层级规则。[平滑运动](03-motion.html)接着处理当前姿态如何靠近目标。
