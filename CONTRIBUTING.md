# Contributing to F-Office

Thank you for contributing to F-Office!

## Reporting bugs

- Do **not** attach private, confidential, or third-party copyrighted documents to issues or pull requests. Reproduce bugs with small, hand-written synthetic DOCX files.

## Development checks

Before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For JavaScript/TypeScript changes under `packages/core/` or `packages/docs/`:

```sh
node packages/core/scripts/build.mjs
node packages/core/scripts/smoke.mjs
node packages/docs/scripts/build.mjs
node packages/docs/scripts/smoke.mjs
```

## Commits & licensing

- Use [Conventional Commits](https://www.conventionalcommits.org/) and sign off commits with `git commit -s` (Developer Certificate of Origin).
- Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in F-Office is licensed under the Apache License, Version 2.0 (`Apache-2.0`), without additional terms or conditions.
