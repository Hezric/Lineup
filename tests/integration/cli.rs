use serde_json::Value;
use std::io::Write;
use std::process::Command;
use std::process::Stdio;

#[test]
fn stdin_toml_uses_manifest_validation() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lineup"))
        .args(["plan", "--manifest", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"schemaVersion = 1\n[[entries]]\nname = 'bad/name'\npath = 'C:\\app.exe'\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(value["problems"][0]["path"], "/entries/0/name");
}

struct EmptyBackend;
impl lineup::Backend for EmptyBackend {
    fn inventory(&self) -> Result<lineup::Inventory, String> {
        Ok(lineup::Inventory::default())
    }
    fn target_exists(&self, _: &str) -> bool {
        true
    }
}

fn input(args: &[&str], raw: impl AsRef<[u8]>) -> (i32, Value) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let (value, code) =
        lineup::cli::execute_with_stdin_and_backend(&args, raw.as_ref(), || Ok(EmptyBackend));
    (code, value)
}

fn spawn_input(args: &[&str], raw: impl AsRef<[u8]>) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lineup"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(raw.as_ref()).unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        serde_json::from_slice(&out.stdout).unwrap(),
    )
}

#[test]
fn manifest_formats_and_argument_validation() {
    for raw in [
        " # comment\nschemaVersion = 1\n[[entries]]\nname = 'example'\npath = 'C:\\app.exe'\n",
        " \n{\"schemaVersion\":1,\"entries\":[{\"name\":\"example\",\"path\":\"C:\\\\app.exe\"}]}",
    ] {
        let (code, value) = input(&["plan", "--manifest", "-"], raw);
        assert_ne!(code, 2, "{value}");
    }
    let (code, value) = input(
        &["plan", "--manifest", "-"],
        "schemaVersion = 1\n[[entries]\n",
    );
    assert_eq!(code, 2);
    let reason = value["problems"][0]["reason"].as_str().unwrap();
    assert!(
        reason.contains("line 2") && reason.contains("column"),
        "{reason}"
    );
    let (code, _) = input(&["plan", "--manifest", "-", "--name", "x"], "{}");
    assert_eq!(code, 2);
    let (code, value) = input(
        &[
            "plan",
            "--name",
            "bad/name",
            "--path",
            "C:\\app.exe",
            "--delay",
            "30",
        ],
        "",
    );
    assert_eq!(code, 2);
    assert_eq!(value["problems"][0]["path"], "/entries/0/name");
    let (code, value) = input(&["plan", "--name", "example", "--path", "C:\\app.exe"], "");
    assert_ne!(code, 2, "{value}");
    if code == 0 {
        let desired = &value["plan"]["entries"][0]["desired"];
        assert_eq!(desired["scope"], "user");
        assert_eq!(desired["arguments"], "");
        assert_eq!(desired["enabled"], true);
        assert_eq!(desired["elevated"], false);
    }
}

#[test]
fn single_entry_options_share_manifest_field_validation() {
    for (option, value, path) in [
        (
            "--working-directory",
            "relative",
            "/entries/0/workingDirectory",
        ),
        ("--scope", "invalid", "/entries/0/scope"),
        ("--elevated", "invalid", "/entries/0/elevated"),
        ("--delay", "-1", "/entries/0/delaySeconds"),
        ("--delay", "later", "/entries/0/delaySeconds"),
        ("--priority", "11", "/entries/0/priority"),
        ("--enabled", "invalid", "/entries/0/enabled"),
    ] {
        let (code, output) = input(
            &[
                "apply",
                "--name",
                "example",
                "--path",
                "C:\\app.exe",
                "--arguments",
                "/q",
                option,
                value,
            ],
            "",
        );
        assert_eq!(code, 2, "{option}: {output}");
        assert_eq!(output["problems"][0]["path"], path);
    }
}

