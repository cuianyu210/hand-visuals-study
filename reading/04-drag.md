---
layout: page
title: 04 拖动与取消
chapter: 4
subtitle: 从开始拖动到取消返回，梳理手牌出牌过程中的状态切换。
category: 交互
---

点击牌后，`StartCardPlay` 将 Holder 从底部的 `CardHolderContainer` 改挂到 `PlayerHand`，使它脱离普通手牌布局。`BeginDrag` 将它转正并设为悬停缩放。

`LerpToMouse` 每帧将鼠标位置传给 `SetTargetPosition`。前一章的 `AnimPosition` 负责平滑接近，所以这里不直接把 Position 赋成鼠标位置。

进入出牌区后，单目标牌调用 `CenterCard` 停在底部中央，再由目标管理器处理选择；其他目标类型在 `MultiCreatureTargeting` 中继续跟随鼠标。进入区的阈值以视口高度的 75% 为基准，并结合起拖位置和快捷键方式修正；取消区使用视口高度的 95%，两者不同，减少状态来回切换。

取消时，Finished(false) 回调调用 `ReturnHolderToHand`，恢复父节点和牌序，再刷新布局。牌序转换细节见 [HandLayoutHelper.cs](../original/src/Core/Helpers/HandLayoutHelper.cs.txt)。

箭头外观可继续看 [NTargetingArrow.cs](../original/src/Core/Nodes/Combat/NTargetingArrow.cs.txt) 的 `UpdateArrowPosition / UpdateSegments`；目标选择流程看 [NTargetManager.cs](../original/src/Core/Nodes/Combat/NTargetManager.cs.txt)。

注意：原代码的 `_draggedHolderIndex` 注释说要保留空位，但当前 `RefreshLayout` 的位置计算没有相应的跳槽逻辑。这里保持原样，没有补写行为。

## OnHolderPressed

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 724–755 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void OnHolderPressed(NCardHolder holder)
{
	if (PeekButton.IsPeeking)
	{
		PeekButton.Wiggle();
		return;
	}
	NHandCardHolder nHandCardHolder = (NHandCardHolder)holder;
	if (nHandCardHolder.CardNode == null || !CombatManager.Instance.IsInProgress || NOverlayStack.Instance.ScreenCount > 0)
	{
		return;
	}
	switch (CurrentMode)
	{
	case Mode.Play:
		if (CanPlayCards())
		{
			StartCardPlay(nHandCardHolder, startedViaShortcut: false);
		}
		break;
	case Mode.SimpleSelect:
		SelectCardInSimpleMode(nHandCardHolder);
		break;
	case Mode.UpgradeSelect:
		SelectCardInUpgradeMode(nHandCardHolder);
		break;
	default:
		throw new ArgumentOutOfRangeException("CurrentMode");
	case Mode.None:
		break;
	}
}
```

## StartCardPlay

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 783–805 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void StartCardPlay(NHandCardHolder holder, bool startedViaShortcut)
{
	_draggedHolderIndex = holder.GetIndex();
	_holdersAwaitingQueue.Add(holder);
	holder.Reparent(this);
	holder.BeginDrag();
	_currentCardPlay = (NControllerManager.Instance.IsUsingDirectionalNavigation ? ((NCardPlay)NControllerCardPlay.Create(holder)) : ((NCardPlay)NMouseCardPlay.Create(holder, _selectCardShortcuts[_draggedHolderIndex], startedViaShortcut)));
	this.AddChildSafely(_currentCardPlay);
	_currentCardPlay.Connect(NCardPlay.SignalName.Finished, Callable.From(delegate(bool success)
	{
		RunManager.Instance.HoveredModelTracker.OnLocalCardDeselected();
		if (!success)
		{
			ReturnHolderToHand(holder);
		}
		_draggedHolderIndex = -1;
		RefreshLayout();
	}));
	RunManager.Instance.HoveredModelTracker.OnLocalCardSelected(holder.CardNode.Model);
	_currentCardPlay.Start();
	RefreshLayout();
	holder.SetIndexLabel(_draggedHolderIndex + 1);
}
```

## BeginDrag

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 390–394 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void BeginDrag()
{
	SetAngleInstantly(0f);
	SetScaleInstantly(HoverScale);
}
```

## Start

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 114–122 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public override void Start()
{
	_isLeftMouseDown = !_skipStartCardDrag;
	base.Holder.Hitbox.MouseFilter = Control.MouseFilterEnum.Ignore;
	_cancellationTokenSource = new CancellationTokenSource();
	_onCreatureHoverCallable = Callable.From<NCreature>(base.OnCreatureHover);
	_onCreatureUnhoverCallable = Callable.From<NCreature>(base.OnCreatureUnhover);
	TaskHelper.RunSafely(StartAsync());
}
```

