# PHASES.md — Larabu Phase Control

> Claude reads this file before every coding session.
> Only work on tasks inside the **ACTIVE** phase.

---

## ✅ Current Phase: 6 — Packaging & Distro Testing (ALL PHASES COMPLETE)

**Status:** ✅ DONE
**Started:** 2026-06-07
**Completed:** 2026-06-07

---

## Phase Definitions

---

### Phase 1 — Foundation & Daemon
**Status:** ✅ DONE

**Goal:** Get the Tauri app booting and the Rust daemon (`larabud`) running with basic service control over Apache and MySQL.

**Tasks:**
- [ ] Scaffold Tauri + SvelteKit project (`npm create tauri-app`)
- [ ] Set up Cargo workspace with `larabud` crate
- [ ] Implement `constants.rs` (all paths, defaults)
- [ ] Implement `distro.rs` (detect Ubuntu / Fedora / Arch)
- [ ] Implement `services/apache.rs` — start / stop / status via systemd
- [ ] Implement `services/mysql.rs` — start / stop / status via systemd
- [ ] Expose Tauri commands: `start_service`, `stop_service`, `get_service_status`
- [ ] Basic SvelteKit dashboard with hardcoded service cards (no logic yet)
- [ ] Svelte store `services.ts` wired to Tauri events
- [ ] GitHub repo init + GitHub Actions CI (build only)

**Exit Criteria:**
- App launches on Ubuntu 22.04
- Apache and MySQL can be started/stopped from the UI
- Service status updates reactively in the dashboard

---

### Phase 2 — Virtual Hosts & SSL
**Status:** ✅ DONE

**Goal:** Drop a folder → HTTPS vhost auto-configured in under 5 seconds.

**Tasks:**
- [ ] Implement `watcher/project_watcher.rs` (inotify on `~/larabu/www/`)
- [ ] Implement `vhosts/generator.rs` (Tera template rendering)
- [ ] Create Nginx SSL vhost template (`configs/templates/nginx-ssl.conf.tera`)
- [ ] Create Apache SSL vhost template (`configs/templates/apache-ssl.conf.tera`)
- [ ] Implement `vhosts/hosts_file.rs` (pkexec-based /etc/hosts writer)
- [ ] Implement `ssl/mkcert.rs` (bundle mkcert, first-run CA install, cert gen)
- [ ] Implement `ssl/cert_store.rs` (path resolution, expiry check)
- [ ] First-run wizard: mkcert CA install with polkit prompt
- [ ] UI: project list with SSL status badge and expiry warning
- [ ] Tauri commands: `generate_vhost`, `remove_vhost`, `get_ssl_status`, `renew_cert`

**Exit Criteria:**
- New folder in `~/larabu/www/myapp` → `https://myapp.test` works in Chrome + Firefox
- Cert trusted without browser warning
- Expiry warning shown in UI when < 30 days

---

### Phase 3 — PHP Multi-Version
**Status:** ✅ DONE

**Goal:** Install, switch, and pin PHP versions globally and per-project.

**Tasks:**
- [ ] Implement `php/switcher.rs` — detect installed PHP versions
- [ ] PHP shim layer in `~/.local/share/larabu/shims/php`
- [ ] Per-project `.larabu` config file (TOML)
- [ ] Update vhost templates to use per-project PHP-FPM socket
- [ ] Distro-aware PHP install helper (apt / dnf / pacman)
- [ ] UI: PHP version selector per project + global default picker
- [ ] Tauri commands: `list_php_versions`, `set_project_php`, `install_php_version`

**Exit Criteria:**
- Can switch PHP from 7.4 → 8.3 in < 3 seconds
- Two projects can run different PHP versions simultaneously
- UI shows active PHP version per project

---

### Phase 4 — GUI Dashboard Polish
**Status:** ✅ DONE

**Goal:** Full production-quality UI with real-time status, embedded terminal, and settings.

**Tasks:**
- [ ] Service cards with animated status indicators
- [ ] Real-time port monitor view
- [ ] Embedded xterm.js terminal with per-project env pre-loaded
- [ ] Settings page: domain TLD (`.test` / `.local`), www root, default server
- [ ] Nginx ↔ Apache switcher (global)
- [ ] Notification system (toast) for service events
- [ ] Dark / light theme toggle

**Exit Criteria:**
- UI feels polished and responsive
- No layout issues on 1080p and 1440p
- All Phase 1–3 features accessible without terminal

---

### Phase 5 — Database & Redis
**Status:** ✅ DONE

**Goal:** Bundled database browsing and Redis/Memcached support.

**Tasks:**
- [ ] Bundle Adminer (single PHP file) — auto-serve at `adminer.test`
- [ ] Implement `services/redis.rs`
- [ ] Implement `services/postgresql.rs`
- [ ] UI: Database quick-launch buttons (Adminer, TablePlus deep link, DBeaver)
- [ ] UI: Redis status card
- [ ] Port conflict detection and reporting

**Exit Criteria:**
- Adminer accessible at `https://adminer.test`
- Redis can be started/stopped from UI
- Port conflicts shown clearly before service fails to start

---

### Phase 6 — Packaging & Distro Testing
**Status:** ✅ DONE

**Goal:** Ship installable packages for the three target distros.

**Tasks:**
- [ ] AppImage build via `tauri build` + `appimagetool`
- [ ] `.deb` package with postinst script (mkcert CA, polkit policy)
- [ ] `.rpm` package (Fedora/RHEL)
- [ ] AUR PKGBUILD for Arch
- [ ] GitHub Actions release pipeline (tag → build all targets → publish to GitHub Releases)
- [ ] First-run wizard: dependency check + auto-install prompt
- [ ] Smoke test on Ubuntu 22.04, Fedora 39, Arch Linux
- [ ] README with installation instructions per distro

**Exit Criteria:**
- AppImage runs on a clean Ubuntu 22.04 VM with zero manual setup
- `.deb` installs cleanly via `apt install ./larabu.deb`
- GitHub Release created automatically on version tag push

---

## Phase Transition

To advance to the next phase, update the status fields above:
1. Mark current phase as `✅ DONE`
2. Set next phase to `🟡 IN PROGRESS`
3. Update the **Current Phase** header at the top of this file
4. Commit: `git commit -m "chore: advance to Phase N"`

---

## Phase Status Key

| Symbol | Meaning        |
|--------|----------------|
| 🔲     | Planned        |
| 🟡     | In Progress    |
| ✅     | Done           |
| ⏸️     | Paused         |
| ❌     | Cancelled      |
