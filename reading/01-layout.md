---
layout: page
title: 01 布局与位置表
chapter: 1
subtitle: 从牌数与索引出发，读懂手牌扇形排列的位置、角度与缩放。
category: 布局
---

先打开完整的 [HandPosHelper.cs](../original/src/Core/Helpers/HandPosHelper.cs.txt)。`_cardPositionData` 保存每种牌数下各张牌的位置，`_cardAngleData` 保存角度，两个数组按 `handSize - 1`、`cardIndex` 查询。

例如五张牌的位置为 `(-340,10)、(-170,-30)、(0,-50)、(170,-30)、(340,10)`，角度为 `-8、-4、0、4、8` 度。Godot 2D 的 Y 轴向下，所以中间牌的 Y 更小、位置更高。

基础缩放字段为 `0.8`。`GetScale` 中的 switch 表达式保留导出原文，阅读时关注牌数与缩放系数的关系；若做可运行版本，需要检查其表达式类型和括号。

下面的 `RefreshLayout` 是布局入口。先读默认位置、缩放、角度的设置，再读 `num`（悬停牌索引）对应的分支。手牌没有可见卡牌时会直接返回。

## GetPosition

来源：[src/Core/Helpers/HandPosHelper.cs](../original/src/Core/Helpers/HandPosHelper.cs.txt)，原文件第 122–133 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public static Vector2 GetPosition(int handSize, int cardIndex)
{
	if (handSize - 1 >= _cardPositionData.Length)
	{
		throw new ArgumentOutOfRangeException($"Hand size {handSize} is greater than {_cardPositionData.Length + 1}!");
	}
	if (cardIndex >= _cardPositionData[handSize - 1].Length)
	{
		throw new ArgumentOutOfRangeException($"Card index {cardIndex} is greater than {_cardPositionData[handSize - 1].Length}!");
	}
	return _cardPositionData[handSize - 1][cardIndex];
}
```

## GetAngle

来源：[src/Core/Helpers/HandPosHelper.cs](../original/src/Core/Helpers/HandPosHelper.cs.txt)，原文件第 142–153 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public static float GetAngle(int handSize, int cardIndex)
{
	if (handSize - 1 >= _cardPositionData.Length)
	{
		throw new ArgumentOutOfRangeException($"Hand size {handSize} is greater than {_cardPositionData.Length + 1}!");
	}
	if (cardIndex >= _cardPositionData[handSize - 1].Length)
	{
		throw new ArgumentOutOfRangeException($"Card index {cardIndex} is greater than {_cardPositionData[handSize - 1].Length}!");
	}
	return _cardAngleData[handSize - 1][cardIndex];
}
```

## GetScale

来源：[src/Core/Helpers/HandPosHelper.cs](../original/src/Core/Helpers/HandPosHelper.cs.txt)，原文件第 160–171 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
public static Vector2 GetScale(int handSize)
{
	return _baseScale * handSize switch
	{
		8 => 0.95f, 
		9 => 0.9f, 
		10 => 0.85f, 
		11 => 0.8f, 
		12 => 0.75f, 
		_ => 1f, 
	};
}
```

## RefreshLayout

来源：[src/Core/Nodes/Combat/NPlayerHand.cs](../original/src/Core/Nodes/Combat/NPlayerHand.cs.txt)，原文件第 454–519 行。以下是原方法逐行摘录，仅去掉最外层一级缩进。

```csharp
private void RefreshLayout()
{
	int count = ActiveHolders.Count;
	if (count <= 0)
	{
		return;
	}
	int handSize = count;
	Vector2 scale = HandPosHelper.GetScale(count);
	int num = -1;
	if (FocusedHolder != null)
	{
		num = ActiveHolders.IndexOf<NHandCardHolder>(FocusedHolder);
	}
	for (int i = 0; i < count; i++)
	{
		int cardIndex = i;
		Vector2 position = HandPosHelper.GetPosition(handSize, cardIndex);
		if (num > -1)
		{
			float num2 = Mathf.Lerp(100f, 0f, Mathf.Min(1f, (float)Mathf.Abs(num - i) / 4f));
			position += Vector2.Left * Mathf.Sign(num - i) * num2;
		}
		NHandCardHolder nHandCardHolder = ActiveHolders[i];
		if (num == i)
		{
			nHandCardHolder.SetAngleInstantly(0f);
			nHandCardHolder.SetScaleInstantly(Vector2.One);
			position.Y = (0f - nHandCardHolder.Hitbox.Size.Y) * 0.5f + 2f;
			if (_isDisabled)
			{
				position -= _disablePosition;
			}
			nHandCardHolder.Position = new Vector2(nHandCardHolder.Position.X, position.Y);
			nHandCardHolder.SetTargetPosition(position);
		}
		else
		{
			nHandCardHolder.SetTargetPosition(position);
			nHandCardHolder.SetTargetScale(scale);
			nHandCardHolder.SetTargetAngle(HandPosHelper.GetAngle(handSize, cardIndex));
		}
		nHandCardHolder.Hitbox.MouseFilter = (MouseFilterEnum)(HasDraggedHolder ? 2 : 0);
		NodePath path;
		if (i <= 0)
		{
			IReadOnlyList<NHandCardHolder> activeHolders = ActiveHolders;
			path = activeHolders[activeHolders.Count - 1].GetPath();
		}
		else
		{
			path = ActiveHolders[i - 1].GetPath();
		}
		nHandCardHolder.FocusNeighborLeft = path;
		nHandCardHolder.FocusNeighborRight = ((i < ActiveHolders.Count - 1) ? ActiveHolders[i + 1].GetPath() : ActiveHolders[0].GetPath());
		nHandCardHolder.FocusNeighborBottom = nHandCardHolder.GetPath();
		if (HasDraggedHolder && i >= _draggedHolderIndex)
		{
			nHandCardHolder.SetIndexLabel(i + 2);
		}
		else
		{
			nHandCardHolder.SetIndexLabel(i + 1);
		}
	}
}
```
