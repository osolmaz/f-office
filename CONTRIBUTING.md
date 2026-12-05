# Contributing to F-Office

Thank you for contributing to F-Office!

## Reporting bugs and Word layout mismatches

- **Layout or page-break mismatch against Microsoft Word:** run a [Fidelity Check](https://f-office.org/check) (drop the `.docx` on `f-office.org/check`, use **Compare with Word…** in `@f-office/docs-react`, or run `foffice report <file> --access public-link --wait`) and paste the resulting check URL in your issue. Fidelity Check compares your pages against Microsoft Word, deletes uploaded files after 30 days by default (with instant erase), and never exposes the `.docx` file to other viewers.
- **Do not attach private, confidential, or third-party copyrighted documents** directly to GitHub issues or pull requests. For non-layout bugs or test cases, attach a small, hand-written synthetic DOCX file.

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

## Commits, changelog & licensing

- Add a short user-facing bullet under `## [Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md) for notable features, fixes, or breaking changes.
- Use [Conventional Commits](https://www.conventionalcommits.org/) and sign off commits with `git commit -s` (Developer Certificate of Origin).
- Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in F-Office is licensed under the MIT License (`MIT`), without additional terms or conditions.
