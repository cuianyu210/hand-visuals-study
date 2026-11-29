---
layout: page
title: 附录：源码快照
subtitle: 原案例中的 C# 代码、Godot 场景和 Shader 文件。
---

想看看原案例怎样处理手牌布局、鼠标输入和特效，可以查阅下面这些文件。教程配套的 Godot + Rust 工程则放在仓库的 `practice/` 目录。

为了方便在浏览器里查看，每个文件名末尾都加了 `.txt`，内容没有改动。这些文件还依赖原项目中的其他类和资源，不能单独编译或运行。[manifest.json](../manifest.json) 记录来源路径和 SHA-256 校验值。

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
