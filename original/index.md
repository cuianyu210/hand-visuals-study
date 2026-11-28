---
layout: page
title: 源码快照
subtitle: 18 份相关代码与场景文件，与阅读笔记中的实现逐一对照。
---

以下文件是提取时的原始快照，统一追加 `.txt` 后缀以避免被 Godot 或 .NET 当作项目源文件导入。内容保留原样，不能独立编译或运行。

## Helpers

- [HandPosHelper.cs](src/Core/Helpers/HandPosHelper.cs.txt)
- [HandLayoutHelper.cs](src/Core/Helpers/HandLayoutHelper.cs.txt)

## Cards

- [NCard.cs](src/Core/Nodes/Cards/NCard.cs.txt)
- [NCardHighlight.cs](src/Core/Nodes/Cards/NCardHighlight.cs.txt)
- [NCardHolder.cs](src/Core/Nodes/Cards/Holders/NCardHolder.cs.txt)
- [NCardHolderHitbox.cs](src/Core/Nodes/Cards/Holders/NCardHolderHitbox.cs.txt)
- [NHandCardHolder.cs](src/Core/Nodes/Cards/Holders/NHandCardHolder.cs.txt)

## Combat

- [NCardPlay.cs](src/Core/Nodes/Combat/NCardPlay.cs.txt)
- [NMouseCardPlay.cs](src/Core/Nodes/Combat/NMouseCardPlay.cs.txt)
- [NPlayerHand.cs](src/Core/Nodes/Combat/NPlayerHand.cs.txt)
- [NTargetingArrow.cs](src/Core/Nodes/Combat/NTargetingArrow.cs.txt)
- [NTargetManager.cs](src/Core/Nodes/Combat/NTargetManager.cs.txt)

## Godot Extensions

- [NodeUtil.cs](src/Core/Nodes/GodotExtensions/NodeUtil.cs.txt)

## Scenes and Shaders

- [player_hand.tscn](scenes/combat/player_hand.tscn.txt)
- [hand_card_holder.tscn](scenes/cards/holders/hand_card_holder.tscn.txt)
- [card.tscn](scenes/cards/card.tscn.txt)
- [target_manager.tscn](scenes/ui/target_manager.tscn.txt)
- [card_ripple.gdshader](shaders/card_ripple.gdshader.txt)

[返回首页](../index.html) · [查看快照校验清单](../manifest.json)
