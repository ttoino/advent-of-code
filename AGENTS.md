# AGENTS.md

## Project Overview

Personal Advent of Code solutions.

**Type**: General-purpose project
**Package Manager**: None specified

## Development Environment

A Nix flake is present for local dev. If using direnv, it loads automatically:

```bash
direnv allow
```

Otherwise:

```bash
nix develop
```

## Running solutions

Each year/day is exposed as a Nix app:

```bash
nix run '.#<year>.day<day>'
```

For example:

```bash
nix run '.#2021.day03'
```

To verify the output against the expected answer:

```bash
nix run '.#<year>.day<day>.verify'
```

## Important — do not solve puzzles

This repository contains the user's personal Advent of Code solutions. Do **not** write, suggest, or complete puzzle solutions, algorithms, or answer-code. Only help with repository tooling, build/test infrastructure, formatting, documentation, or environment issues.

## CI Pipeline

GitHub Actions runs `nix flake check` on PRs/pushes to `main`/`develop`.

## Dependency Automation

This project uses **Renovate** for dependency updates. Renovate opens a single monthly PR grouping all GitHub Actions updates, plus a monthly lock-file maintenance PR that refreshes any lock files (e.g. `flake.lock`, `pnpm-lock.yaml`).

## License

GPL-3.0-or-later
