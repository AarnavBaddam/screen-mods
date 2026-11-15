# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Desktop app built with Tauri: HTML/CSS/JS rendered in the OS webview — WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux. Windows-first; macOS and Linux supported.)

## Stack

Tauri 2 (Rust backend) + plain HTML/CSS/JS frontend, no framework, no bundler. Chosen by the agent and confirmed by the user's request: "more native to Windows" plus macOS/Linux support. Migrated from Electron.

## Users

Primary: the author, a student developer who works daily with Claude (app + Claude Code CLI), Codex (app + Codex CLI) and GitHub, and wants their usage limits and coding activity visible without opening anything. Next: friends and other developers the author shares it with, who may not have every tool installed or signed in.

## Product Purpose

An always-visible desktop strip (on the taskbar/dock edge) or a tiny top-center notch pill that expands on hover into a panel showing Claude and Codex usage limits, GitHub activity with a contribution calendar, and system stats, plus one-click launchers for Claude, Codex, Claude Code, Codex CLI and GitHub. Success: the user knows at a glance how much AI quota is left and how their coding streak looks, without the strip ever getting in the way of other apps (notably browser tabs).

## Positioning

Inspired by Dynamic Ledge (macOS notch app; its Windows build is closed source). Screen Mods focuses on developer signals — AI usage limits and GitHub activity — read from the user's own local logins (Claude Code credentials, Codex app-server, gh CLI), with no accounts or servers of its own.

## Operating Context

Runs all day in the background, started with the OS. Glanced at between coding sessions; hovered to see detail; clicked to jump into a tool. Coexists with full-screen browsers and editors, so the collapsed state must never block clicks or cover tabs.

## Capabilities and Constraints

- Widgets: Claude (5h/weekly limits), Codex (rate-limit windows), GitHub (today/7 days/streak/top repos), Contributions (365-day calendar: click a day for details, switch years, open on GitHub, stats row), System (CPU/RAM).
- Data sources: `~/.claude/.credentials.json` + undocumented usage endpoint (never refresh the token); `codex app-server` JSON-RPC `account/rateLimits/read`; `gh api graphql`. Each may be missing on a shared machine and must fail per-widget with a clear message.
- Positions: taskbar right, taskbar left, top-center notch pill. Multi-monitor selection.
- Panel and island backgrounds must be fully opaque (user requirement).
- Config at the OS config dir under `screen-mods/config.json`.
- Linux Wayland cannot position always-on-top windows; X11 assumed for full behavior.

## Brand Commitments

Name: "Screen Mods" (confirmed). Icon: dark rounded square, orange pill, four GitHub-green squares (`build/icon.png`).

## Evidence on Hand

No testimonials, users, or metrics exist. Do not fabricate any.

## Product Principles

1. Never in the way: collapsed states are small and click-through.
2. Glanceable first, detail on hover, action on click.
3. Local and private: read existing logins, send nothing anywhere else.
4. Degrade per widget: one missing tool never breaks the rest.
5. Shareable: settings explain what each widget needs.
