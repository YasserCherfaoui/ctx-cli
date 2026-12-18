# ctx-cli

Standalone Rust CLI for **`ctx`** (Local Developer Context & Environment Manager).

See the sibling [`ctx-docs`](https://github.com/YasserCherfaoui/ctx-docs) repository for full specifications, ADRs, and feature tasks.

## Build & Test

```bash
cargo build
cargo test
```

## Commands

```bash
ctx init [--name <project-name>]
ctx use <env>
ctx set <key> <value> [--secret]
ctx get <key> [--secret]
ctx status
ctx export --json
```
