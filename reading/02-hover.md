---
layout: page
title: 02 悬停抬牌与邻牌让位
chapter: 2
subtitle: 从鼠标命中一张牌，到整副手牌展开和恢复。
category: 交互
---

鼠标指到一张牌时，让它抬高、转正、放大，再把两侧的牌让开一些。鼠标移出手牌后，所有牌恢复原来的排列。下面以一组已经能在 Godot 中显示的卡牌为起点，把这个效果接到鼠标输入和绘制之间。

## 1. 留住没有悬停时的排列

每张牌都用中心点表示位置，X 向右、Y 向下，角度以度表示。卡面在自己的坐标里宽 160、高 224，中心是 `(0, 0)`，普通大小取 `scale = 0.8`。Rust 中用下面的数据保存姿态：

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    angle: f32,
    scale: f32,
}
```

在管理手牌的节点中，按手牌顺序保存这些数据：

| 数据 | 保存什么 |
| --- | --- |
| `base` | 没有悬停时各张牌的姿态，牌数或顺序变化时才重新计算。 |
| `current` | 现在真正画在屏幕上的姿态。刚显示手牌时，从 `base` 复制。 |
| `targets` | 根据这次鼠标选择，重新算出的所有牌的姿态。 |
| `focused` | 整副手牌共用的一个 `Option<usize>`，初始为 `None`。 |

三组姿态的长度与索引必须一致。`Some(2)` 表示选中索引为 2 的第三张牌。先让 `current` 保持等于 `base`，画面应与原先完全一样。

## 2. 鼠标移动时，只选中最上面的一张

在 Godot 的鼠标移动输入回调里，先把指针转换到手牌所在的局部坐标。如果手牌只是平移到桌面下方，减去手牌原点即可；父节点还有旋转或缩放时，要转换到该节点的局部坐标，不能只减位置。

接着按当前显示层级，从最上面的牌往下检查。鼠标命中使用 `current`。下面的函数把指针反向旋转、缩放到卡牌自己的坐标，再检查它是否落在矩形内：

```rust
fn contains(pose: Pose, x: f32, y: f32) -> bool {
    if pose.scale <= 0.0 { return false; }
    let dx = x - pose.x;
    let dy = y - pose.y;
    let angle = -pose.angle.to_radians();
    let local_x = (dx * angle.cos() - dy * angle.sin()) / pose.scale;
    let local_y = (dx * angle.sin() + dy * angle.cos()) / pose.scale;
    local_x.abs() <= 80.0 && local_y.abs() <= 112.0
}
```

按最后一次绘制的顺序反向遍历，找到第一张命中的牌后，把它的索引存入 `focused`，立刻停止查找。全部未命中就存 `None`。此时先观察焦点值：指向第三张是 `Some(2)`，移到手牌外是 `None`；同一时刻只会有一个结果。

抬牌后，鼠标可能还停在它原来的下沿，而牌已经移走。为避免它在“抬起”和“放下”之间闪动，对上一次的焦点牌额外检查一次 `contains(base[index], x, y)`：指针仍在它原来的范围内，也保留选择。其他牌只检查 `current`。这项保留规则仍按最上层优先的顺序处理。

## 3. 用同一个焦点，重算每张牌的目标

焦点牌向上抬 70 像素，转正，缩放恢复到 1。邻牌根据与它相隔的位置数向外移动：

```rust
fn focus(mut base: Pose, index: usize, focused: Option<usize>) -> Pose {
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

选中哪张改变后，要重算全部手牌。只更新新焦点会让旧焦点一直留在放大状态。下面用五张横向排列的牌演示一次调用，这组 `base` 也可以替换为已有的扇形排列：

```rust
let base = [-280.0, -140.0, 0.0, 140.0, 280.0]
    .map(|x| Pose { x, y: 0.0, angle: 0.0, scale: 0.8 });
let focused = Some(2);
let targets: Vec<Pose> = base.iter().copied().enumerate()
    .map(|(index, pose)| focus(pose, index, focused))
    .collect();
```

这次计算应得到下表。X 偏移的正负表示左右方向，Y 为负表示向上。

| 索引 | X 偏移 | 目标 X | 目标 Y | 目标缩放 |
| --- | --- | --- | --- | --- |
| 0 | -40 | -320 | 0 | 0.8 |
| 1 | -60 | -200 | 0 | 0.8 |
| 2 | 0 | 0 | -70 | 1.0 |
| 3 | 60 | 200 | 0 | 0.8 |
| 4 | 40 | 320 | 0 | 0.8 |

把 `focused` 换成 `None` 再算一次，`targets` 就与 `base` 相同。每次都传入原始排列，不能把上一次的 `targets` 当作 `base`，否则牌会一帧帧往外漂。

## 4. 应用目标，最后画焦点牌

先把 `targets` 复制到 `current`，让变化立即出现。这样可以先确认焦点、抬高和让位都正确，再考虑动画。

如果卡牌由一个 `Node2D` 自绘，在输入处理完成后请求重绘。Rust 的 `draw` 回调逐张读取 `current`，用牌中心作为平移、`angle.to_radians()` 作为旋转、`scale` 作为等比缩放，再在中心周围画卡面。画完卡牌后恢复绘制变换，避免影响其他界面。

绘制时先按手牌顺序画所有非焦点牌，最后画 `focused` 指向的牌。鼠标命中采用这份绘制顺序的反向。若每张牌已有独立节点，则把 `current` 应用到对应节点的位置、旋转、缩放，并让焦点牌显示在其他手牌之上。手牌列表本身的顺序不用改变。

现在把鼠标从第三张移到第一张：第三张应恢复，第一张抬起，右侧几张向右让开。再移出手牌，整副牌恢复 `base`。想让这些变化平滑过渡，就保留 `targets`，用[平滑移动](03-motion.html)逐帧更新 `current`，替换直接复制的那一步。

## 常见问题

| 现象 | 先检查哪里 |
| --- | --- |
| 牌越抬越高，邻牌越走越远 | 是否把上次的结果再次传给 `focus`；它每次都要从 `base` 开始。 |
| 指着牌下沿时反复抬起、落下 | 为原焦点保留 `base` 范围内的命中，避免抬起动作把鼠标甩出选区。 |
| 连续扫过后留下多张放大的牌 | 换焦点时是否重算了所有牌，而不只是新焦点。 |
| 放大的牌仍被遮住 | 焦点牌是否最后绘制，或处在更高的显示层级。 |
| 出牌后焦点跑到另一张牌 | 列表删除元素后索引会变化；重新命中鼠标位置，或用稳定标识保存选择。 |

坐标转换与牌中心的处理还可以查阅[卡牌姿态与坐标](00-first-card.html)。
