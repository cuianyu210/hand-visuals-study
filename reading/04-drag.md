---
layout: page
title: 04 拖动、取消与出牌
chapter: 4
subtitle: 记住拿起的位置，让牌跟手移动，再处理松开与取消。
category: 交互
---

这份做法适用于已经能显示卡牌、并能判断鼠标点中了哪张牌的手牌界面。卡牌可以是 Godot 节点，也可以由一个节点统一绘制。先把按住和移动接通，再加入松开后的判断，就能分别看清哪里出了问题。

## 准备卡牌数据和拖动记录

每张牌需要稳定的 `id`、当前显示的中心位置和费用。手牌存在 `Vec<Card>` 中，整副手牌共用一个 `Option<Drag>`，初始值为 `None`。下面用两个浮点数表示位置：

```rust
struct Card {
    id: u64,
    center: [f32; 2],
    cost: u32,
}

struct Drag {
    id: u64,
    offset: [f32; 2],
}
```

把鼠标位置转换到手牌容器的局部坐标后再使用。下面的数值示例把容器原点放在桌面左上角，牌中心、鼠标和出牌区都采用这套坐标。若容器放在桌面底部，出牌区也要换算成相对于它的位置，确保框画在桌面可见范围内。卡牌节点的原点放在牌面中心。如果牌面的原点在左上角，可以把它放在一个外层节点下，再向左上偏移半个牌面尺寸，让外层节点的原点落在中心。

命中判断使用当前显示的位置、旋转和大小，从最上层的牌开始查。找到牌后再开始拖动，点击空白处则保持 `None`。

## 1. 按下时保存拿起的偏移

在鼠标按下事件里，把命中的牌和鼠标位置传给 `begin_drag`：

```rust
fn begin_drag(drag: &mut Option<Drag>, card: &Card, pointer: [f32; 2]) {
    if drag.is_some() { return; }
    *drag = Some(Drag {
        id: card.id,
        offset: [card.center[0] - pointer[0], card.center[1] - pointer[1]],
    });
}
```

比如牌中心在 `(400, 500)`，从 `(430, 520)` 拿起，保存的偏移就是 `(-30, -20)`。按下这一刻不改牌的位置，画面不会突然跳动。

开始拖动后，把这张牌画到最上层，并暂停布局和悬停动画对它位置的修改。其他牌仍可照常更新。记录 `id` 而不是数组索引，是因为拖动期间其他牌可能被移除，数组中的位置会变。

## 2. 移动时把新位置写回画面

每次收到鼠标移动事件，都用转换后的鼠标位置调用：

```rust
fn move_drag(drag: &Option<Drag>, cards: &mut [Card], pointer: [f32; 2]) {
    let Some(held) = drag else { return };
    let Some(card) = cards.iter_mut().find(|card| card.id == held.id) else {
        return;
    };
    card.center = [pointer[0] + held.offset[0], pointer[1] + held.offset[1]];
}
```

调用后，把找到的卡牌节点的 `position` 更新为 `center`；若统一绘制，就用新的 `center` 画这张牌并请求重绘。只修改 Rust 数据、却没有更新节点或重绘，画面不会跟着动。

沿用刚才的例子，鼠标移到 `(530, 420)`，牌中心应在 `(500, 400)`。从牌角拿起时，中心与指针仍保持原来的距离。

先试着拖到左右两边。如果牌不断被拉回手里，通常是布局或动画还在改它的位置。逐帧更新时，可以按拖动记录里的 `id` 跳过这张牌的位置追踪。

这个偏移保留的是牌中心与指针的关系。若拿起时还会转正或放大，原来的牌角仍可能离开鼠标。要始终抓住同一个局部点，就要保存按下位置在牌内的坐标，再根据旋转和缩放重新求中心。

## 3. 松开后，先结束拖动再决定出牌

可以先把所有松开操作都作为取消处理：保留手牌和能量，清除拖动记录，再按当前牌数与顺序重算位置。让卡牌从此刻的位置移回去，此时就能拿起一张牌，再把它放回手里。

接着加入出牌区域。下面把手牌坐标中的 `x = 300..900`、`y = 100..300` 作为一个矩形区域，只按松开时鼠标是否在里面判断。先在 Godot 里把同样的矩形画出来，便于看清边界。

```rust
enum DragEnd {
    Returned(u64),
    Played(u64),
}

fn finish_drag(
    drag: &mut Option<Drag>, cards: &mut Vec<Card>, energy: &mut u32,
    pointer: [f32; 2], cancelled: bool,
) -> Option<DragEnd> {
    let held = drag.take()?;
    let index = cards.iter().position(|card| card.id == held.id)?;
    let inside = (300.0..=900.0).contains(&pointer[0])
        && (100.0..=300.0).contains(&pointer[1]);
    let cost = cards[index].cost;
    if cancelled || !inside || *energy < cost {
        return Some(DragEnd::Returned(held.id));
    }
    *energy -= cost;
    cards.remove(index);
    Some(DragEnd::Played(held.id))
}
```

普通松开事件传入 `cancelled = false`；取消操作、窗口失去焦点或退出场景时传入 `true`。无论哪种结束方式，都清掉临时的出牌区高亮、目标箭头和悬停焦点。

根据返回值更新画面：

- `Returned(id)`：牌仍在手里，按当前顺序重算目标位置，恢复它的位置追踪。还没加入动画时，可以先直接放回目标位置。
- `Played(id)`：把对应节点或绘制记录从手牌显示中移除，再排列剩余的牌。
- `None`：没有正在进行的拖动，或这张牌已被其他规则移除，不再处理它。

`take()` 会取出记录并把 `drag` 设回 `None`。即使随后又收到一次松开事件，也不会重复扣费。示例把扣费与移除集中在 `finish_drag` 中；预览高亮和鼠标移动都不改变能量。游戏若还有目标或回合限制，也在这里提交出牌之前重新检查。

费用为 2、能量为 3 时，在区域内松开会移除这张牌，能量剩 1。能量只有 1 时做同样的操作，牌会返回，能量保持 1。仅仅让牌边碰到区域、鼠标仍在外面，也会返回。

## 换父节点和取消时容易漏掉什么

把拖动牌留在原父节点下，只改变绘制顺序，坐标处理会简单一些。如果需要移到独立拖动层，要保持全局变换，再换算到新父节点的局部坐标；直接沿用旧的局部位置会让牌跳开。

取消后再拿起同一张牌，应该仍能正常拖动。如果第二次没有反应，先检查 `drag` 是否已经清空，再检查命中判断有没有继续使用旧位置。若场景已经退出，就只清理记录，不再安排归位动画。

相关条目：[平滑移动与目标追踪](03-motion.html) · [可用描边与事件闪光](05-highlight-and-scenes.html)。
