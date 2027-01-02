# macOS

## 命令写法

用 Bash 运行，`CORE` 替换为 `"$CLAUDE_PLUGIN_ROOT/macos/core"`，例如：

```bash
"$CLAUDE_PLUGIN_ROOT/macos/core" preflight
```

### `CLAUDE_PLUGIN_ROOT` 为空时

在 Claude Code 以外的 AI 工具里通常如此。它指插件根目录，即 `SKILL.md` 往上两级、同时含有 `skills`、`macos`、
`windows` 的目录；按 `INSTALL.md` 安装的，就是 `~/.wechat-to-ai/plugin`。确认目录存在后，在**每条**命令开头
设好它（多数工具不会在命令之间保留变量）：

```bash
export CLAUDE_PLUGIN_ROOT="$HOME/.wechat-to-ai/plugin"; "$CLAUDE_PLUGIN_ROOT/macos/core" preflight
```

让用户在自己终端里运行的命令，直接写出完整路径。

## 刷新数据

用 `capture-setup`，不要直接跑 `setup`：macOS 的微信不会把账号方案留在可扫描的内存里。`capture-setup` 在微信派生
密钥时断在 CommonCrypto 的 `CCKeyDerivationPBKDF` 上读出根方案，再以用户本人身份自动接着跑 `setup`
（输出目录因此归用户所有，不归 root）。

### 1. 确认前置条件

| 条件 | 检查 | 不满足时 |
|---|---|---|
| 已装 lldb | `xcode-select -p` 能输出路径 | 请用户运行 `xcode-select --install` |
| 已关闭 SIP | `csrutil status` 显示 disabled | 说明关闭 SIP 会降低系统安全性，由用户自己决定并操作 |
| 有管理员密码 | — | 无法继续 |

### 2. 告诉用户

> 我先刷新一下数据：微信会自动退出并重启一次，期间需要你输入一次开机密码。如果微信停在登录界面，请完成登录。

### 3. 运行（二选一）

**图形授权弹窗**（无需开终端，AI 可代为发起）：弹出系统密码框由用户输入。必须显式传入发起者用户名，
构建才会归到该用户名下。重启微信加构建库可能较慢，建议**后台运行**并等完成通知。

```bash
osascript -e "do shell script \"env SUDO_USER=$(stat -f%Su /dev/console) '$CLAUDE_PLUGIN_ROOT/macos/core' capture-setup 2>&1\" with administrator privileges"
```

**用户自己的终端**（会显示进度）：把下面的变量换成完整路径后交给用户运行。

```bash
sudo "$CLAUDE_PLUGIN_ROOT/macos/core" capture-setup
```

命令会依次：① 退出微信；② 调试器就位后重启微信；③ 构建数据库。

若报「未能抓到账号根方案」，多半是 SIP 没关或微信未登录：让用户确认后重试。
