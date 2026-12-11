# Release validation — DotenvDelta 1.0.0

## Purpose

Small Rust developer tool for detecting drift between dotenv templates and actual configuration. Complements the existing desktop products with CLI, parsing, deterministic diagnostics, machine-readable output and automated validation.

## Scope

Read-only single-line dotenv subset. No editing, value comparison, secret detection, process execution or network calls. No Cargo dependencies. MIT application license. Rust runtime notices are bundled in the Windows package.

## Name check

Web searches on 2026-12-11 found an existing EnvParity product in this problem space and an env-twin package. Those names were rejected. A quoted search for DotenvDelta returned no matching product in the results inspected. This is an initial public-name check, not trademark clearance or a claim of global uniqueness. No package registry name has been reserved.

## Validation

Local Windows verification uses Rust 1.99.0 / MSVC x64. Unit and executable integration tests cover syntax, BOM/CRLF, comments, quoted values, invalid syntax, duplicate keys, deterministic comparison, JSON, read-only behavior, non-disclosure of sentinel values, size/encoding limits, flags and operational failures.

Cross-platform CI is supplied but has not run remotely. The packaged executable is unsigned. MSRV 1.85 is the edition baseline and has not been separately tested; the tested compiler is 1.99.0.

## Publication scope

The owner approved source and v1.0.0 Windows package publication to `caganbalkaya/DotenvDelta`. No crates.io publication or profile modification is included. Existing projects and privacy settings are untouched.

## Distribution

The release includes the Windows x64 ZIP, source ZIP and SHA256 checksums. The Windows archive was extracted and its executable, JSON report and two-case demo launcher were verified. The source archive was checked for required source, lockfile, tests and CI files. Real dotenv files and local publication helpers are excluded.

Check the repository's Actions tab for remote CI results. No badges or success claims are generated from unexecuted checks.
