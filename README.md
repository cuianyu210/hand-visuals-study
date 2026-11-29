# 手牌札记 / Hand Notes

Godot 与 Rust 手牌交互 Cookbook，记录布局、悬停、动画、拖动和视觉反馈的常见做法。

网站：<https://cuianyu210.github.io/hand-visuals-study/>

## 条目

- [手牌的扇形排列](reading/01-layout.md)
- [悬停抬牌与邻牌让位](reading/02-hover.md)
- [平滑移动与目标追踪](reading/03-motion.md)
- [拖动、取消与出牌](reading/04-drag.md)
- [可用描边与事件闪光](reading/05-highlight-and-scenes.md)
- [卡牌姿态与坐标](reading/00-first-card.md)

## 网站内容

`reading/` 保存条目正文，`_data/chapters.yml` 保存分类、摘要与排序。页面布局、样式和交互分别位于 `_layouts/`、`assets/css/site.css` 与 `assets/js/site.js`。

`original/` 保存 18 个原案例的 C#、场景与 Shader 快照；[manifest.json](manifest.json) 记录来源和 SHA-256。这些文件依赖原项目中的其他类与资源，不能独立运行。`.gitattributes` 保留它们的换行符。

`practice/` 与 `assets/downloads/` 是仓库保留的演示资料，不参与网站发布。

## 本地预览与发布

安装 Ruby 与 Bundler 后，在仓库根目录运行：

```sh
bundle install
bundle exec jekyll serve
```

打开 `http://127.0.0.1:4000/hand-visuals-study/`。

GitHub Pages 使用 `main` 分支根目录的 Jekyll 配置发布。