## StartAsync

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 144–180 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task StartAsync()
{
	if (base.Card == null || base.CardNode == null)
	{
		return;
	}
	await StartCardDrag();
	if (_cancellationTokenSource.IsCancellationRequested)
	{
		return;
	}
	if (!base.Card.CanPlay(out UnplayableReason reason, out AbstractModel preventer))
	{
		CannotPlayThisCardFtueCheck(base.Card);
		CancelPlayCard();
		LocString playerDialogueLine = reason.GetPlayerDialogueLine(preventer);
		if (playerDialogueLine != null)
		{
			NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(NThoughtBubbleVfx.Create(playerDialogueLine.GetFormattedText(), base.Card.Owner.Creature, 1.0));
		}
		return;
	}
	base.CardNode.CardHighlight.AnimFlash();
	TargetMode targetMode = ((!_skipStartCardDrag) ? (_isLeftMouseDown ? TargetMode.ReleaseMouseToTarget : TargetMode.ClickMouseToTarget) : TargetMode.ClickMouseToTarget);
	await TargetSelection(targetMode);
	if (!_cancellationTokenSource.IsCancellationRequested)
	{
		if (!IsCardInPlayZone())
		{
			CancelPlayCard();
		}
		if (!_cancellationTokenSource.IsCancellationRequested)
		{
			TryPlayCard(_target);
		}
	}
}
```

## StartCardDrag

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 182–195 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task StartCardDrag()
{
	NDebugAudioManager.Instance?.Play("card_select.mp3", 0.5f);
	NHoverTipSet.Remove(base.Holder);
	_dragStartYPosition = _viewport.GetMousePosition().Y;
	if (!_skipStartCardDrag)
	{
		do
		{
			await LerpToMouse(base.Holder);
		}
		while (!IsCardInPlayZone() && !_cancellationTokenSource.IsCancellationRequested);
	}
}
```

## LerpToMouse

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 306–310 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task LerpToMouse(NHandCardHolder cardHolder)
{
	cardHolder.SetTargetPosition(_viewport.GetMousePosition());
	await this.AwaitProcessFrame();
}
```

## TargetSelection

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 197–213 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task TargetSelection(TargetMode targetMode)
{
	if (base.Card != null)
	{
		TryShowEvokingOrbs();
		base.CardNode?.CardHighlight.AnimFlash();
		TargetType targetType = base.Card.TargetType;
		if ((targetType == TargetType.AnyEnemy || targetType == TargetType.AnyAlly) ? true : false)
		{
			await SingleCreatureTargeting(targetMode, base.Card.TargetType);
		}
		else
		{
			await MultiCreatureTargeting(targetMode);
		}
	}
}
```

## SingleCreatureTargeting

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 215–253 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task SingleCreatureTargeting(TargetMode targetMode, TargetType targetType)
{
	if (_cancellationTokenSource.IsCancellationRequested)
	{
		return;
	}
	CenterCard();
	NTargetManager instance = NTargetManager.Instance;
	instance.Connect(NTargetManager.SignalName.CreatureHovered, _onCreatureHoverCallable);
	instance.Connect(NTargetManager.SignalName.CreatureUnhovered, _onCreatureUnhoverCallable);
	_signalsConnected = true;
	try
	{
		instance.StartTargeting(targetType, base.CardNode, targetMode, () => IsCardInCancelZone() || _cancellationTokenSource.IsCancellationRequested, null);
		Node node = await instance.SelectionFinished();
		if (_cancellationTokenSource.IsCancellationRequested || node == null)
		{
			return;
		}
		Creature target;
		if (!(node is NCreature nCreature))
		{
			if (!(node is NMultiplayerPlayerState nMultiplayerPlayerState))
			{
				throw new ArgumentOutOfRangeException("target", node, null);
			}
			target = nMultiplayerPlayerState.Player.Creature;
		}
		else
		{
			target = nCreature.Entity;
		}
		_target = target;
	}
	finally
	{
		DisconnectTargetingSignals();
	}
}
```

## CenterCard

来源：[src/Core/Nodes/Combat/NCardPlay.cs](../original/src/Core/Nodes/Combat/NCardPlay.cs.txt)，原文件第 160–165 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected void CenterCard()
{
	Vector2 size = _viewport.GetVisibleRect().Size;
	Holder.SetTargetPosition(new Vector2(size.X / 2f, size.Y - Holder.Hitbox.Size.Y * 0.75f / 2f));
	Holder.SetTargetScale(Vector2.One * 0.75f);
}
```

