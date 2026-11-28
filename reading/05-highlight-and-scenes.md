---
layout: page
title: 05 高亮与场景结构
chapter: 5
subtitle: 连接高亮脚本、Shader 与场景层级，理解手牌的视觉反馈。
category: 视觉
---

`UpdateCard` 根据可出牌状态及特殊条件选择高亮颜色，调用 `NCardHighlight.AnimShow / AnimHide`。高亮脚本通过 Tween 改变 shader 的 `width` 参数。`Flash` 是另一层独立的闪光，用于费用、升级等变化时的反馈。

完整 shader：[card_ripple.gdshader](../original/shaders/card_ripple.gdshader.txt)。配套材质、SDF 纹理路径和参数在 [card.tscn](../original/scenes/cards/card.tscn.txt) 中，单独复制 shader 并不能复原完整边框效果。

## 场景坐标与层级

```text
PlayerHand                        NPlayerHand，全屏 Control
  CardHolderContainer             Control，锚点在底部中央
    HandCardHolder                NHandCardHolder，运行时创建
      Hitbox                      以原点为中心的 300 × 422 区域
      Flash                       闪光贴图
      HandIndex                   手牌序号
      Card                        NCard，运行时添加
        CardContainer             卡面、阴影和 Highlight 等

拖动中：HandCardHolder 改挂到 PlayerHand 下。
```

布局表的坐标相对于底部中央的容器。Holder 的 Hitbox 范围为 X = -150…150、Y = -211…211，围绕本地原点摆放。复现时需要让布局坐标、卡面中心和鼠标区域使用一致的坐标约定。

- [player_hand.tscn](../original/scenes/combat/player_hand.tscn.txt)：底部中央锚点、选择卡牌的容器。
- [hand_card_holder.tscn](../original/scenes/cards/holders/hand_card_holder.tscn.txt)：命中区域、闪光和序号。
- [card.tscn](../original/scenes/cards/card.tscn.txt)：卡面、阴影、高亮材质。
- [target_manager.tscn](../original/scenes/ui/target_manager.tscn.txt)：目标选择相关节点。
- [NCard.cs](../original/src/Core/Nodes/Cards/NCard.cs.txt)：卡面费用、描述等显示；学习手牌运动时可以后读。

## UpdateCard

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 360–388 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void UpdateCard()
{
	if (!IsNodeReady() || base.CardNode == null)
	{
		return;
	}
	base.CardNode.UpdateVisuals(PileType.Hand, CardPreviewMode.Normal);
	if (!CombatManager.Instance.IsInProgress)
	{
		return;
	}
	if (base.CardNode.Model.CanPlay() || ShouldGlowRed || ShouldGlowGold)
	{
		base.CardNode.CardHighlight.AnimShow();
		base.CardNode.CardHighlight.Modulate = NCardHighlight.playableColor;
		if (ShouldGlowRed)
		{
			base.CardNode.CardHighlight.Modulate = NCardHighlight.red;
		}
		else if (ShouldGlowGold)
		{
			base.CardNode.CardHighlight.Modulate = NCardHighlight.gold;
		}
	}
	else
	{
		base.CardNode.CardHighlight.AnimHide();
	}
}
```

## AnimShow

来源：[src/Core/Nodes/Cards/NCardHighlight.cs](../original/src/Core/Nodes/Cards/NCardHighlight.cs.txt)，原文件第 24–29 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void AnimShow()
{
	_curTween?.Kill();
	_curTween = CreateTween();
	_curTween.TweenMethod(Callable.From<float>(SetShaderParameter), GetShaderParameter(), 0.075f, 0.5).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
}
```

## AnimHide

来源：[src/Core/Nodes/Cards/NCardHighlight.cs](../original/src/Core/Nodes/Cards/NCardHighlight.cs.txt)，原文件第 31–36 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void AnimHide()
{
	_curTween?.Kill();
	_curTween = CreateTween();
	_curTween.TweenMethod(Callable.From<float>(SetShaderParameter), GetShaderParameter(), 0.0, 0.5);
}
```

## AnimFlash

来源：[src/Core/Nodes/Cards/NCardHighlight.cs](../original/src/Core/Nodes/Cards/NCardHighlight.cs.txt)，原文件第 44–50 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void AnimFlash()
{
	_curTween?.Kill();
	_curTween = CreateTween();
	_curTween.TweenMethod(Callable.From<float>(SetShaderParameter), GetShaderParameter(), 0.15f, 0.1);
	_curTween.TweenMethod(Callable.From<float>(SetShaderParameter), 0.15f, 0.075f, 0.35).SetEase(Tween.EaseType.Out).SetTrans(Tween.TransitionType.Cubic);
}
```

## GetShaderParameter

来源：[src/Core/Nodes/Cards/NCardHighlight.cs](../original/src/Core/Nodes/Cards/NCardHighlight.cs.txt)，原文件第 52–55 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private float GetShaderParameter()
{
	return _shaderMaterial.GetShaderParameter(_shaderParameterWidth).AsSingle();
}
```

## SetShaderParameter

来源：[src/Core/Nodes/Cards/NCardHighlight.cs](../original/src/Core/Nodes/Cards/NCardHighlight.cs.txt)，原文件第 57–60 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void SetShaderParameter(float val)
{
	_shaderMaterial.SetShaderParameter(_shaderParameterWidth, val);
}
```

## Flash

来源：[src/Core/Nodes/Cards/Holders/NHandCardHolder.cs](../original/src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)，原文件第 417–436 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public void Flash()
{
	if (GodotObject.IsInstanceValid(_flash))
	{
		_flash.Scale = Vector2.One;
		_flash.Modulate = NCardHighlight.playableColor;
		if (ShouldGlowGold)
		{
			_flash.Modulate = NCardHighlight.gold;
		}
		else if (ShouldGlowRed)
		{
			_flash.Modulate = NCardHighlight.red;
		}
		_flashTween?.Kill();
		_flashTween = CreateTween();
		_flashTween.TweenProperty(_flash, "modulate:a", 0.6, 0.15);
		_flashTween.TweenProperty(_flash, "modulate:a", 0, 0.3);
	}
}
```
