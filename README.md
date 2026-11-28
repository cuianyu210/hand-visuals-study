# 手牌视觉效果代码阅读站

这是一个可部署到 GitHub Pages 的静态阅读站，整理手牌扇形布局、悬停让位、动画、拖动出牌和高亮效果。

## 阅读顺序

1. [布局与位置表](reading/01-layout.md)
2. [悬停与邻牌让位](reading/02-hover.md)
3. [平滑动画](reading/03-motion.md)
4. [拖动与取消](reading/04-drag.md)
5. [高亮与场景结构](reading/05-highlight-and-scenes.md)

`original/` 保存 18 个相关源文件快照；[manifest.json](manifest.json) 记录来源和 SHA-256。资料仍依赖原项目中的其他类与美术资源，不是可独立运行的 Godot 项目。

## 发布到 GitHub Pages

在仓库的 **Settings → Pages** 中，将构建来源设为 **Deploy from a branch**，选择发布分支和 `/(root)`。根目录的 `_config.yml`、`index.md` 与 `reading/` 页面由 GitHub Pages 的 Jekyll 构建。

本地预览需安装 Ruby、Bundler 和 Jekyll，然后在仓库根目录运行 `jekyll serve`。
