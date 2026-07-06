# AGENTS.md

## Cursor Cloud specific instructions

This is the **Macro** monorepo: a SolidJS/Bun web app (`js/app`) backed by a large
Rust microservice workspace (`rust/cloud-storage`, 80+ crates), plus Cloudflare
Workers, docs, and infra. The notes below are the non-obvious things a cloud agent
needs; standard commands live in the per-area docs referenced inline.

### Preinstalled tooling (persisted in the VM snapshot)
- **Bun** `1.3.5` at `~/.bun/bin/bun` (pinned by `js/package.json` `packageManager`). Installer added it to `~/.bashrc`.
- **just** at `~/.local/bin/just` (add `~/.local/bin` to `PATH` if a recipe is not found).
- **Rust** `1.94.0` via rustup — auto-selected by `rust/rust-toolchain.toml` on the first `cargo` invocation inside `rust/`. Targets `wasm32-unknown-unknown`, `aarch64/x86_64-unknown-linux-gnu` are installed.
- The update script only refreshes JS deps (`bun install --frozen-lockfile` in `js/`); toolchains are already in the snapshot.

### Frontend web app (`js/app`) — primary runnable product
- Commands are documented in `js/app/AGENTS.md` (`bun run lint` / `test` / `check` / `dev`). Run them from `js/app`.
- Dev server: `bun run dev` serves on `http://localhost:3000` (host `0.0.0.0`, strict port). The SolidJS router base is `/app`, so the app lives at `http://localhost:3000/app/...`.
- **Backend target in dev:** with no `VITE_LOCAL_SERVERS` set, `MODE=development` points the app at the **hosted `*-dev.macro.com` backend**. Unauthenticated sessions therefore log a stream of `401`/`400` (auth refresh) errors in the console — expected, not a local bug.
- **Login** uses `auth-service` SSO (Google/Apple) or email OTP — there is no local password login, so an interactive login needs either real SSO creds or the full local backend (below).
- **No-auth dev playgrounds:** in `bun run dev` only (`LOCAL_ONLY`, i.e. `import.meta.hot`), extra debug routes are registered without auth, e.g. `http://localhost:3000/app/component/md` (Lexical markdown editor test page), `/app/component/core`, `/app/component/theme-debug`. These are the easiest way to exercise core client-side editor functionality without a backend. Note the internal md test page visibly re-renders/flickers in dev when run against the unauthenticated remote backend — cosmetic, not a defect.
- `bun run test` (vitest): `packages/core/collab/engine.test.ts` intermittently fails under Node with `BroadcastChannel ... must be an instance of Event`; the file passes when run in isolation. Treat as a known flaky environment interaction, not a regression.

### Rust backend (`rust/cloud-storage`)
- Toolchain is healthy: `SQLX_OFFLINE=true cargo check -p <crate>` compiles (verified on `appwrite`, and the full `document_storage_service` dependency graph builds).
- `cargo check`/`build`/`clippy` require `SQLX_OFFLINE=true` **and** an up-to-date committed `.sqlx` cache. Crates whose queries are not cached fail with `SQLX_OFFLINE=true but there is no cached data`; regenerate with `just prepare_db` from `rust/cloud-storage` against a running Postgres (never flip offline mode off for tests — see `rust/cloud-storage/CLAUDE.md`).
- Tests (`cargo test`) need a live local Postgres; do **not** run them with `SQLX_OFFLINE=true`.

### Full local backend / end-to-end (not set up in this environment)
Running the services end-to-end (`just run_local`, `just local-e2e`) requires **Docker** and, for `just setup`/`get_environment`, **Doppler** secrets (`doppler secrets download --project local`). It also builds all Rust service Docker images (`just rust/cloud-storage/build_dev_service_images`) and brings up Postgres, Redis, LocalStack, OpenSearch, Appwrite, and FusionAuth via the root `docker-compose*.yml`. None of these are installed/configured here. To enable full backend E2E a future agent must install Docker (see the docker-in-docker notes in the environment setup guidance) and provide a Doppler token; `just local-e2e` uses bearer-token auth + seeded fixtures and avoids interactive SSO.
