<div align="center">
  <h1>🎼 Lineup</h1>
  <p><a href="https://github.com/Hezric/Lineup/actions/workflows/ci.yml"><img src="https://github.com/Hezric/Lineup/actions/workflows/ci.yml/badge.svg" alt="CI"></a> <a href="https://github.com/Hezric/Lineup/releases"><img src="https://img.shields.io/github/v/release/Hezric/Lineup" alt="发布版本"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/Hezric/Lineup" alt="许可证"></a></p>
  <p><a href="README.md">English</a> · 简体中文</p>
  <p>让 Windows 的开机时光井然有序，也让一天从容开始。</p>
</div>

程序开机时启动了两次，往往要翻好几处才能找到原因。任务管理器可以逐项禁用启动应用，Lineup 则让脚本和编程代理一次规划注册表、启动文件夹和计划任务里的改动。用 TOML 或 JSON 写下期望的状态，先查看计划，再从容应用。每次调用都会返回 JSON。
## 安装

在 Windows 11 x64 上，通过 [ScoopZephyr bucket](https://github.com/Hezric/ScoopZephyr) 安装：

```powershell
scoop bucket add zephyr https://github.com/Hezric/ScoopZephyr
scoop install zephyr/lineup
```

也可从 [GitHub Releases](https://github.com/Hezric/Lineup/releases) 下载 Windows x64 压缩包，解压后将 `lineup.exe` 放入 PATH。Lineup 不会将自身设为启动项，也不会常驻运行。

## 交给智能体

把这段话交给你的编程智能体，让它从这里开始：

```text
请在这台 Windows 电脑上安装 Lineup：https://github.com/Hezric/Lineup
scoop bucket add zephyr https://github.com/Hezric/ScoopZephyr
scoop install zephyr/lineup
运行 lineup --version，确认安装成功。

请通过我已有的技能管理方式安装配套技能。如果我还没有，请先问我，
并推荐 npx skills add Hezric/Lineup -g（Vercel 的 skills CLI，
https://github.com/vercel-labs/skills；需要 Node.js 22.20+）。检查安装后的
SKILL.md，再按技能指引查看启动项，暂不做任何修改。
```

## 预览改动

把快捷方式放进 Windows 启动文件夹，下次登录时它就会生效。Lineup 可以在写入前预览改动。用记事本试一试，将下面的清单保存为 `startup.toml`。

```toml
schemaVersion = 1

[[entries]]
name = 'example'
path = '%SystemRoot%\System32\notepad.exe'
```

```powershell
lineup list
lineup check
lineup plan --manifest startup.toml
```

核对 JSON 计划后，运行 `lineup apply --manifest startup.toml` 即可应用。全局启动项和提权任务需要管理员令牌，Lineup 不会主动请求提权。如果应用失败，部分启动项可能已经改变，请先检查报告再重试。

- [命令、提权与退出码](docs/usage.md)
- [编辑器使用的清单格式](manifest.schema.json)
- [启动项管理约定](docs/features/startup-management.md)
