# 手牌札记 / Hand Notes

一个基于 Jekyll 的中文技术博客，以 Godot 手牌交互为案例学习设计思想。文章聚焦布局、输入、状态转换、动画与视觉反馈；代码只用于解释概念，示例使用简化 C++，不要求读者先看原项目源码。

网站：<https://cuianyu210.github.io/hand-visuals-study/>

自定义主题包含文章分类、可交互的卡牌示意、移动端导航、章节目录、阅读进度、语法高亮与代码复制，不需要 Node 构建步骤或第三方字体。

## 学习路线

1. [从顺序到姿态](reading/01-layout.md)
2. [焦点如何改变整副手牌](reading/02-hover.md)
3. [让当前状态追上目标](reading/03-motion.md)
4. [拖动：一次控制权交接](reading/04-drag.md)
5. [状态、事件与视觉反馈](reading/05-highlight-and-scenes.md)

`original/` 保存 18 个 C#、场景与 Shader 快照，作为可选附录；[manifest.json](manifest.json) 记录来源和 SHA-256。它们依赖原项目中的其他类与资源，不是可独立运行的 Godot 项目。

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
