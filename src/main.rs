use dotenvdelta::{compare, json, parse};
use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

const HELP: &str = "DotenvDelta 1.0.0 — compare keys, keep values private\n\nUsage: dotenvdelta [--example PATH] [--env PATH] [--json] [--allow-extra]\n\n  --example PATH   Template (default: .env.example)\n  --env PATH       Actual dotenv file (default: .env)\n  --json           Versioned JSON report to stdout\n  --allow-extra    Allow keys absent from the template\n  -h, --help       Show help\n  -V, --version    Show version\n\nExit: 0 clean, 1 findings, 2 usage/input error. Read-only; no values printed.\n";

fn read(path: &Path) -> Result<String, &'static str> {
    let file = File::open(path).map_err(|_| "cannot open input file")?;
    if !file
        .metadata()
        .map_err(|_| "cannot inspect input file")?
        .is_file()
    {
        return Err("input must be a regular file");
    }
    let mut bytes = Vec::new();
    file.take(1_048_577)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read input file")?;
    if bytes.len() > 1_048_576 {
        return Err("input exceeds 1 MiB limit");
    }
    String::from_utf8(bytes).map_err(|_| "input must be UTF-8 (UTF-8 BOM accepted)")
}

fn run() -> Result<u8, &'static str> {
    let mut example = ".env.example".into();
    let mut actual = ".env".into();
    let mut json_mode = false;
    let mut allow_extra = false;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--example") => example = args.next().ok_or("--example requires a path")?,
            Some("--env") => actual = args.next().ok_or("--env requires a path")?,
            Some("--json") => json_mode = true,
            Some("--allow-extra") => allow_extra = true,
            Some("-h" | "--help") => {
                print_stdout(HELP)?;
                return Ok(0);
            }
            Some("-V" | "--version") => {
                print_stdout("dotenvdelta 1.0.0\n")?;
                return Ok(0);
            }
            _ => return Err("unknown argument; use --help"),
        }
    }
    let example = read(Path::new(&example)).map_err(|e| {
        eprintln!("Example input: {e}");
        "could not load template"
    })?;
    let actual = read(Path::new(&actual)).map_err(|e| {
        eprintln!("Env input: {e}");
        "could not load dotenv file"
    })?;
    let findings = compare(
        parse(&example, "example"),
        parse(&actual, "env"),
        allow_extra,
    );
    let output = if json_mode {
        format!("{}\n", json(&findings))
    } else {
        let mut s = format!("DotenvDelta | {} finding(s)\n", findings.len());
        if findings.is_empty() {
            s.push_str("PASS — dotenv keys match and values are non-empty.\n");
        }
        for f in &findings {
            s.push_str(&format!(
                "  {:<16} {:<8} {}{}\n",
                f.kind,
                f.source,
                f.key.as_deref().unwrap_or("(invalid line)"),
                f.line.map_or(String::new(), |n| format!("  line {n}"))
            ));
        }
        s.push_str("Values are omitted. Files were not modified.\n");
        s
    };
    print_stdout(&output)?;
    Ok(u8::from(!findings.is_empty()))
}

fn print_stdout(s: &str) -> Result<(), &'static str> {
    match io::stdout().lock().write_all(s.as_bytes()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(_) => Err("could not write report"),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("DotenvDelta: {e}");
            ExitCode::from(2)
        }
    }
}
