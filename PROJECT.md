# Larabu 🐧
> **La**ragon-inspired local dev environment manager for Lin**u**x (and a nod to the playful spirit of the project)

---

## Overview

Larabu is a GUI-driven, zero-config local development environment manager for Linux. It provides one-click service management, automatic virtual hosts with SSL, PHP multi-version switching, and database tooling — the Laragon experience, native to Linux.

**Target Users:** Developers on Ubuntu, Fedora, Arch Linux who want a fast, friendly local dev environment without Docker overhead or CLI-only tools.

---

## Goals

- 🟢 Start/stop Apache, Nginx, MySQL, PHP-FPM, Redis with one click
- 🌐 Auto virtual hosts: drop folder → `myapp.test` works instantly
- 🔐 Auto SSL via mkcert — `https://myapp.test` trusted in all browsers
- 🐘 PHP version switching (global and per-project)
- 🗄️ Embedded database browser (Adminer)
- 📦 Ships as AppImage, `.deb`, and `.rpm`
- 🖥️ Built with Tauri (Rust backend) + SvelteKit (UI)

---

## Tech Stack

| Layer            | Technology              |
|------------------|-------------------------|
| GUI Framework    | Tauri (Rust + WebView2) |
| Frontend         | SvelteKit + TypeScript  |
| Backend Daemon   | Rust (`larabud`)        |
| Service Control  | systemd + subprocess    |
| SSL              | mkcert (bundled)        |
| PHP Switching    | Custom shims + phpenv   |
| Config Templates | Tera (Rust templating)  |
| Packaging        | AppImage, .deb, .rpm    |
| CI/CD            | GitHub Actions          |

---

## Repository Structure

```
larabu/
├── src-tauri/               # Rust backend (Tauri + daemon)
│   ├── src/
│   │   ├── main.rs
│   │   ├── services/        # Apache, Nginx, MySQL, Redis controllers
│   │   ├── vhosts/          # Vhost generator
│   │   ├── ssl/             # mkcert integration + cert lifecycle
│   │   ├── php/             # PHP version switcher
│   │   ├── watcher/         # inotify-based project watcher
│   │   └── ipc/             # Tauri command handlers
│   └── Cargo.toml
├── src/                     # SvelteKit frontend
│   ├── routes/
│   │   ├── +page.svelte     # Dashboard
│   │   ├── projects/        # Project management
│   │   ├── settings/        # Global preferences
│   │   └── terminal/        # Embedded terminal
│   ├── lib/
│   │   ├── components/
│   │   └── stores/
│   └── app.html
├── configs/
│   └── templates/           # Nginx/Apache vhost templates (Tera)
├── installer/               # First-run setup wizard
├── packaging/               # AppImage, deb, rpm scripts
├── PROJECT.md
├── CLAUDE.md
└── README.md
```

---

## Phases

| Phase | Name                        | Weeks  | Status      |
|-------|-----------------------------|--------|-------------|
| 1     | Foundation & Daemon         | 1–2    | 🔲 Planned  |
| 2     | Virtual Hosts & SSL         | 3–4    | 🔲 Planned  |
| 3     | PHP Multi-Version           | 5–6    | 🔲 Planned  |
| 4     | GUI Dashboard               | 7–8    | 🔲 Planned  |
| 5     | Database & Redis            | 9–10   | 🔲 Planned  |
| 6     | Packaging & Distro Testing  | 11–12  | 🔲 Planned  |

---

## Non-Goals (v1)

- No Windows or macOS support
- No Docker/container management
- No cloud deployment tooling
- No plugin system (planned for v2)

---

## Success Metrics (MVP)

- [ ] Works on Ubuntu 22.04 LTS, Fedora 39, Arch Linux
- [ ] New project auto-detected and accessible via HTTPS in < 5 seconds
- [ ] PHP switching takes < 3 seconds
- [ ] AppImage runs without any manual dependency install
- [ ] Zero terminal usage required for basic workflow
