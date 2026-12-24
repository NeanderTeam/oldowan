use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
use tempfile::TempDir;

struct Kit {
    home: TempDir,
}
impl Kit {
    fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
        }
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_oldowan"));
        command.env("OLDOWAN_HOME", self.home.path());
        command
    }
    fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }
    fn ok(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }
    fn add(&self, code: &str, runtime: &str) {
        self.ok(&["init"]);
        let source = self.home.path().join("script.py");
        fs::write(&source, code).unwrap();
        self.ok(&[
            "add",
            "--local",
            source.to_str().unwrap(),
            "--name",
            "demo",
            "--runtime",
            runtime,
        ]);
    }
}

#[test]
fn branding_and_config_use_oldowan() {
    let kit = Kit::new();
    assert_eq!(kit.ok(&["--version"]).stdout, b"oldowan 0.1.0\n");
    let help = String::from_utf8(kit.ok(&["--help"]).stdout).unwrap();
    assert!(help.contains("oldowan <COMMAND>"));
    kit.ok(&["init"]);
    assert!(kit.home.path().join("config/oldowan.toml").is_file());
}

#[test]
fn registration_lifecycle_and_duplicate_protection() {
    let kit = Kit::new();
    assert!(!kit.run(&["list"]).status.success());
    kit.add("print('hello')", "python3");
    kit.ok(&["init"]);
    assert_eq!(kit.ok(&["list", "--names"]).stdout, b"demo\n");
    assert!(
        String::from_utf8(kit.ok(&["info", "demo"]).stdout)
            .unwrap()
            .contains("sha256")
    );
    let source = kit.home.path().join("script.py");
    assert!(
        !kit.run(&[
            "add",
            "--local",
            source.to_str().unwrap(),
            "--name",
            "demo",
            "--runtime",
            "python3"
        ])
        .status
        .success()
    );
    kit.ok(&["remove", "demo"]);
    assert!(kit.ok(&["list", "--names"]).stdout.is_empty());
    assert!(!kit.home.path().join("cache/tools/demo").exists());
    assert!(!kit.run(&["info", "demo"]).status.success());
}

#[test]
fn invalid_names_and_missing_sources_do_not_register() {
    let kit = Kit::new();
    kit.ok(&["init"]);
    for name in ["../escape", "nested/tool", "", ".", "-flag"] {
        assert!(
            !kit.run(&[
                "add",
                "--name",
                name,
                "--local",
                "/nonexistent-script",
                "--runtime",
                "python3"
            ])
            .status
            .success()
        );
    }
    assert!(
        !kit.run(&[
            "add",
            "--name",
            "valid",
            "--local",
            "/nonexistent-script",
            "--runtime",
            "python3"
        ])
        .status
        .success()
    );
    assert!(kit.ok(&["list", "--names"]).stdout.is_empty());
    kit.ok(&["sync"]);
}

#[test]
fn tampered_missing_cache_and_unknown_runtime_fail_closed() {
    let kit = Kit::new();
    kit.add("print('not executed')", "oldowan-nonexistent-runtime-1234");
    assert!(!kit.run(&["doctor"]).status.success());
    assert!(!kit.run(&["run", "demo"]).status.success());
    let cached = kit.home.path().join("cache/tools/demo/script.py");
    fs::write(&cached, "changed").unwrap();
    let output = kit.run(&["run", "demo"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("integrity check failed"));
    fs::remove_file(cached).unwrap();
    assert!(!kit.run(&["run", "demo"]).status.success());
}

#[test]
fn local_sync_restores_only_matching_missing_content() {
    let kit = Kit::new();
    kit.add("original", "python3");
    let cached = kit.home.path().join("cache/tools/demo/script.py");
    fs::remove_file(&cached).unwrap();
    kit.ok(&["sync"]);
    assert_eq!(fs::read(&cached).unwrap(), b"original");
    fs::write(&cached, "tampered").unwrap();
    assert!(!kit.run(&["sync"]).status.success());
    assert_eq!(fs::read(&cached).unwrap(), b"tampered");
    fs::remove_file(&cached).unwrap();
    fs::write(kit.home.path().join("script.py"), "changed").unwrap();
    assert!(!kit.run(&["sync"]).status.success());
    assert!(!cached.exists());
    assert!(!kit.run(&["update", "demo", "--yes"]).status.success());
}

#[test]
fn manifest_paths_and_versions_are_validated() {
    let kit = Kit::new();
    kit.add("pass", "python3");
    let path = kit.home.path().join("config/oldowan.toml");
    let original = fs::read_to_string(&path).unwrap();
    fs::write(&path, original.replace("version = 1", "version = 99")).unwrap();
    assert!(!kit.run(&["list"]).status.success());
    fs::write(
        &path,
        original.replace("file = \"script.py\"", "file = \"../outside.py\""),
    )
    .unwrap();
    assert!(!kit.run(&["run", "demo"]).status.success());
}

#[test]
#[cfg(unix)]
fn runner_preserves_args_stdio_cwd_and_exit_status_offline() {
    let kit = Kit::new();
    kit.add("import os, sys\nprint(repr(sys.argv[1:]))\nprint(input())\nprint(os.getcwd())\nprint('stderr-marker', file=sys.stderr)\nsys.exit(7)\n", "python3");
    // The source is no longer required once cached.
    fs::remove_file(kit.home.path().join("script.py")).unwrap();
    kit.ok(&["doctor"]);
    let mut child = kit
        .command()
        .args(["run", "demo", "two words", "--flag", "$(touch injected)"])
        .current_dir(kit.home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"stdin-marker\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(7));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("['two words', '--flag', '$(touch injected)']"));
    assert!(stdout.contains("stdin-marker"));
    assert!(stdout.contains(kit.home.path().to_str().unwrap()));
    assert_eq!(output.stderr, b"stderr-marker\n");
    assert!(!kit.home.path().join("injected").exists());
}
