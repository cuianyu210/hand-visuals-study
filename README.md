# 手牌札记 / Hand Notes

一个基于 Jekyll 的中文技术博客，用 Godot + Rust 逐步制作手牌界面。读者从一张静止的牌开始，在同一份工程里完成布局、悬停、动画、拖动和出牌反馈。

网站：<https://cuianyu210.github.io/hand-visuals-study/>

## 制作路线

0. [让第一张牌出现在屏幕上](reading/00-first-card.md)
1. [从顺序到姿态](reading/01-layout.md)
2. [焦点如何改变整副手牌](reading/02-hover.md)
3. [让当前状态追上目标](reading/03-motion.md)
4. [拿起一张牌，再把它放回去](reading/04-drag.md)
5. [让出牌结果看得见](reading/05-highlight-and-scenes.md)

`practice/` 是可运行的 Godot + Rust 工程，默认停在第 0 步。运行说明见 [practice/README.md](practice/README.md)，每章完整对照文件位于 `practice/checkpoints/`。

`original/` 保存 18 个原案例的 C#、场景与 Shader 快照；[manifest.json](manifest.json) 记录来源和 SHA-256。它们依赖原项目的其他类与资源，与实操工程分开保存。

## 修改和验证

- `reading/`：教程正文；修改代码示例时同步对应 `practice/checkpoints/` 文件。
- `_data/chapters.yml`：首页摘要、分类、成果说明与章节顺序。
- `_layouts/`、`assets/css/site.css`、`assets/js/site.js`：网站布局和交互。
- `practice/rust/src/lesson.rs`：下载起步版，必须保留第 0 步。

在 `practice/rust` 目录运行 `cargo test --locked` 验证布局、焦点、运动、出牌和反馈。引擎交互检查见 `practice/tests/engine-smoke.gd` 与工程 README。

修改实操工程后，在仓库根目录执行 `python tools/package-practice.py`，更新网站下载包。脚本只打包源码与对照文件，排除 Rust 编译产物和 Godot 缓存。

`.gitattributes` 保留原案例源码快照的换行符，避免破坏校验值。

## 本地预览与发布

安装 Ruby 与 Bundler 后，在仓库根目录运行：

```sh
bundle install
bundle exec jekyll serve
```

打开 `http://127.0.0.1:4000/hand-visuals-study/`。

GitHub Pages 使用 `main` 分支根目录的 Jekyll 配置发布。推送后检查部署结果和线上内容；本地替代渲染不能代替正式 Jekyll 构建。
