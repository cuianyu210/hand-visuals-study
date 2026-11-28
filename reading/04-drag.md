---
layout: page
title: 04 拖动：一次控制权交接
chapter: 4
subtitle: 拿起一张牌，是一次短暂的控制权交接。理解拖动、确认与恢复如何组成完整流程。
category: 交互
---

## 拖动改变的是谁负责位置

手牌平时由布局控制：布局根据牌数和顺序分配位置、角度与缩放。开始拖动后，鼠标输入需要接管位置；如果旧布局仍持续写入同一张牌的位置，它就会和鼠标争夺控制权，表现为抖动、拖不动，或松开后跳回原处。

因此开始拖动时，应把卡牌暂时从布局的控制范围移出，并将控制权交给拖动流程。这里移交的是表现控制权，卡牌是否仍属于手牌要以游戏数据为准。结束时停止拖动更新、关闭目标反馈，再根据出牌结果决定是进入后续流程还是回到手牌。

## 切换容器时保留屏幕位置

卡牌从手牌容器移到全屏拖动层时，父节点变了，局部坐标的参照系也变了。同一个局部坐标在两个容器里可能对应不同的屏幕位置。设计上要么在换父节点时保持全局变换，要么先记录全局位置，再用新父节点的逆变换换算局部位置。这样手指或鼠标按下的瞬间，牌不会突然跳动。

## 出牌与取消应有缓冲区

把整个屏幕硬分成“出牌”和“取消”两块，会让指针在边界附近轻微移动就反复切换。更稳的交互可以采用两个不同阈值：向上越过阈值后进入目标选择，向下越过更低的阈值才取消。两者之间保留一个缓冲区，目标提示可以退场，但操作仍未取消。

还要把“进入取消区”和“返回取消区”区分开。手牌通常从屏幕下方开始，按下时指针可能已经在取消区内；此时不能立刻取消。一个简单做法是：指针向上离开取消区时把 `cancelArmed` 置为真，之后回到更低的位置才触发取消。

## 用小型状态机表达边界

下例是独立的 C++17 教学设计，不是原项目的实现。坐标已经统一到屏幕空间，输入值有效，Y 轴向下，且 `playY < cancelY`。外部负责调用 `begin`，每帧传入当前位置、松开事件，以及由当前目标和出牌条件决定的 `canCommit`：

```cpp
enum class DragState { Hand, Dragging, Targeting, PendingCommit, Cancelled };

struct DragSession {
    DragState state = DragState::Hand;
    bool cancelArmed = false;
    float playY = 0.0f;
    float cancelY = 0.0f;
};

void begin(DragSession& drag, float playY, float cancelY) {
    drag = {DragState::Dragging, false, playY, cancelY};
}

void update(DragSession& drag, float pointerY, bool released, bool canCommit) {
    if (drag.state == DragState::Hand || drag.state == DragState::PendingCommit ||
        drag.state == DragState::Cancelled) return;
    if (pointerY <= drag.cancelY) drag.cancelArmed = true;
    if (drag.cancelArmed && pointerY > drag.cancelY) {
        drag.state = DragState::Cancelled;
    } else if (pointerY < drag.playY) {
        drag.state = DragState::Targeting;
    } else {
        drag.state = DragState::Dragging;
    }
    if (released) {
        drag.state = (drag.state == DragState::Targeting && canCommit)
            ? DragState::PendingCommit : DragState::Cancelled;
    }
}
```

牌越过上方阈值，目标提示出现；回到中间区，提示关闭但仍可继续拖动；再回到底部才取消。中间区松开也会取消，只有当前位置在出牌区且条件有效才产生 `PendingCommit`。它只是等待规则层接受请求；确认期间资源或目标仍可能变化，因此要处理拒绝结果。终止状态不会再被普通更新重新激活。

## 取消后按数据顺序归位

取消时不要只记住开始拖动时的子节点序号。拖动期间，其他牌可能被移除、排序或重新创建，旧序号就不再代表原来的逻辑位置。更可靠的做法是用稳定身份（例如卡牌模型 ID）查找当前手牌顺序，再据此插回视图，最后让布局重新计算目标变换。

例如从 A、B、C 中拿起 B，期间 A 被移除，取消后应按当前 B、C 的逻辑顺序恢复，而不是机械插回旧的第 2 个位置。指针移动描述的是操作意图，当前数据才决定视图的正确归属。

## 每种退出都经过统一收尾

把流程拆成 `begin → update → finish(result)`，让成功、取消和异常退出共用收尾入口，并保证它只生效一次。拖动中切场景、目标消失或卡牌被移除时，也需要停止位置更新、断开临时事件、清除箭头并释放输入捕获。只有卡牌仍在手牌数据里才恢复命中和布局。

在此基础上再调手感：阈值随视口比例变化，指针位置保持准确，视觉层用上一章的平滑追踪呈现。鼠标、触屏和手柄可以复用流程，只替换输入来源。

继续阅读：[高亮与场景结构](05-highlight-and-scenes.html)
