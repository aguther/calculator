# Contributing

Read [AGENTS.md](AGENTS.md) for repository workflow rules and the
[README](README.md) for prerequisites and run commands. This checkout is independent
of `simple-calculator`; do not modify or deploy the original project.

## First development session

1. Install Rust through rustup; the repository pins the toolchain and WASM target.
   Install platform build dependencies from [CI](.github/workflows/ci.yml).
2. Run `cargo test --workspace --locked` and `cargo run -p calculator` to establish
   a native baseline. A graphical session is required for the latter.
3. Install Trunk 0.22.2 with `cargo install trunk --version 0.22.2 --locked`.
   Use `trunk serve` for UI iteration, or `python scripts/build-web.py` followed
   by `node scripts/server.cjs` to exercise offline installation and updates.
4. Run `npm ci` and `npx playwright install chromium firefox webkit` before browser
   testing. Use Python >=3.11 and Node.js 26 (LTS).

## Find the right code

See [architecture](docs/architecture.md) for the source map and behavior contracts.
Calculation changes belong in the pure core; browser lifecycle changes belong in
the web shell. Keep code, comments, documentation and meaningful identifiers in
English. User-visible text supports German and English: the initial default comes
from the system/browser locale, while an explicit choice in Settings is persisted.
Keep both translations consistent when adding or changing UI text. Serialized
compatibility names require separate consideration; do not rename stored fields
merely to change prose.

Preserve both modes' calculations, existing preferences, stable touch hit targets,
and release-on-touch-end behavior. Changes to persisted data must retain old JSON
compatibility or provide an explicit migration with regression coverage. Do not
regenerate reference fixtures to conceal a behavior change; understand differences
against the original first.

## Verify and review

Use the checks listed in the README. For a complete local gate after installing
tools/browser engines, run `python scripts/check.py`; its native smoke test needs
a graphical session. Focused Rust tests are useful during iteration. Web changes
also need `python scripts/test_web.py`, the Node lifecycle tests, a fresh web build
and the Chromium/Firefox/WebKit browser matrix. Windows packaging must pass its
DLL-import checks; Linux window startup is covered with Xvfb/Mesa in CI.

Document observable changes and remaining device limitations. Do not claim an
iPhone fix from desktop emulation alone. Historical benchmarks are evidence for
the measured environment, not language-wide performance claims.

Pushes to `main` automatically deploy only the checked `calculator-dev` artifact.
Production publication requires an explicitly requested version release and the
[release procedure](docs/releases.md). Include version-specific release notes;
do not move an existing version tag or replace differing release assets.

## CI dependency checks

Dependabot checks Cargo, npm and GitHub Actions weekly. GitHub also opens
security fixes when available. Patch, minor and major updates all follow the
same policy. After successful pull request CI, a separate workflow verifies
the bot, source repository, branch and tested commit before squash-merging
into `main`. Draft, failed and superseded updates do not merge. To pause an
individual update, convert its pull request to a draft before CI completes.

CI caches Rust build dependencies and checksum-verified Trunk and cargo-audit
tools. Run
`cargo audit` and `npm audit --audit-level=high` to reproduce the audit gates.
After building the web app, run `npx --no-install wrangler deploy --dry-run --config wrangler.dev.jsonc`
and repeat with `wrangler.jsonc`. Both deployments verify the served build
against the artifact before reporting success.

The Ubuntu 24.04 runner builds native Linux artifacts in Ubuntu 22.04.
Run `python scripts/check_glibc.py target/release/calculator` on Linux
to verify that the binary requires at most glibc 2.35.
