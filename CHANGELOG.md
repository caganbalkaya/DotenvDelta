# Changelog

## Unreleased

- Stop parsing a file after its first syntax error so unsupported multiline value contents cannot be reinterpreted as key names in reports.
- Add regression coverage for single/double quotes, both input files, terminal/JSON output, and `--allow-extra`.

## 1.0.0 — 2026-12-11

- Read-only dotenv/template comparison with missing, extra, empty, duplicate and syntax findings.
- Stable JSON schema, deterministic reports and CI-friendly exit codes.
- UTF-8/BOM and CRLF support, bounded reads, values omitted from diagnostics.
- Dependency-free Rust implementation, Windows demo launcher and cross-platform CI definition.
