# AGENTS.md

## Language

- Repository artifacts are English-only: README, docs, code/doc comments, OpenAPI descriptions, and commit messages. Never add Portuguese text; translate touched text when editing these files.

## Commands (no CI, task runner, codegen, or workspace exists)

- `cargo fmt --check` — rustfmt defaults apply; there is no `rustfmt.toml`.
- `cargo clippy --all-targets -- -D warnings` — strict; treat warnings as failures.
- `cargo test` — there are no tests yet ("0 tests"); add coverage for new behavior.
- `cargo build` / `cargo run` — the binary serves `127.0.0.1:3000`.

## Runtime smoke check

- Start with `env -u USER -u PASSWORD cargo run`: an inherited shell `USER` overrides `.env`, and `src/main.rs` then applies fallback credentials that differ from `.env`.
- `GET /` returns `API Running.`, and `GET /health` and `POST /auth/login` are public (`USER`/`PASSWORD` from `.env`); `/weatherforecast*` needs `Authorization: Bearer <token>` from login; only `GET /scalar` prompts for Basic Auth (`DOC_USER`/`DOC_PASS`, defaults `docuser`/`docpass`).
- OpenAPI text is embedded in the HTML from `/scalar`; fetch it with Basic Auth and grep it to verify operation summaries and parameter descriptions.

## Structure that changes how you work

- Single binary crate: `src/main.rs` merges `endpoint::{root,health,auth,weather}` and `ui::scalar_routes` into one `Router` carrying `CombinedState`.
- `src/endpoint/mod.rs` owns `CombinedState` and the generic `Response<T>` envelope; JSON endpoints return it.
- Forecasts are process-local (`Arc<RwLock<HashMap>>` in `AppState`); a restart clears them. Access state via `State<CombinedState>`, never global mutable state.
- `utoipa` derives OpenAPI from `#[utoipa::path]` in endpoint files; `src/ui/scalar.rs` assembles `ApiDoc`, injects `bearer_auth` at runtime, and serves `/scalar`.

## Toolchain traps (verified)

- axum 0.8 routes use `{id}`; `:id` compiles but matches a literal segment (silent 404).
- utoipa 6 `#[utoipa::path]` rejects adjacent string literals; use `concat!(...)` for multi-line `description`/`summary`.
- `DateTime<Utc>` in a `ToSchema` struct requires utoipa's `chrono` feature; without it the build fails.
- jsonwebtoken 11 needs exactly one crypto feature. This repo uses `rust_crypto`; removing or duplicating it panics at login ("Could not automatically determine the process-level CryptoProvider").

## Security and code standards

- `.env` is tracked in git with example credentials: never commit real secrets; use environment variables and rotate anything exposed.
- Keep JWT middleware on `/weatherforecast*` and Basic Auth on `/scalar`; do not expose docs publicly.
- No hardcoded fallback secrets in production paths; fail fast on missing environment variables.
- Keep handlers thin: extract/validate input, touch state, return `Response<T>`. No business logic in `main.rs`. Prefer crates already present; do not add dependencies without need.
- Use read locks for reads and write locks only for mutations; avoid cloning whole collections.
