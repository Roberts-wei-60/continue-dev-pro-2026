<h1 align="center">Continue Dev Pro 2026 - AI Coding Assistant for Windows 10/11</h1>

<p align="center"><i>Continue Dev Pro 2026 integrates an AI assistant into VS Code and JetBrains IDEs, providing inline autocomplete, repository-aware chat, and single-command refactoring for developers and DevOps engineers on Windows 10 and 11. This page documents installation requirements, configuration paths, keyboard shortcuts, CLI flags, and troubleshooting steps for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Continue Dev Pro 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://roberts-wei-60.github.io/continue-dev-pro-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Continue Dev Pro 2026 is a Windows desktop shell plus IDE extension that indexes the active workspace locally, then routes code completions and chat prompts to configured model backends. It runs as a tray-resident service with a local index daemon exposed over loopback, and it applies per-workspace policy files so teams can pin models and disable telemetry.

### What It Does

The tray service watches the active repository, maintains a local embedding and symbol index, and serves inline completions through the IDE extension. Chat, test generation, and refactor commands are executed against the same index, so context does not require manual copy-paste.

### Who It Is For

Developers running VS Code or JetBrains toolchains on Windows 10/11, plus team leads who need centralized configuration via `%PROGRAMDATA%` policy files. No Linux or macOS shell dependencies are required; Git for Windows is the only external toolchain assumption.

### What Ships in the Build

The installer delivers the tray service, the local index daemon, the IDE extension bundle for VS Code and JetBrains, the `cdp-cli` helper binary, and default model profiles. Model weights are not bundled; you supply an API key or point the daemon at a local inference endpoint.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 2 cores, SSE4.2 | 6 cores, AVX2 |
| RAM | 8 GB | 16 GB or more |
| GPU or display | 1280x720, DX11 | 1920x1080, DX12 |
| Storage | 2.5 GB free (index grows with repo) | 10 GB free on SSD |
| IDE host | VS Code 1.85 or JetBrains 2023.3 | VS Code 1.90+ or JetBrains 2024.2+ |

## Key Features

* **Inline Autocomplete** , streams multi-line completions into the editor with acceptance gated by Tab, based on surrounding file context and the local symbol index.
* **Repository Chat** , answers questions against indexed files and cites the referenced path and line range in every response.
* **Function Explainer** , generates a plain-language summary for the function under the cursor and writes it to a requested comment block.
* **Test Scaffolding** , produces test file skeletons with framework detection for pytest, Jest, xUnit, and Go test.
* **Multi-File Refactor** , applies an edit plan across files as a staged diff that you review before committing to disk.
* **Local Index Daemon** , maintains embeddings and symbol data on disk so repeated queries skip re-scanning large repos.
* **Policy Enforcement** , reads `%PROGRAMDATA%` policy files to pin models and disable outbound telemetry for managed fleets.
* **Model Backend Switch** , routes requests to hosted APIs or a local inference endpoint changes per workspace without restarting the tray.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ContinueDevPro\index\` | Local embedding and symbol index cache per workspace |
| `%LOCALAPPDATA%\ContinueDevPro\logs\` | Tray service, daemon, and IDE extension logs |
| `%APPDATA%\ContinueDevPro\config.json` | Per-user settings, model profiles, and keybind overrides |
| `%APPDATA%\ContinueDevPro\secrets\` | DPAPI-encrypted API keys for configured backends |
| `%PROGRAMDATA%\ContinueDevPro\policy.json` | Machine-wide policy: model pinning, telemetry opt-out, allowed backends |
| `%PROGRAMDATA%\ContinueDevPro\models\` | Cached manifest of available model profiles |

| Setting | Default | Notes |
|---|---|---|
| `autoStart` | `true` | Launches the tray service at user logon; ignored when policy disables |
| `updateChannel` | `stable` | Accepts `stable`, `beta`, `pinned`; `pinned` requires `pinnedVersion` |
| `logLevel` | `info` | Accepts `error`, `warn`, `info`, `debug`, `trace`; `debug` adds index stats |
| `telemetry.enabled` | `true` | Overridden to `false` by `policy.json` if set machine-wide |
| `index.maxRepoSizeGB` | `8` | Skips workspace indexing above this threshold |
| `completion.debounceMs` | `180` | Delay before firing a completion request; raise on slow disks |
| `chat.citationStyle` | `path-line` | Accepts `path-line` or `snippet`; `snippet` includes inline code |

## Backend Comparison

| Backend | Model class | Median completion latency | Context window | Best for |
|---|---|---|---|---|
| Hosted API (cloud) | Large frontier models | 210 ms | 128k tokens | Highest quality completions and multi-file refactors |
| Local inference endpoint | 7B to 14B local weights | 480 ms | 32k tokens | Air-gapped or policy-restricted environments |
| Hybrid (cloud chat, local completion) | Mixed | 260 ms | 128k tokens | Balanced cost with low latency in the editor |
| Offline cache-only | Cached prompt responses | 90 ms | 8k tokens | Demo or restricted-network fallback |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Accept inline completion | `Tab` |
| Reject inline completion | `Esc` |
| Open repository chat | `Ctrl+Alt+C` |
| Explain function under cursor | `Ctrl+Alt+E` |
| Generate tests for current file | `Ctrl+Alt+T` |
| Open refactor plan preview | `Ctrl+Alt+R` |
| Reindex current workspace | `Ctrl+Alt+I` |
| Cycle model profile | `Ctrl+Alt+M` |
| Open tray menu | `Ctrl+Alt+Shift+C` |
| Copy last chat response | `Ctrl+Alt+Shift+V` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--workspace` | absolute path | Index and serve a specific workspace instead of the active IDE folder |
| `--reindex` | none | Force a full rebuild of the workspace index |
| `--backend` | `cloud`, `local`, `hybrid` | Select model backend for the session |
| `--model` | profile name | Override the model profile from `config.json` |
| `--log-level` | `error` to `trace` | Set daemon log verbosity for the invocation |
| `--port` | 1024 to 65535 | Bind the local daemon to a specific loopback port |
| `--no-telemetry` | none | Disable telemetry for the session regardless of policy |
| `--dry-run` | none | Print the resolved configuration and exit without starting the daemon |

