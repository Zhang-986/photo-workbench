# Photo Workbench

一个以 Rust 开发的原生 Windows 照片工作台，目标是简化照片导入、批量 AI 处理和精修导出的流程。

目前提供可运行的 Windows 原生 demo：添加照片、缩略图列表和单张预览。

## 使用

- 点击“添加照片”选择 JPG / PNG，或拖入文件、文件夹。
- 点击左侧照片切换预览。一次最多 200 张，文件夹只读取第一层。
- 原片只读取，不移动、不修改；关闭程序后不保留本次列表。
- 暂不支持 RAW、AI 处理、编辑和导出。

使用 Rust 和 GPUI，不使用 WebView 或 Electron。列表按可见行绘制，后台串行解码，预览最长边 1800 像素；这不是原尺寸画质检查工具。大于 12000 像素边长或超出解码内存限制的图片会显示失败。

## 编译

Windows x64，需要 Rust MSVC 工具链、Visual Studio C++ Build Tools 和 Windows SDK。在开发者终端执行：

```powershell
cargo test
cargo build --release
.\target\release\photo-workbench.exe
```

也可以把图片路径作为启动参数传入。可执行文件位于 `target/release/photo-workbench.exe`。

## 设计原则

- 界面直接进入照片工作区，保持简洁。
- 按需加载预览，限制图片缓存和处理并发。
- 原型不修改或删除原片。
- 不将照片、API 密钥或本机配置提交到仓库。

视觉设计参考 [Gemini Frontend Design](https://github.com/google-gemini/demolab/blob/main/skills/gemini-frontend-design/SKILL.md)，将其布局、字体、配色和交互原则用于原生界面。

## 开源许可

项目自有代码使用 [MIT License](LICENSE)。第三方依赖保留各自的许可证。本项目不复制 Argus 的实现代码。
