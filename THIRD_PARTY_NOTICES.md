# Third-party notices

The application source is MIT licensed and has no third-party Cargo crates.

The compiled executable includes portions of the Rust standard library. Rust is generally dual licensed under MIT and Apache-2.0, with additional notices for bundled components. The Windows distribution includes the installed toolchain's `COPYRIGHT-library.html`, `COPYRIGHT.html` and `licenses/` directory in `licenses/rust/`. These are copied without alteration. See those files for the complete attribution and component terms.

GitHub Actions checkout is a CI-only external action, not bundled in the application. Building on Windows requires a separately installed Rust toolchain and compatible linker; their tooling licenses are not replaced by this project's license.
