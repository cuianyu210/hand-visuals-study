# 手牌札记 / Hand Notes

一个基于 Jekyll 的中文技术博客，整理手牌扇形布局、悬停让位、动画、拖动出牌和高亮效果。

网站：<https://cuianyu210.github.io/hand-visuals-study/>

自定义主题包含文章分类、可交互的卡牌示意、移动端导航、章节目录、阅读进度、语法高亮与代码复制，不需要 Node 构建步骤或第三方字体。

## 阅读顺序

1. [布局与位置表](reading/01-layout.md)
2. [悬停与邻牌让位](reading/02-hover.md)
3. [平滑动画](reading/03-motion.md)
4. [拖动与取消](reading/04-drag.md)
5. [高亮与场景结构](reading/05-highlight-and-scenes.md)

`original/` 保存 18 个相关源文件快照；[manifest.json](manifest.json) 记录来源和 SHA-256。资料仍依赖原项目中的其他类与美术资源，不是可独立运行的 Godot 项目。

## 发布到 GitHub Pages

在仓库的 **Settings → Pages** 中，将构建来源设为 **Deploy from a branch**，选择发布分支和 `/(root)`。根目录的 `_config.yml`、`index.md` 与 `reading/` 页面由 GitHub Pages 的 Jekyll 构建。

## 本地预览

安装 Ruby 与 Bundler 后，在仓库根目录运行：

```sh
bundle install
bundle exec jekyll serve
```

打开 `http://127.0.0.1:4000/hand-visuals-study/`。

## 修改页面

- `_data/chapters.yml`：首页的文章摘要、分类与系列顺序。
- `_layouts/`：首页、文章及公共页面结构。
- `assets/css/site.css` 与 `assets/js/site.js`：视觉样式和页面交互。
- `reading/`：Markdown 文章正文。
- `.gitattributes`：保持源码快照的原始换行符，确保下载文件匹配 `manifest.json` 的校验值。

推送到 `main` 后，GitHub Pages 构建并发布更新。
