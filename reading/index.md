---
layout: page
title: 阅读章节
subtitle: 五篇阅读笔记，从布局与交互一路读到动效和场景结构。
---

按顺序阅读五篇说明：

1. [01 布局与位置表](01-layout.html)
2. [02 悬停与邻牌让位](02-hover.html)
3. [03 平滑动画](03-motion.html)
4. [04 拖动与取消](04-drag.html)
5. [05 高亮与场景结构](05-highlight-and-scenes.html)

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

## 对照源码

[源码档案](../original/index.html) 保留 18 份源文件快照；[manifest.json](../manifest.json) 记录来源与 SHA-256 校验值。

这些文件用于阅读和比对，依赖原项目的其他类与资源，不能单独编译或运行。
