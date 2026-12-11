# DotenvDelta

**Catch configuration drift before running your app.**

A small, read-only Rust CLI that compares a dotenv file against its template. Find missing keys, unexpected keys, empty values, duplicate definitions and invalid syntax — without printing configuration values.

No third-party crates. No telemetry. No network calls. No file changes.

## Quick start

Download and extract the [Windows package from Releases](https://github.com/caganbalkaya/DotenvDelta/releases/tag/v1.0.0). Run `start.bat` for a two-case demo using synthetic configuration files. No Rust installation is needed for the packaged executable.

PowerShell does not search the current directory for executables. For the included demo, open PowerShell in the extracted package folder and use an explicit relative path:

```powershell
.\dotenvdelta.exe --example .\examples\template.env --env .\examples\ready.env
```

For your own dotenv files, either copy `dotenvdelta.exe` into your project folder and run the commands below there, or invoke the executable by its full path. No PATH changes are required.

```powershell
.\dotenvdelta.exe
.\dotenvdelta.exe --example .env.example --env .env.local
.\dotenvdelta.exe --json > report.json
.\dotenvdelta.exe --allow-extra
```

If the extracted app is elsewhere, use PowerShell's call operator with a quoted executable path (replace the sample path):

```powershell
& 'C:\Tools\DotenvDelta\dotenvdelta.exe' --example .env.example --env .env
```

Input paths are resolved from your current working directory, not the executable's folder. If the app's directory is already on PATH, the bare `dotenvdelta.exe` command also works.

Defaults: `.env.example` and `.env`, resolved relative to your current working directory. Every empty value in the actual file is a finding, including extra keys when `--allow-extra` is used. Blank template values are allowed. Template values are never compared with actual values.

```text
DotenvDelta | 3 finding(s)
  missing_key      env      DATABASE_URL
  empty_value      env      API_TOKEN  line 3
  extra_key        env      OLD_FLAG  line 4
Values are omitted. Files were not modified.
```

## Automation

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | No findings |
| 1 | Configuration findings |
| 2 | Usage, input or output error |

`--json` emits a single JSON object to stdout for a completed check. Operational errors go to stderr, leave stdout empty and exit with code 2. JSON schema version 1 contains `passed`, `finding_count` and `findings`; each finding has `kind`, `source` (`example` or `env`), `key` and `line`. Unknown keys and line numbers use `null` when unavailable. Output order is deterministic. Do not interpret a missing report as a successful check.

```json
{"schema_version":1,"passed":false,"finding_count":1,"findings":[{"kind":"missing_key","source":"env","key":"DATABASE_URL","line":null}]}
```

## Supported syntax

- UTF-8, optional UTF-8 BOM, LF or CRLF; maximum 1 MiB per input.
- One assignment per line: `KEY=value`, optionally prefixed by `export`.
- ASCII keys matching `[A-Za-z_][A-Za-z0-9_]*`; keys are case-sensitive.
- Blank lines, full-line comments, single and double quoted values.
- In unquoted values, `#` starts a comment only at the start or after whitespace.
- Quoted values can have a trailing comment separated by whitespace. Double-quoted backslash escapes are recognized for locating the closing quote; values are not decoded.

This is a deliberately strict **single-line dotenv subset**, not a shell interpreter or a full dotenv loader. Multiline quoted values are reported as invalid. Variable interpolation, command substitution, type checking, required/optional schemas and value equality checks are outside scope. Whitespace inside quotes counts as a non-empty value. On duplicates, the first definition is used and the duplicate remains a finding.

Parsing stops at the first syntax error in each file. Later lines could be part of an unsupported multiline value and are not interpreted as key names. Keys parsed before the error remain available for comparison; keys defined later may therefore be reported as missing. Fix the syntax error and rerun before acting on comparison findings. Duplicate keys remain recoverable findings and do not stop parsing.

## Privacy and limits

Values are read into memory to parse each selected file, then discarded from the parsed model. They are never included in reports or diagnostics. The program does not execute dotenv content, read process environment values or search for other files. It does not encrypt memory or erase allocations. Key names and line numbers are visible in reports and may themselves reveal information; review reports before sharing them. This tool is not a secret scanner or a security certification.

Input paths are user-selected; filesystem links are resolved by the OS. Use trusted local files. No administrator access is required.

## Build and test

Rust 1.85+ with a working platform linker:

```sh
cargo test --locked --offline
cargo fmt --all --check
cargo clippy --all-targets --locked --offline -- -D warnings
cargo build --release --locked --offline
```

The Windows executable is `target/release/dotenvdelta.exe`. The code uses portable standard-library APIs; Windows is verified locally, and the included CI workflow tests Windows, Linux and macOS when run on GitHub. No CI success is claimed before publication.

## Project status

Version 1.0.0 is the first release. See [CHANGELOG.md](CHANGELOG.md) and [validation notes](docs/REVIEW.md).

## License

MIT © 2026 Çağan Balkaya. There are no third-party Cargo dependencies. The binary includes the Rust standard library, whose MIT/Apache-2.0 and bundled component notices are supplied with the Windows package.
