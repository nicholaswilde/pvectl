# Contributing Guide

`pvectl` accepts change requests using [GitHub pull requests](https://github.com/nicholaswilde/pvectl/pulls).

## :test_tube: Development & Quality Gates

Use [`task`](https://taskfile.dev/) as the primary command runner:

```bash
task check        # Type check code
task test         # Run formatting, clippy lints, and unit/integration tests
task test:ci      # Run full suite using CI profile
task fmt          # Format Rust sources
task lint:md      # Lint Markdown files with rumdl
task lint:toml    # Lint TOML files with taplo
```

## :rocket: Commit Convention

Use Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`) with lowercase imperative subjects.
