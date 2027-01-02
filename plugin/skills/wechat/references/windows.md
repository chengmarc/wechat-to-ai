# Windows

## 命令写法

用 PowerShell 运行，`CORE` 替换为 `& "$env:CLAUDE_PLUGIN_ROOT\windows\core.exe"`，例如：

```powershell
& "$env:CLAUDE_PLUGIN_ROOT\windows\core.exe" preflight
```

### 被权限提示拦住时

不要改用 Bash 重写（`&` 与 `$env:` 在 Bash 下不成立），而是告诉用户：「这个插件的命令要用 PowerShell 跑，
请在权限提示里选『允许』（有『始终允许』就选它）。」获准后从第 1 步重新开始。

### `CLAUDE_PLUGIN_ROOT` 为空时

在 Claude Code 以外的 AI 工具里通常如此。它指插件根目录，即 `SKILL.md` 往上两级、同时含有 `skills`、`macos`、
`windows` 的目录；按 `INSTALL.md` 安装的，就是 `~/.wechat-to-ai/plugin`。确认目录存在后，在**每条**命令开头
设好它（多数工具不会在命令之间保留变量）：

```powershell
$env:CLAUDE_PLUGIN_ROOT = "$HOME\.wechat-to-ai\plugin"; & "$env:CLAUDE_PLUGIN_ROOT\windows\core.exe" preflight
```

让用户在自己终端里运行的命令，直接写出完整路径。

## 刷新数据

用 `setup`：它从已登录的微信进程里现场恢复账号方案并重建数据库。方案只在内存里、不落盘。

### 1. 确认前置条件

微信正在运行且已登录。无需管理员权限。

### 2. 告诉用户

> 我先刷新一下数据：从你已登录的微信里重建可读数据库。保持微信登录即可，无需操作，稍等片刻。

### 3. 运行

**后台运行**（`run_in_background`），等完成通知：

```powershell
& "$env:CLAUDE_PLUGIN_ROOT\windows\core.exe" setup
```
