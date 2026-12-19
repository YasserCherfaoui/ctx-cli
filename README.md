# ctx-cli

Standalone Rust CLI for **`ctx`** (Local Developer Context & Environment Manager).

See the sibling [`ctx-docs`](https://github.com/YasserCherfaoui/ctx-docs) repository for full specifications, ADRs, and feature tasks.

## Install

### Download Prebuilt Binaries
Grab the archive for your platform (macOS `arm64`/`x86_64`, Linux `x86_64`, Windows `x86_64`) and its `.sha256` checksum from [GitHub Releases](https://github.com/YasserCherfaoui/ctx-cli/releases/latest).

### Build from Source with Cargo
```bash
cargo install --git https://github.com/YasserCherfaoui/ctx-cli --tag v0.3.0
```

## Build & Test

```bash
cargo build
cargo test
```

## Commands

```bash
ctx init [--name <project-name>]
ctx use <env>
ctx list
ctx projects [--prune]
ctx set <key> <value> [--secret]
ctx get <key> [--secret]
ctx unset <key> [--secret]
ctx status
ctx check
ctx run -- <command> [args...]
ctx export --json
ctx export --format <json|env> [--include-secrets]
```
