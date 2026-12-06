# Agent Instructions

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. It covers the development
workflow, code and rustdoc style, commit format, and AI disclosure. This file
only adds pointers to documentation and developer tooling.

## Human in the Loop

A human must stay in the loop: they review and understand every change before
it is submitted, and they remain responsible for it. Disclose non-trivial LLM
usage in the commit message and/or pull request description.

## Documentation

- API documentation is rustdoc in the crates `uefi`, `uefi-raw`, and
  `uefi-macros`.
- Follow the UEFI specification. Handle deviations of real-world firmware
  robustly, but describe them generically (for example, "not all firmware
  ..."). Do not rely on internals of a specific firmware implementation, such
  as edk2. Mention them only where they help users, for example to explain a
  known firmware bug.
- `uefi-raw` follows [`uefi-raw/api_guidelines.md`](uefi-raw/api_guidelines.md).
- User-visible changes need an entry in the `[Unreleased]` section of the
  affected crate's `CHANGELOG.md`. The top-level `CHANGELOG.md` only links to
  them.
- The book in `book/src/` is built with mdBook (`mdbook build book`). New pages
  must be listed in `book/src/SUMMARY.md`.

## Developer Tooling

- `cargo xtask` runs all builds and checks. `cargo xtask help` lists the
  commands.
- If Nix is available, `nix develop` (or direnv) provides all tools, including
  QEMU and mdBook.
- `cargo xtask run` builds `uefi-test-runner` and runs the integration tests in
  QEMU. Use `--headless` without a display.
- `device_path_gen.rs` in `uefi` and `uefi-raw` is generated. Edit
  `xtask/src/device_path/spec.rs` and run `cargo xtask gen-code`.
- The [debugging guide](book/src/how_to/debugging.md) shows how to debug UEFI
  applications with GDB and QEMU.
- CI runs these checks, besides builds and tests:

  ```sh
  cargo xtask fmt --check
  cargo xtask clippy --warnings-as-errors
  cargo xtask doc --warnings-as-errors --document-private-items
  cargo xtask gen-code --check
  cargo xtask check-raw
  typos
  ```
