---
layout: page
title: 02 焦点如何改变整副手牌
chapter: 2
subtitle: 鼠标移到哪张牌，哪张就抬起来，旁边的牌也让一让。
category: 交互
---

五张牌排好了，但鼠标移上去还没有反应。这一节让被指到的牌抬起、转正、放大，旁边的牌往两侧让一点，牌面就更容易看清。鼠标移开，它们再回到原来的扇形。

继续改上一节的 `rust/src/lesson.rs`。`layout` 不动，把 `STAGE` 改为 `2`，`CARD_COUNT` 仍然是 `5`。

## 抬起焦点牌

前面的代码已经能判断鼠标指着哪张牌，并把它的索引传给 `focus`。被指到的那张就是焦点牌。`focused` 的类型是 `Option<usize>`：`None` 表示没有指向任何牌，`Some(2)` 则表示指着索引为 2 的牌。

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

编译成功后回到 Godot 按 **F5**。先把鼠标放在中间的牌上，看它抬起、放大。再移到边上的牌，它还会转正。把鼠标移出手牌，牌就应该落回原位，角度和大小也一起恢复。

现在这些变化都是一下子完成的，平滑移动留到下一节。

## 让邻牌腾出空间

牌放大以后，手牌会显得有些挤。可以把左边的牌往左挪，右边的牌往右挪，离得越远就挪得越少。

把 `focus` 换成下面这个版本，给没有被指到的牌也算一个位置：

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

停止游戏、编译，再按 F5。鼠标放到中间的牌上，两边应该一起退开；移到最左边的牌，右侧几张就会往右挪。相隔四张或更远的牌保持原位。

想看看让位有没有用，可以把两处 `80.0` 都暂时改成 `0.0`，编译后比较一下，再改回来。抬牌改的是 Y，让位改的是 X，两个数可以分开调。

## 移开鼠标，为什么能回到原位

`base` 是 `layout` 算出来的原始位置、角度和大小，不是上一帧抬牌之后的样子。鼠标指到牌时，`focus` 从这里往上抬；没有指到任何牌时，就原样返回 `base`。

如果拿已经抬高的位置继续减 70，牌就会一遍遍往上漂。每次从 `layout` 的位置重新算，就不用记录之前挪了多少，也不用在离开时手动把这些数加回去。

被指到的牌还会画在最上面，免得放大后反而被旁边的牌挡住。画牌顺序和抬起、让位用的是同一个焦点。

## 运行检查

- 鼠标移到边上的牌，它会抬起、转正、放大，而且不会被旁边的牌遮住。
- 鼠标移到中间的牌，左右两边会朝外让开。
- 鼠标从五张牌上连续扫过，不会同时留下几张放大的牌。
- 鼠标移出手牌区域，所有牌都回到第一章排好的扇形。

| 看到的现象 | 先检查这里 |
| --- | --- |
| 鼠标移上去没有变化 | 看看 `STAGE` 有没有改成 `2`。保存后，停止游戏、重新编译，再按 F5。 |
| 牌越抬越高 | `base` 应取自 `layout`，不要把上一帧抬高后的位置再传进来。 |
| 所有邻牌都向右移动 | 检查 `base.x` 的两个分支，左侧的牌应该减去偏移量。 |
| 移开鼠标后仍然放大 | `None` 分支应该直接返回 `base`，不要继续使用抬起后的大小。 |

这一章的完整代码在[02-hover.rs](../practice/checkpoints/02-hover.rs)。想恢复时，先备份自己的文件并停止游戏，再用它替换 `rust/src/lesson.rs`。到 `rust` 目录依次执行 `cargo clean -p hand_notes` 和 `cargo build --locked`，然后回 Godot 按 F5。这样会回到前两章做完的版本。先清理这个项目，可以免得 Cargo 继续使用旧的编译结果，已经下载的依赖不会删。

## 为什么让整副手牌共用一个焦点

鼠标从一张牌移到另一张牌，整副手牌都可能要跟着挪。程序只记住鼠标指着谁，再让所有牌根据这个焦点算自己的位置，不需要一张牌去修改另一张牌。

以后想用键盘左右选牌，也只要换掉这个焦点，抬牌、让位和画牌顺序都能继续用。[下一节](03-motion.html)把这些一下子完成的变化改成平滑移动。
