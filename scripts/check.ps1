$ErrorActionPreference = "Continue"

Write-Host "运行前端和后端基础检查..." -ForegroundColor Cyan

pnpm lint
pnpm typecheck
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