## MultiCreatureTargeting

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 269–295 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task MultiCreatureTargeting(TargetMode targetMode)
{
	bool isShowingTargetingVisuals = false;
	Func<bool> shouldFinishTargeting = ((targetMode == TargetMode.ReleaseMouseToTarget) ? ((Func<bool>)(() => !_isLeftMouseDown)) : ((Func<bool>)(() => _isLeftMouseDown)));
	do
	{
		if (isShowingTargetingVisuals)
		{
			if (!IsCardInPlayZone())
			{
				HideTargetingVisuals();
				isShowingTargetingVisuals = false;
			}
		}
		else if (IsCardInPlayZone())
		{
			ShowMultiCreatureTargetingVisuals();
			isShowingTargetingVisuals = true;
		}
		await LerpToMouse(base.Holder);
	}
	while (!shouldFinishTargeting() && !_cancellationTokenSource.IsCancellationRequested && !IsCardInCancelZone());
	if (!_cancellationTokenSource.IsCancellationRequested && IsCardInCancelZone())
	{
		CancelPlayCard();
	}
}
```

## IsCardInPlayZone

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 317–320 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private bool IsCardInPlayZone()
{
	return _viewport.GetMousePosition().Y < PlayZoneThreshold;
}
```

## IsCardInCancelZone

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 332–340 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private bool IsCardInCancelZone()
{
	_hasLeftCardCancelZoneOnce |= _viewport.GetMousePosition().Y <= CancelZoneThreshold;
	if (_viewport.GetMousePosition().Y > CancelZoneThreshold)
	{
		return _hasLeftCardCancelZoneOnce;
	}
	return false;
}
```

## CancelPlayCard

来源：[src/Core/Nodes/Combat/NCardPlay.cs](../original/src/Core/Nodes/Combat/NCardPlay.cs.txt)，原文件第 125–133 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void CancelPlayCard()
{
	if (!_isTryingToPlayCard)
	{
		ClearTarget();
		Cleanup(isFinished: false);
		OnCancelPlayCard();
	}
}
```

## Cleanup

来源：[src/Core/Nodes/Combat/NCardPlay.cs](../original/src/Core/Nodes/Combat/NCardPlay.cs.txt)，原文件第 139–148 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected void Cleanup(bool isFinished)
{
	HideTargetingVisuals();
	HideEvokingOrbs();
	if (GodotObject.IsInstanceValid(this))
	{
		EmitSignal(SignalName.Finished, isFinished);
		this.QueueFreeSafely();
	}
}
```

## OnCancelPlayCard

来源：[src/Core/Nodes/Combat/NMouseCardPlay.cs](../original/src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)，原文件第 297–304 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
protected override void OnCancelPlayCard()
{
	if (GodotObject.IsInstanceValid(this) && IsInsideTree())
	{
		base.Holder.Hitbox.MouseFilter = Control.MouseFilterEnum.Stop;
		_cancellationTokenSource.Cancel();
	}
}
```

## ReturnHolderToHand

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 427–440 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void ReturnHolderToHand(NHandCardHolder holder)
{
	if (IsAwaitingPlay(holder))
	{
		_holdersAwaitingQueue.Remove(holder);
		holder.Reparent(CardHolderContainer);
		int handInsertIndex = GetHandInsertIndex(holder.CardNode.Model);
		if (handInsertIndex >= 0)
		{
			CardHolderContainer.MoveChildSafely(holder, handInsertIndex);
		}
		holder.SetDefaultTargets();
	}
}
```

## GetHandInsertIndex

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 348–355 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private int GetHandInsertIndex(CardModel card)
{
	IReadOnlyList<CardModel> cards = PileType.Hand.GetPile(card.Owner).Cards;
	List<CardModel> presentCards = (from holder in Holders
		where holder.CardNode?.Model != null
		select holder.CardNode.Model).ToList();
	return HandLayoutHelper.GetInsertIndex(cards, presentCards, card);
}
```

## SetDefaultTargets

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 403–415 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetDefaultTargets()
{
	base.ZIndex = 0;
	IReadOnlyList<NHandCardHolder> activeHolders = _hand.ActiveHolders;
	int num = activeHolders.IndexOf(this);
	int count = activeHolders.Count;
	if (num >= 0)
	{
		SetTargetPosition(HandPosHelper.GetPosition(count, num));
		SetTargetAngle(HandPosHelper.GetAngle(count, num));
		SetTargetScale(HandPosHelper.GetScale(count));
	}
}
```
