---
layout: page
title: 03 平滑动画
chapter: 3
subtitle: 拆解逐帧插值，让位置、角度与缩放平滑地接近目标。
category: 动效
---

`SetTargetPosition / SetTargetAngle / SetTargetScale` 负责更新目标，取消同属性上一次动画，再启动新的异步循环。循环每帧插值，接近目标时直接对齐并退出。

位置、角度、缩放分别使用 `delta * 7`、`delta * 10`、`delta * 8` 作为插值权重。这种实现每帧消除剩余差值的一部分，没有固定的完成时长；手牌整体进出场则使用有固定时长的 Tween。

`SetAngleInstantly / SetScaleInstantly` 先取消旧动画再直接赋值。它们用于悬停、拖动等需要立即切换的状态。

`AnimPosition` 还包含命中区域的启用逻辑：抽到手牌、距离仍很远时暂时禁用 Hitbox，靠近目标后恢复。异步等待辅助方法可查 [NodeUtil.cs](../original/src/Core/Nodes/GodotExtensions/NodeUtil.cs.txt)。

若自己实现简化 Demo，可以把“目标位置、目标角度、目标缩放”保存在卡牌节点，在 `_Process(delta)` 中统一更新；这是移植建议，不是本包对原代码的改写。

## SetTargetPosition

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 223–229 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetTargetPosition(Vector2 position)
{
	_targetPosition = position;
	_positionCancelToken?.Cancel();
	_positionCancelToken = new CancellationTokenSource();
	TaskHelper.RunSafely(AnimPosition(_positionCancelToken));
}
```

## SetTargetAngle

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 211–217 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetTargetAngle(float angle)
{
	_targetAngle = angle;
	_angleCancelToken?.Cancel();
	_angleCancelToken = new CancellationTokenSource();
	TaskHelper.RunSafely(AnimAngle(_angleCancelToken));
}
```

## SetTargetScale

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 236–242 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetTargetScale(Vector2 scale)
{
	_targetScale = scale;
	_scaleCancelToken?.Cancel();
	_scaleCancelToken = new CancellationTokenSource();
	TaskHelper.RunSafely(AnimScale(_scaleCancelToken));
}
```

## SetAngleInstantly

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 248–252 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetAngleInstantly(float setAngle)
{
	_angleCancelToken?.Cancel();
	base.RotationDegrees = setAngle;
}
```

## SetScaleInstantly

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 258–262 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void SetScaleInstantly(Vector2 setScale)
{
	_scaleCancelToken?.Cancel();
	base.Scale = setScale;
}
```

## StopAnimations

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 267–272 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void StopAnimations()
{
	_angleCancelToken?.Cancel();
	_positionCancelToken?.Cancel();
	_scaleCancelToken?.Cancel();
}
```

## AnimPosition

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 317–338 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task AnimPosition(CancellationTokenSource cancelToken)
{
	while (!cancelToken.IsCancellationRequested)
	{
		base.Position = base.Position.Lerp(_targetPosition, (float)GetProcessDeltaTime() * 7f);
		float num = Mathf.Abs(base.Position.X - _targetPosition.X);
		if (!base.Hitbox.IsEnabled && num < 200f)
		{
			base.Hitbox.SetEnabled(enabled: true);
		}
		if (base.Position.DistanceSquaredTo(_targetPosition) < 1f)
		{
			base.Position = _targetPosition;
			return;
		}
		await this.AwaitProcessFrameNonThrowing(cancelToken);
	}
	if (this.IsValid() && !base.Hitbox.IsEnabled && base.Position.DistanceSquaredTo(_targetPosition) < 200f)
	{
		base.Hitbox.SetEnabled(enabled: true);
	}
}
```

## AnimAngle

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 279–291 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task AnimAngle(CancellationTokenSource cancelToken)
{
	while (!cancelToken.IsCancellationRequested)
	{
		base.RotationDegrees = Mathf.Lerp(base.RotationDegrees, _targetAngle, (float)GetProcessDeltaTime() * 10f);
		if (Mathf.Abs(base.RotationDegrees - _targetAngle) < 0.1f)
		{
			base.RotationDegrees = _targetAngle;
			break;
		}
		await this.AwaitProcessFrameNonThrowing(cancelToken);
	}
}
```

## AnimScale

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 298–310 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private async Task AnimScale(CancellationTokenSource cancelToken)
{
	while (!cancelToken.IsCancellationRequested)
	{
		base.Scale = base.Scale.Lerp(_targetScale, (float)GetProcessDeltaTime() * 8f);
		if (Mathf.Abs(_targetScale.X - base.Scale.X) < 0.002f)
		{
			base.Scale = _targetScale;
			break;
		}
		await this.AwaitProcessFrameNonThrowing(cancelToken);
	}
}
```

## AnimIn

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 942–948 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void AnimIn()
{
	_animOutTween?.Kill();
	_animEnableTween?.Kill();
	_animInTween = CreateTween();
	_animInTween.TweenProperty(this, "position", _showPosition, 0.800000011920929).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Expo);
}
```

## AnimOut

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 953–960 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void AnimOut()
{
	CancelHandSelectionIfNecessary();
	_animInTween?.Kill();
	_animEnableTween?.Kill();
	_animOutTween = CreateTween();
	_animOutTween.TweenProperty(this, "position", _hidePosition, 0.800000011920929).SetEase(Tween.EaseType.In).SetTrans(Tween.TransitionType.Back);
}
```

## AnimDisable

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 965–975 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void AnimDisable()
{
	if (!_isDisabled)
	{
		_animEnableTween = CreateTween().SetParallel();
		_animEnableTween.TweenProperty(this, "position", _disablePosition, 0.2).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
		_animEnableTween.TweenProperty(this, "modulate", _disableModulate, 0.2).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
		_isDisabled = true;
		DisableControllerNavigation();
	}
}
```

## AnimEnable

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 980–991 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void AnimEnable()
{
	if (_isDisabled)
	{
		_animEnableTween = CreateTween().SetParallel();
		_animEnableTween.TweenProperty(this, "position", _showPosition, 0.2).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
		_animEnableTween.TweenProperty(this, "modulate", Colors.White, 0.2).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
		_isDisabled = false;
		EnableControllerNavigation();
		DefaultFocusedControl.TryGrabFocus();
	}
}
```
