---
layout: page
title: 02 悬停与邻牌让位
chapter: 2
subtitle: 跟随鼠标悬停事件，理解卡牌抬高、邻牌让位与显示层级。
category: 交互
---

阅读顺序：基类连接 Hitbox 信号 → 子类转发悬停事件 → 手牌容器刷新布局 → 子类处理显示层级和提示框。

悬停牌在 `RefreshLayout` 中立即转正并设为 `Vector2.One`；Y 位置也直接抬高，X 位置通过目标动画过渡。其他牌按照与悬停索引的距离让位：相隔 1、2、3 张分别偏移 75、50、25 个局部坐标单位；相隔 4 张及以上不偏移。

`NHandCardHolder.DoCardHoverEffects` 把悬停牌的 `ZIndex` 设为 1，避免被其他牌遮住。这里没有调用基类同名方法，因此不要把基类的通用缩放 Tween 当成手牌的实际执行路径。

完整的布局方法在 [01 布局与位置表](01-layout.html) 中。

## ConnectSignals

来源：[src/Core/Nodes/Cards/Holders/NCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NCardHolder.cs.txt)，原文件第 80–100 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected void ConnectSignals()
{
	if (CardNode != null)
	{
		CardNode.Position = Vector2.Zero;
	}
	Connect(Control.SignalName.FocusEntered, Callable.From(OnFocus));
	Connect(Control.SignalName.FocusExited, Callable.From(OnUnfocus));
	_hitbox = GetNode<NClickableControl>("%Hitbox");
	_hitbox.Connect(NClickableControl.SignalName.Focused, Callable.From<NClickableControl>(delegate
	{
		OnFocus();
	}));
	_hitbox.Connect(NClickableControl.SignalName.Unfocused, Callable.From<NClickableControl>(delegate
	{
		OnUnfocus();
	}));
	_hitbox.Connect(NClickableControl.SignalName.MousePressed, Callable.From<InputEvent>(OnMousePressed));
	_hitbox.Connect(NClickableControl.SignalName.MouseReleased, Callable.From<InputEvent>(OnMouseReleased));
	Connect(Node.SignalName.ChildExitingTree, Callable.From<Node>(OnChildExitingTree));
}
```

## OnFocus

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 162–166 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected override void OnFocus()
{
	EmitSignal(SignalName.HolderFocused, this);
	base.OnFocus();
}
```

## OnUnfocus

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 168–172 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected override void OnUnfocus()
{
	EmitSignal(SignalName.HolderUnfocused, this);
	base.OnUnfocus();
}
```

## OnHolderFocused

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 378–384 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void OnHolderFocused(NHandCardHolder holder)
{
	FocusedHolder = holder;
	_lastFocusedHolderIdx = holder.GetIndex();
	RunManager.Instance.HoveredModelTracker.OnLocalCardHovered(FocusedHolder.CardModel);
	RefreshLayout();
}
```

## OnHolderUnfocused

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 386–391 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void OnHolderUnfocused(NHandCardHolder holder)
{
	FocusedHolder = null;
	RunManager.Instance.HoveredModelTracker.OnLocalCardUnhovered();
	RefreshLayout();
}
```

## OnFocus

来源：[src/Core/Nodes/Cards/Holders/NCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NCardHolder.cs.txt)，原文件第 200–204 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected virtual void OnFocus()
{
	_isHovered = true;
	RefreshFocusState();
}
```

## OnUnfocus

来源：[src/Core/Nodes/Cards/Holders/NCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NCardHolder.cs.txt)，原文件第 219–224 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected virtual void OnUnfocus()
{
	_isHovered = false;
	_currentPressedAction = null;
	RefreshFocusState();
}
```

## RefreshFocusState

来源：[src/Core/Nodes/Cards/Holders/NCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NCardHolder.cs.txt)，原文件第 226–233 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected void RefreshFocusState()
{
	if (_isFocused != CanBeFocused)
	{
		_isFocused = CanBeFocused;
		DoCardHoverEffects(_isFocused);
	}
}
```

## DoCardHoverEffects

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 187–198 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected override void DoCardHoverEffects(bool isHovered)
{
	base.ZIndex = (isHovered ? 1 : 0);
	if (isHovered)
	{
		CreateHoverTips();
	}
	else
	{
		ClearHoverTips();
	}
}
```
