<div align="center">

# 🐧 Larabu

**Laragon for Linux. One-click local dev environments, native to your desktop.**

[![CI](https://github.com/larabu/larabu/actions/workflows/ci.yml/badge.svg)](https://github.com/larabu/larabu/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/larabu/larabu?color=6c63ff)](https://github.com/larabu/larabu/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

![Larabu screenshot placeholder](docs/screenshot.png)

</div>

---

## What is Larabu?

Larabu is a GUI-driven local development environment manager for Linux. Drop a folder into `~/larabu/www/` and get a trusted HTTPS virtual host in under 5 seconds — no Docker, no manual config, no root shell.

It brings the best of [Laragon](https://laragon.org) to Ubuntu, Fedora, and Arch Linux.

## Features

| | |
|---|---|
| ⚡ **One-click services** | Start/stop Apache, Nginx, MySQL, PostgreSQL, Redis from a single UI |
| 🌐 **Auto virtual hosts** | New folder → `https://myapp.test` instantly, Nginx and Apache configs both generated |
| 🔐 **Trusted SSL** | mkcert-backed certs with wildcard + localhost SANs, expiry warnings built-in |
| 🐘 **PHP multi-version** | Switch PHP 7.4 → 8.3 per project in seconds; shim-based, no PATH surgery |
| 🗄️ **Database tools** | One-click Adminer, TablePlus, and DBeaver launchers; Redis + PostgreSQL support |
| ⌨️ **Embedded terminal** | xterm.js terminal pre-loaded with project environment variables |
| 🎨 **Polished UI** | Dark/light theme, toast notifications, real-time port monitor |
| 📦 **Native packages** | Ships as AppImage, `.deb`, and `.rpm`; AUR package for Arch |

## Requirements

| Dependency | Notes |
|---|---|
| `systemd` | Required — for service management |
| `polkit` (`pkexec`) | Required — for `/etc/hosts` writes and package installation |
| `nginx` or `apache2` | At least one web server |
| `mariadb` / `mysql` | Optional — database |
| `redis` | Optional |
| `postgresql` | Optional |
| `php` + `php-fpm` | Optional — for PHP projects |

mkcert is bundled with Larabu and installed automatically on first run.

## Installation

### Ubuntu / Debian / Pop!_OS

```bash
# Download the latest .deb from GitHub Releases
wget https://github.com/larabu/larabu/releases/latest/download/larabu_amd64.deb
sudo apt install ./larabu_amd64.deb
```

### Fedora / RHEL

```bash
wget https://github.com/larabu/larabu/releases/latest/download/larabu.x86_64.rpm
sudo dnf install ./larabu.x86_64.rpm
```

### Arch Linux (AUR)

```bash
# Using yay
yay -S larabu

# Or manually
git clone https://aur.archlinux.org/larabu.git
cd larabu && makepkg -si
```

### AppImage (any distro)

```bash
wget https://github.com/larabu/larabu/releases/latest/download/larabu.AppImage
chmod +x larabu.AppImage
./larabu.AppImage
```

## Quick Start

1. **Launch Larabu** — find it in your application launcher or run `larabu`
2. **Complete the first-run wizard** — installs the mkcert CA for trusted HTTPS
3. **Start services** — click **Start** on Apache and MySQL from the Services view
4. **Create a project** — make a folder: `mkdir ~/larabu/www/myapp`
5. **Open your site** — visit `https://myapp.test` in your browser

## Project Configuration

Each project can have a `.larabu` file (TOML) in its root:

```toml
# ~/larabu/www/myapp/.larabu
php_version = "8.3"
ssl = true

[env]
APP_ENV = "local"
APP_DEBUG = "true"
```

## Development Setup

```bash
# Prerequisites
# - Rust (stable) via rustup: https://rustup.rs
# - Node.js 20+ via nvm or system package manager

git clone https://github.com/larabu/larabu.git
cd larabu

# Install frontend dependencies
npm install

# Run in development mode (hot-reload UI + Rust rebuild on save)
cargo tauri dev

# Run Rust tests
cargo test --package larabud

# Type-check the frontend
npm run check
```

## Project Structure

```
larabu/
├── src/                      # SvelteKit frontend
│   ├── lib/
│   │   ├── api/              # Tauri invoke() wrappers
│   │   ├── components/       # Svelte components
│   │   └── stores/           # Reactive state
│   └── routes/               # Pages (/, /projects, /database, /terminal, /settings)
├── src-tauri/                # Tauri (Rust) backend
│   └── src/
│       ├── commands*.rs      # Tauri command handlers
│       └── lib.rs            # App entry point + state
├── larabud/                  # Shared daemon library
│   └── src/
│       ├── constants.rs      # All paths and defaults
│       ├── distro.rs         # Ubuntu/Fedora/Arch detection
│       ├── services/         # Service controllers
│       ├── vhosts/           # Vhost generation + /etc/hosts
│       ├── ssl/              # mkcert wrapper + cert store
│       ├── php/              # PHP switcher + shim
│       └── watcher/          # inotify project watcher
├── configs/templates/        # Tera vhost templates
└── packaging/                # .deb postinst, polkit policy, AUR PKGBUILD
```

## CI / Releases

- **CI** runs on every push to `main` and on pull requests — Rust check/clippy/test + SvelteKit type-check
- **Releases** are created automatically when a version tag is pushed:

```bash
git tag v0.2.0
git push origin v0.2.0
# → GitHub Actions builds AppImage + .deb + .rpm and publishes a release
```

## Contributing

Pull requests are welcome. Please:

1. Check `PHASES.md` — only work within the current active phase
2. Follow the coding standards in `CLAUDE.md`
3. Run `cargo test --package larabud` and `npm run check` before opening a PR
4. One focused change per PR

## License

MIT — see [LICENSE](LICENSE).

---

<div align="center">
Built with <a href="https://tauri.app">Tauri</a> + <a href="https://kit.svelte.dev">SvelteKit</a> + <a href="https://www.rust-lang.org">Rust</a>
</div>
