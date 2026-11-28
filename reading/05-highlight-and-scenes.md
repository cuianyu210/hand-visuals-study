---
layout: page
title: 05 状态、事件与视觉反馈
chapter: 5
subtitle: 让持续状态和瞬时事件各自表达清楚，并用稳定的场景边界承接视觉反馈。
category: 视觉
---

## 先分清“现在是什么”与“刚刚发生什么”

可出牌、不可用或特殊警告，是卡牌持续一段时间的状态。边框常亮适合表达这种状态：每次状态变化，重新计算应该展示的样式，再平滑地过渡到目标值。

升级、费用变化、牌面文字变化则是刚发生的事件。它们适合短促闪光，提示“内容更新了”，随后自动淡出。把两者混成一个效果会造成冲突：闪光结束可能把仍应显示的状态高亮一起关掉；连续事件也可能重启动画，让反馈闪烁不定。

一种清楚的设计是让状态决定持续外观，让事件只触发独立的脉冲。以下纯 C++17 示意用于表达数据关系，绘制和动画接口由具体引擎实现：

```cpp
enum class Availability { Unavailable, Playable, Warning, Reward };
enum class CardEvent { None, Changed, InvalidAction };
enum class Style { Neutral, Teal, Red, Gold };

struct Presentation {
    Style style = Style::Neutral;
    bool outline = false;
    bool triggerFlash = false;
};

Presentation present(Availability state, CardEvent event) {
    Presentation view;
    switch (state) {
    case Availability::Playable: view = {Style::Teal, true, false}; break;
    case Availability::Warning:  view = {Style::Red, true, false}; break;
    case Availability::Reward:   view = {Style::Gold, true, false}; break;
    case Availability::Unavailable: break;
    }
    if (event != CardEvent::None) view.triggerFlash = true;
    return view;
}
```

`CardEvent` 只在事件发生时投递一次，没有事件时传 `None`。动画层收到 `triggerFlash` 后启动脉冲，并跨帧管理“增强、淡出”的时间曲线；之后 `triggerFlash` 为假表示没有新触发，不是把当前闪光强度清零。持续状态仍由 `outline` 和 `style` 决定。

例如费用降低后，规则层重新判断可出牌状态，描边开始出现；费用变化事件另外触发一次闪光。闪光淡出时，描边仍在。若紧接着又升级，可以选择从当前亮度重新触发，或合并短时间内的提示，但要明确策略，避免叠加出多个争写同一参数的动画。

多个条件同时成立时，由规则层集中确定优先级，再输出一个表现状态，不要让不同系统轮流覆盖颜色或材质参数。样式配置只决定警告怎样画，不能反过来决定卡牌能否使用。颜色也不要承担全部含义：同时用边框形状、图标或文字表达状态，确保缩小显示和色觉差异下仍可辨认。

## 让节点职责跟变化来源对应

把所有东西塞进一个卡牌节点，会让布局、命中、拖动、卡面数据和特效互相牵连。更可维护的切分方式是按变化原因安排职责：手牌容器负责顺序和整体布局；卡牌 Holder 负责位置、旋转、缩放和命中区域；卡面负责显示内容；高亮层负责持续状态描边；闪光层负责短时事件。

这不是要求节点越多越好。每个边界都应回答一个问题：“哪类状态变化由这里负责？”如果一个视觉层需要响应两种生命周期（持续状态与瞬时事件），就把参数或子层分开，而不是让它们争写同一个动画通道。

## 统一坐标原点，降低组合成本

卡牌外框、阴影、高亮材质和命中区域最好共享一个中心与尺寸约定。这样旋转和缩放围绕同一个原点发生，鼠标命中区域也能和视觉主体对齐。若图层各自使用不同中心，卡牌旋转时边框会“漂”，点击边缘也可能点不中。

拖动时 Holder 会离开底部手牌容器并进入全屏层级。视觉上需要连续，因此父节点改变前后要保持全局变换；局部位置不能直接照抄，因为它相对于不同容器。这个原则也适用于弹窗、拖放清单和编辑器中的浮动对象。

## 材质参数要有明确的实例归属

边框可以用遮罩或距离场限定在哪些像素绘制，再用宽度、颜色或时间参数控制效果。把参数动画放在渲染层，能避免游戏规则代码直接操作像素细节；规则层只需告诉表现层当前状态和事件。

若多个卡牌共享同一份材质资源，修改材质参数可能同时影响多个实例。需要独立变化时，应明确采用材质副本、每实例参数或实例自定义数据中的哪一种，并在场景创建时统一配置，避免一张牌的高亮意外传给另一张。

## 用场景检查职责边界

阅读一个卡牌界面时，可先画出简单关系：

```text
HandLayout       牌序、布局目标、焦点牌
└─ CardHolder    变换、命中、拖动生命周期
   ├─ CardFace   费用、描述与牌面内容
   ├─ StateGlow  当前可用/警告等持续状态
   └─ EventFlash 升级、费用变化等瞬时提示
```

遇到新的反馈需求，先问它来自持续状态还是瞬时事件，再决定归属层与结束条件。下一步可以回到首页，按任意章节重新梳理一遍整条交互链。

返回：[阅读笔记目录](index.html)