#[test]
fn every_help_and_input_failure_is_one_json_document() {
    for (args, expected) in [(vec!["--version"], 0), (vec!["invalid"], 2)] {
        let output = Command::new(env!("CARGO_BIN_EXE_lineup"))
            .args(&args)
            .output()
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(expected), "{args:?}: {value}");
    }
    for args in [
        vec![],
        vec!["--help"],
        vec!["--version"],
        vec!["invalid"],
        vec!["list", "unexpected"],
        vec!["plan", "--manifest", "does-not-exist.json"],
        vec!["apply", "--manifest", "tests/fixtures/invalid.json"],
    ] {
        let (code, value) = input(&args, "");
        let expected = if args.is_empty() || args[0].starts_with("--") {
            0
        } else {
            2
        };
        assert_eq!(code, expected, "{args:?}: {value}");
    }
    for command in ["list", "check", "plan", "apply", "remove", "run", "schema"] {
        let (code, value) = input(&[command, "--help"], "");
        assert_eq!(code, 0);
        assert!(value["help"].as_str().unwrap().contains("Exit codes"));
    }
}

#[test]
fn published_schema_cannot_drift_from_rust_types() {
    let published: Value =
        serde_json::from_str(include_str!("../../manifest.schema.json")).unwrap();
    assert_eq!(
        published,
        lineup::management::schema(),
        "regenerate with lineup schema"
    );
}

#[test]
fn aliases_schema_and_command_arity_keep_the_json_contract() {
    for args in [vec!["-h"], vec!["list", "-h"], vec!["-V"]] {
        let (code, value) = input(&args, "");
        assert_eq!(code, 0, "{args:?}: {value}");
        assert_eq!(value["ok"], true);
        assert!(value.get("help").is_some() || value.get("version").is_some());
    }
    let (code, value) = input(&["schema"], "");
    assert_eq!(code, 0);
    assert_eq!(value, lineup::management::schema());
    for args in [
        vec!["plan"],
        vec!["apply"],
        vec!["remove"],
        vec!["run", "a", "b"],
        vec!["schema", "extra"],
    ] {
        let (code, value) = input(&args, "");
        assert_eq!(code, 2, "{args:?}: {value}");
        assert_eq!(value["ok"], false);
        assert!(value["error"].as_str().unwrap().contains("invalid"));
    }
}

#[test]
fn single_entry_parser_rejects_duplicate_missing_and_unknown_options() {
    for (args, error) in [
        (
            vec!["plan", "--name", "x", "--name", "y"],
            "duplicate option",
        ),
        (vec!["plan", "--name"], "missing option value"),
        (vec!["plan", "--unknown", "x"], "invalid command or options"),
    ] {
        let (code, value) = input(&args, "");
        assert_eq!(code, 2);
        assert_eq!(value["error"], error);
    }
    // Invalid names stop before native dispatch while exercising boolean parsing.
    for flags in [
        vec!["--elevated", "--enabled"],
        vec!["--elevated", "false", "--enabled", "true"],
    ] {
        let mut args = vec!["plan", "--name", "bad/name", "--path", "C:\\app.exe"];
        args.extend(flags);
        let (code, value) = input(&args, "");
        assert_eq!(code, 2);
        let problems = value["problems"].as_array().unwrap();
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0]["path"], "/entries/0/name");
    }
}

#[test]
fn malformed_json_and_non_utf8_stdin_are_json_failures() {
    let (code, value) = input(&["plan", "--manifest", "-"], "{");
    assert_eq!(code, 2);
    assert_eq!(value["ok"], false);
    assert_eq!(value["problems"][0]["path"], "");
    let (code, value) = spawn_input(&["plan", "--manifest", "-"], [0xff, 0xfe]);
    assert_eq!(code, 2);
    assert_eq!(value["ok"], false);
    assert!(value["error"].as_str().unwrap().contains("UTF-8"));
}

#[test]
fn utf8_bom_preserves_manifest_format_detection_and_field_validation() {
    for raw in [
        "\u{feff} {\"schemaVersion\":1,\"entries\":[{\"name\":\"bad/name\",\"path\":\"C:\\\\app.exe\"}]}",
        "\u{feff}schemaVersion = 1\n[[entries]]\nname = 'bad/name'\npath = 'C:\\app.exe'\n",
    ] {
        let (code, value) = input(&["plan", "--manifest", "-"], raw);
        assert_eq!(code, 2);
        assert_eq!(value["problems"][0]["path"], "/entries/0/name", "{value}");
    }
}
