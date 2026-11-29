---
layout: page
title: 附录：源码快照
subtitle: 原项目的 C#、场景与 Shader 资料，保留用于溯源和核对。
---

这里保存原案例的 C#、场景与 Shader 文件，便于核对布局、输入与视觉反馈的实现。教程的 Godot + Rust 实操工程位于仓库的 `practice/` 目录。

快照统一追加 `.txt` 后缀，内容保留原样，依赖原项目的其他类和资源，不能独立编译或运行。[manifest.json](../manifest.json) 记录来源路径和 SHA-256 校验值。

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
