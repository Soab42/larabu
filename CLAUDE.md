# CLAUDE.md — AI Coding Guide for Larabu

This file tells Claude how to work on this project. Read it fully before writing any code.

---

## Project Identity

- **Name:** Larabu
- **Purpose:** Laragon-equivalent local dev environment GUI for Linux
- **Stack:** Rust (Tauri backend) + SvelteKit (frontend)
- **Daemon binary:** `larabud`
- **Config files:** `~/.config/larabu/` (user prefs), `~/.local/share/larabu/` (certs, vhosts)
- **Project root for user sites:** `~/larabu/www/`

---

## Coding Standards

### Rust (src-tauri/)
- Use `anyhow` for error handling — no `unwrap()` in production paths
- All Tauri commands return `Result<T, String>` (serialize errors as strings for the frontend)
- Use `tokio` for async; prefer `tokio::process::Command` over `std::process::Command` in async contexts
- Keep each module focused: one file per service controller (apache.rs, nginx.rs, mysql.rs, etc.)
- Use `tracing` crate for logging — not `println!`
- Struct fields: snake_case. Tauri command names: camelCase (auto-converted by Tauri)

### SvelteKit (src/)
- TypeScript only — no plain `.js` files
- Use Svelte stores for global state (service status, project list)
- Tauri API calls go in `src/lib/api/` — never call `invoke()` directly from components
- Components in `src/lib/components/` — one component per file, PascalCase filename
- No inline styles — use scoped `<style>` blocks with CSS variables from `app.css`

### General
- Never hardcode paths — use constants from `src-tauri/src/constants.rs`
- All `/etc/hosts` and system-level writes must go through `pkexec` / polkit — never assume root
- Distro detection is in `src-tauri/src/distro.rs` — use it before any package manager calls
- Config templates live in `configs/templates/` — use Tera for rendering, never string concat

---

## Phase Control

Claude works **one phase at a time**. Check `PHASES.md` for the current active phase before starting any task. Do not implement features from future phases unless explicitly instructed.

To check current phase:
```bash
cat /home/working/personal/larabu/PHASES.md
```

---

## File Naming Conventions

| Type              | Convention         | Example                      |
|-------------------|--------------------|------------------------------|
| Rust modules      | snake_case         | `vhost_manager.rs`           |
| Svelte components | PascalCase         | `ServiceCard.svelte`         |
| Svelte routes     | kebab-case dirs    | `routes/project-settings/`   |
| Config templates  | kebab-case + ext   | `nginx-ssl.conf.tera`        |
| Test files        | `_test` suffix     | `ssl_test.rs`                |

---

## Key Modules Reference

### Rust
| Module                        | Responsibility                              |
|-------------------------------|---------------------------------------------|
| `services/apache.rs`          | Start/stop/reload Apache via systemd        |
| `services/nginx.rs`           | Start/stop/reload Nginx via systemd         |
| `services/mysql.rs`           | MySQL/MariaDB service control               |
| `services/redis.rs`           | Redis service control                       |
| `vhosts/generator.rs`         | Render + write vhost configs from templates |
| `vhosts/hosts_file.rs`        | /etc/hosts read/write via pkexec            |
| `ssl/mkcert.rs`               | mkcert binary wrapper + cert lifecycle      |
| `ssl/cert_store.rs`           | Cert path resolution + expiry check         |
| `php/switcher.rs`             | PHP version detection + shim management     |
| `watcher/project_watcher.rs`  | inotify watcher for ~/larabu/www/           |
| `distro.rs`                   | Detect Ubuntu/Fedora/Arch                   |
| `constants.rs`                | All hardcoded paths and defaults            |

### SvelteKit
| Path                          | Responsibility                              |
|-------------------------------|---------------------------------------------|
| `src/lib/api/services.ts`     | Tauri invoke wrappers for service control   |
| `src/lib/api/projects.ts`     | Project CRUD, vhost management              |
| `src/lib/api/ssl.ts`          | SSL cert status, generate, renew            |
| `src/lib/stores/services.ts`  | Reactive store for service states           |
| `src/lib/stores/projects.ts`  | Reactive store for project list             |
| `src/lib/components/`         | All UI components                           |
| `src/routes/+page.svelte`     | Main dashboard                              |

---

## SSL Rules

- Always generate both `domain.pem` and `domain-key.pem`
- Also include wildcard `*.domain` and `localhost` SANs in every cert
- Store certs in `~/.local/share/larabu/certs/`
- Check expiry on app start — warn if < 30 days remaining
- Never delete certs automatically — prompt the user

---

## Service Management Rules

- Always check if a port is already in use before starting a service
- Use `systemctl --user` where possible; fall back to direct process spawn
- Never SIGKILL — always try graceful stop first (SIGTERM → wait 5s → SIGKILL)
- Emit Tauri events on status change so the UI updates reactively

---

## What Claude Should NOT Do

- Do not use `unwrap()` or `expect()` in any non-test Rust code
- Do not write to `/etc/` directly — always use the pkexec helper
- Do not add new npm/cargo dependencies without noting them in the task output
- Do not create files outside the repo structure above
- Do not skip distro detection when calling package managers
- Do not implement Phase N+1 features while Phase N is active

---

## Testing Approach

- Rust: unit tests in the same file (`#[cfg(test)]` blocks), integration tests in `tests/`
- Svelte: Vitest for component tests
- Manual smoke test targets: Ubuntu 22.04, Fedora 39, Arch Linux (latest)
- CI runs on GitHub Actions — see `.github/workflows/`

---

## Asking for Clarification

If a task is ambiguous, ask one focused question before writing code. Do not assume and proceed — wrong assumptions in system-level code (hosts file, cert generation, service restarts) are hard to undo.
