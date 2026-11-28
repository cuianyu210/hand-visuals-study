---
layout: page
title: 手牌视觉效果代码阅读
---

这份资料拆解手牌的扇形排列、悬停抬高与邻牌让位、平滑过渡、拖动出牌和边框高亮。按顺序阅读说明，再打开对应的完整源文件快照。

## 阅读章节

1. [布局与位置表](reading/01-layout.html)：牌数和索引怎样转换为位置、角度和缩放。
2. [悬停与邻牌让位](reading/02-hover.html)：鼠标进入后，怎样通知手牌并刷新布局。
3. [平滑动画](reading/03-motion.html)：位置、旋转和缩放怎样逐帧逼近目标。
4. [拖动与取消](reading/04-drag.html)：怎样脱离手牌布局、跟随鼠标、选择目标和返回手牌。
5. [高亮与场景结构](reading/05-highlight-and-scenes.html)：边框高亮、闪光、坐标原点和鼠标命中区域。

## 代码如何协作

```text
Hitbox / NCardHolder 接收鼠标进入与离开
  → NHandCardHolder 发出 HolderFocused / HolderUnfocused
    → NPlayerHand 记录 FocusedHolder 并调用 RefreshLayout
      → HandPosHelper 查位置和角度表
      → 按悬停索引调整抬高、放大及左右让位
      → NHandCardHolder 的 SetTarget... 更新目标
        → AnimPosition / AnimAngle / AnimScale 逐帧插值

按下手牌 → NPlayerHand.StartCardPlay
  → Reparent 到 PlayerHand，交由 NMouseCardPlay 控制
  → 拖动跟随 / 进入目标选择 / 取消或尝试出牌
  → 取消时 ReturnHolderToHand → RefreshLayout
```

## 文件

- [阅读章节目录](reading/index.html)：五篇中文说明和关键方法原文。
- [源码快照目录](original/index.html)：18 个相关源码与场景快照，统一追加 `.txt` 后缀。
- [`manifest.json`](manifest.json)：来源路径、快照路径和 SHA-256 校验值。

快照保留导出时的内容，没有修正或补齐依赖。它们用于阅读和比对，不能单独编译或运行。
