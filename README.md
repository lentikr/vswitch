# vswitch – 版本切换桌面工具

`vswitch` 是一个基于 Rust + Tauri + React 构建的 Windows 桌面应用，用于在同一套公共资源的不同“功能版本”之间快速切换。应用会读取 `versions/` 目录下的各版本快照，将当前执行目录中的文件整体迁回对应版本仓库，并将目标版本的差异文件复制到工作目录。

> ⚠️ 当前应用仅在 Windows 上开发与测试，通过 MSVC toolchain 构建。

---

## 功能概览

- GUI 界面：查看当前版本、选择目标版本、一键切换。
- 文件夹整体切换：版本目录中的顶层条目（文件或文件夹）会被整体剪切/复制，避免残留空目录。
- 状态记录：`versions/state.json` 保留当前版本号，供下次启动时恢复。
- 配置最少：运行时只需保证 `vswitch.exe` 同目录存在 `versions/`。

---

## 目录结构

```
vswither/
├── frontend/          # React + Vite 前端
├── src-tauri/         # Tauri 后端（Rust）
└── unicode.py         # unicode转换工具
```

> `versions/` 不会被项目自动创建；若缺失，程序会给出错误提示并保持原状。

---

## 准备版本目录

```
vswitch.exe
versions/
  state.json             # {"current":"版本名"}，用于记录当前版本
  1/
    config/app.json
    ...
  2/
    ...
```

- **state.json**：可在首次切换后自动生成，或手动创建，格式如下：
  ```json
  { "current": "1" }
  ```