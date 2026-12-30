# 安装指南（供 AI 助手阅读）

用户让你安装「微信.skill」时，按本页执行。适用于能在用户本机运行命令的 AI 工具
（Codex、Cursor、Gemini CLI、GitHub Copilot 等）。

- **你在 Claude Code 里**：不用本页，请用户执行
  `/plugin marketplace add chengmarc/wechat-to-ai` 和 `/plugin install wechat-to-ai@chengmarc`。
- **你是网页版 / 手机版 / 云端环境**：无法访问用户电脑上的微信，请直接告诉用户换用本机 AI 工具，不要继续。

支持 Windows，以及 Apple 芯片的 macOS（Intel Mac 不支持）。需要已安装 git。

## 1. 下载并注册 skill

程序固定安装在用户主目录的 `.wechat-to-ai`，再把两个 skill 链接到通用目录 `~/.agents/skills`。
如果你的工具只读取别的用户级 skill 目录，把下面的 `~/.agents/skills` 换成那个目录。
只复制 `skills/` 文件夹是不够的：程序本体在它外面。

**macOS（Bash / zsh）**

```bash
git clone --depth 1 https://github.com/chengmarc/wechat-to-ai.git "$HOME/.wechat-to-ai"
mkdir -p "$HOME/.agents/skills"
for s in wechat wechat-summary; do
  if [ -e "$HOME/.agents/skills/$s" ]; then echo "已存在，跳过：$s"
  else ln -s "$HOME/.wechat-to-ai/plugin/skills/$s" "$HOME/.agents/skills/$s"; fi
done
```

**Windows（PowerShell）**

```powershell
git clone --depth 1 https://github.com/chengmarc/wechat-to-ai.git "$HOME\.wechat-to-ai"
New-Item -ItemType Directory -Force "$HOME\.agents\skills" | Out-Null
foreach ($s in 'wechat', 'wechat-summary') {
  if (Test-Path "$HOME\.agents\skills\$s") { "已存在，跳过：$s" }
  else { New-Item -ItemType Junction -Path "$HOME\.agents\skills\$s" -Target "$HOME\.wechat-to-ai\plugin\skills\$s" | Out-Null }
}
```

若 `.wechat-to-ai` 已存在，改为更新：`git -C "$HOME/.wechat-to-ai" pull --ff-only`。
若提示某个 skill「已存在」且它不是指向 `.wechat-to-ai` 的链接，先问用户，不要覆盖。

## 2. 验证

```bash
"$HOME/.wechat-to-ai/plugin/macos/core" preflight
```

```powershell
& "$HOME\.wechat-to-ai\plugin\windows\core.exe" preflight
```

末尾出现 `NEXT_STEP=ready` 或 `NEXT_STEP=setup` 即安装成功。

## 3. 告诉用户

- 安装完成；若新 skill 没有出现，重启 AI 工具或新开一个会话。
- 之后直接说「帮我准备微信数据」即可开始。
- macOS 首次准备数据需要关闭 SIP、安装 lldb 并输入管理员密码，微信会自动重启一次。
  关闭 SIP 会降低系统安全性，由用户自己决定，不要替用户操作。

用户要求立刻使用时，直接阅读 `.wechat-to-ai/plugin/skills/wechat/SKILL.md` 并照做，不必等 skill 被识别。

## 卸载

删除 `~/.agents/skills` 下的 `wechat`、`wechat-summary` 两个链接，以及 `~/.wechat-to-ai` 文件夹。
