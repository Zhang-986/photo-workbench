# Photo Workbench

一个以 Rust 开发的原生 Windows 照片工作台，目标是简化照片导入、批量 AI 处理和精修导出的流程。

目前处于原型准备阶段，尚无可运行版本。

## 第一阶段

- 导入本地照片。
- 以缩略图浏览照片。
- 查看单张照片预览。
- 测量启动时间、空闲内存和照片加载后的内存占用。

计划使用 Rust 和 GPUI，不使用 WebView 或 Electron。先验证原生界面的性能与操作流程，再接入 AI 服务。

## 设计原则

- 界面直接进入照片工作区，保持简洁。
- 按需加载预览，限制图片缓存和处理并发。
- 原型不修改或删除原片。
- 不将照片、API 密钥或本机配置提交到仓库。

视觉设计参考 [Gemini Frontend Design](https://github.com/google-gemini/demolab/blob/main/skills/gemini-frontend-design/SKILL.md)，将其布局、字体、配色和交互原则用于原生界面。

## 开源许可

项目自有代码使用 [MIT License](LICENSE)。第三方依赖保留各自的许可证。本项目不复制 Argus 的实现代码。
