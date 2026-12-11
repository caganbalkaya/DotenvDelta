use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new(example: &[u8], actual: &[u8]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "dotenvdelta-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("template"), example).unwrap();
        fs::write(dir.join("actual"), actual).unwrap();
        Self(dir)
    }
    fn run(&self, flags: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_dotenvdelta"))
            .arg("--example")
            .arg(self.0.join("template"))
            .arg("--env")
            .arg(self.0.join("actual"))
            .args(flags)
            .output()
            .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn clean_exit_and_no_rewrites() {
    let f = Fixture::new(b"KEY=\n", b"KEY=PRIVATE_SENTINEL\n");
    let before = fs::read(f.0.join("actual")).unwrap();
    let o = f.run(&[]);
    assert_eq!(o.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("PRIVATE_SENTINEL"));
    assert_eq!(before, fs::read(f.0.join("actual")).unwrap());
}
#[test]
fn findings_exit_and_json() {
    let f = Fixture::new(
        b"NEEDED=\nEMPTY=\n",
        b"EMPTY=\"\"\nEXTRA=PRIVATE_SENTINEL\n",
    );
    let o = f.run(&["--json"]);
    assert_eq!(o.status.code(), Some(1));
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("\"finding_count\":3"));
    assert!(s.contains("missing_key"));
    assert!(!s.contains("PRIVATE_SENTINEL"));
    assert!(o.stderr.is_empty());
}
#[test]
fn allow_extra() {
    let f = Fixture::new(b"A=\n", b"A=ok\nB=ok");
    assert_eq!(f.run(&["--allow-extra"]).status.code(), Some(0));
    assert_eq!(f.run(&[]).status.code(), Some(1));
}
#[test]
fn invalid_utf8_and_size_limit() {
    for bytes in [vec![0xff], vec![b'x'; 1_048_577]] {
        let f = Fixture::new(b"A=", &bytes);
        let o = f.run(&["--json"]);
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
    }
}
#[test]
fn invalid_line_and_duplicate_are_reported() {
    let f = Fixture::new(b"A=\nA=\n", b"A=\"PRIVATE_SENTINEL\n");
    let o = f.run(&["--json"]);
    assert_eq!(o.status.code(), Some(1));
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(s.contains("duplicate_key"));
    assert!(s.contains("invalid_syntax"));
    assert!(!s.contains("PRIVATE_SENTINEL"));
}
#[test]
fn errors_are_actionable_and_do_not_echo_arguments() {
    let o = Command::new(env!("CARGO_BIN_EXE_dotenvdelta"))
        .arg("--PRIVATE_SENTINEL")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o.stderr).contains("PRIVATE_SENTINEL"));
    let o = Command::new(env!("CARGO_BIN_EXE_dotenvdelta"))
        .arg("--env")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    let f = Fixture::new(b"A=", b"A=ok");
    fs::remove_file(f.0.join("actual")).unwrap();
    assert_eq!(f.run(&[]).status.code(), Some(2));
}
#[test]
fn help_and_version() {
    for flag in ["--help", "--version"] {
        let o = Command::new(env!("CARGO_BIN_EXE_dotenvdelta"))
            .arg(flag)
            .output()
            .unwrap();
        assert!(o.status.success());
        assert!(String::from_utf8_lossy(&o.stdout).contains("1.0.0"));
    }
}

#[test]
fn malformed_multiline_values_do_not_become_reported_keys() {
    for quote in ["'", "\""] {
        let input = format!(
            "SAFE=ok\nMULTILINE={quote}first line\nPRIVATE_SENTINEL=hidden\n{quote}\nLATER=ok\n"
        );
        for malformed_template in [false, true] {
            let f = if malformed_template {
                Fixture::new(input.as_bytes(), b"SAFE=ok\n")
            } else {
                Fixture::new(b"SAFE=\n", input.as_bytes())
            };
            for flags in [&[][..], &["--json"][..], &["--json", "--allow-extra"][..]] {
                let output = f.run(flags);
                assert_eq!(output.status.code(), Some(1));
                let report = String::from_utf8(output.stdout).unwrap();
                assert!(report.contains("invalid_syntax"));
                assert!(
                    !report.contains("PRIVATE_SENTINEL"),
                    "multiline value leaked as a key"
                );
                assert!(
                    !report.contains("LATER"),
                    "parsing must stop after ambiguous syntax"
                );
                assert!(output.stderr.is_empty());
            }
        }
    }
}
