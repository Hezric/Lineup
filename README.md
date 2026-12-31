<div align="center">
  <h1>🎼 Lineup</h1>
  <p><a href="https://github.com/Hezric/Lineup/actions/workflows/ci.yml"><img src="https://github.com/Hezric/Lineup/actions/workflows/ci.yml/badge.svg" alt="CI"></a> <a href="https://github.com/Hezric/Lineup/releases"><img src="https://img.shields.io/github/v/release/Hezric/Lineup" alt="Release"></a> <a href="LICENSE"><img src="https://img.shields.io/github/license/Hezric/Lineup" alt="License"></a></p>
  <p>English · <a href="README.zh-CN.md">简体中文</a></p>
  <p>Give Windows startup a little order, and your day a quieter beginning.</p>
</div>

Hunting down a program that starts twice can mean checking several places in Windows. Task Manager lets you disable startup apps one at a time. Lineup lets scripts and coding agents plan changes across registry entries, startup folders and scheduled tasks together. Describe the entries you want in TOML or JSON, see the plan, and apply it when you are ready. Every invocation returns JSON.
## Install

On Windows 11 x64, install from the [ScoopZephyr bucket](https://github.com/Hezric/ScoopZephyr):

```powershell
scoop bucket add zephyr https://github.com/Hezric/ScoopZephyr
scoop install zephyr/lineup
```

Alternatively, download the Windows x64 zip from [GitHub Releases](https://github.com/Hezric/Lineup/releases), extract it, and put `lineup.exe` on your PATH. Lineup does not register itself for startup or stay resident.

## Use with an agent

Give your coding agent a quiet place to start:

```text
Install Lineup from https://github.com/Hezric/Lineup on this Windows machine:
scoop bucket add zephyr https://github.com/Hezric/ScoopZephyr
scoop install zephyr/lineup
Verify with lineup --version.

Install its companion skill through my existing skill management. If I have
none, ask me first and recommend npx skills add Hezric/Lineup -g (Vercel's
skills CLI, https://github.com/vercel-labs/skills; Node.js 22.20+). Verify the
installed SKILL.md, then use the skill to inspect startup without changing it.
```

## Preview a change

A shortcut in the Windows Startup folder takes effect at the next sign-in. Lineup lets you preview the change first. Save this Notepad example as `startup.toml`.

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

Review the JSON plan. To make the change, run `lineup apply --manifest startup.toml`. Machine entries and elevated tasks require an administrator token. Lineup never prompts for elevation. If an apply fails, inspect the report before retrying because some entries may already have changed.

- [Commands, elevation and exit codes](docs/usage.md)
- [Manifest schema for editors](manifest.schema.json)
- [Startup management contracts](docs/features/startup-management.md)