```bash
cdp-cli --workspace "C:\src\myrepo" --reindex --backend hybrid --log-level debug --port 47811
```

| Exit Code | Meaning |
|---|---|
| `0` | Command completed successfully |
| `1` | General error, inspect daemon log |
| `2` | Invalid argument or unresolvable path |
| `3` | Index build failed, likely due to repo size limit |
| `4` | Backend unreachable or policy rejected the model |

## Troubleshooting

### Inline completions stop appearing mid-session

Completion requests are silently rejected when the daemon loses its backend lease. The tray icon turns amber in this state.
1. Open the tray menu and run `Reindex workspace`.
2. Run `cdp-cli --dry-run` to confirm the resolved backend and model profile.
3. Check `%LOCALAPPDATA%\ContinueDevPro\logs\daemon.log` for lease errors and re-authenticate the backend.
4. Restart the tray service if the lease error persists.

### Index build hangs on a large monorepo

The indexer serializes too many files when `index.maxRepoSizeGB` is exceeded or file-watcher handles are saturated.
1. Raise `index.maxRepoSizeGB` in `config.json` to the expected repo size.
2. Restart the daemon with `cdp-cli --reindex`.
3. Exclude generated folders with an `.continueignore` file at the repo root.
4. Verify the index completes before reopening the IDE.

### IDE extension cannot find the tray service

The extension reports a loopback connection failure when the daemon is bound to an unexpected port or blocked by firewall rules.
1. Confirm the daemon port in `config.json` under `daemon.port`.
2. Add an inbound rule on the loopback interface for that port in Windows Defender Firewall.
3. Restart the tray service from the Start menu.
4. Reload the IDE window to reattach the extension.

### Refactor preview shows changes for the wrong file

Stale symbol index entries are applied when a file was renamed outside the IDE while the daemon was paused.
1. Pause the daemon from the tray menu.
2. Run `cdp-cli --workspace <path> --reindex`.
3. Resume the daemon before reopening the refactor plan.
4. Confirm the preview references the correct path before applying.

## FAQ

### Does Continue Dev Pro 2026 send repository contents to the cloud backend?

Hosted backends receive the sliced context for the current request, not the full repository. The local index and symbol data remain on disk, and `policy.json` can pin a local inference endpoint to keep requests on the machine entirely.

### Can an administrator disable telemetry for all users on a machine?

Yes. Set `telemetry.enabled` to `false` in `%PROGRAMDATA%\ContinueDevPro\policy.json`, which overrides per-user configuration and the `--no-telemetry` flag becomes redundant. The tray service reads the policy file at startup and on each reindex.

### What happens when a workspace exceeds `index.maxRepoSizeGB`?

The daemon logs a size-limit warning and skips indexing that workspace, so completions fall back to the in-memory file context only. Raise the limit in `config.json` or add ignore patterns before running a forced `--reindex`.

## Notes

Continue Dev Pro 2026 is an independent Windows product; IDE names and vendor trademarks referenced here belong to their respective owners. Model backend availability depends on the configured profile and any machine-wide policy set by your administrator.