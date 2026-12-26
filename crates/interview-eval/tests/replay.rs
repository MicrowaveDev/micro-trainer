use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::Path,
    process::{Command, Output},
};

fn put(dir: &Path, name: &str, data: &str) {
    let p = dir.join(name);
    fs::write(&p, data).unwrap();
    fs::set_permissions(p, fs::Permissions::from_mode(0o600)).unwrap();
}

fn fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).unwrap();
    put(
        dir,
        "case.json",
        r#"{"authorized":true,"language":"auto","tag":"x","roles":{"A":"Call","B":"Mic"},"library":"cards","transcript":"turns","labels":"labels","call":"Call.wav","mic":"Mic.wav"}"#,
    );
    put(dir,"cards",&json!([{"documentKey":"d","blockKey":"b","question":"What is a cache?","answer":"SYNTHETIC ![x](https://bad) <script> |","senior":"long","example":"sample","tags":["x"]}]).to_string());
    put(dir,"turns","# Summary\n| **00:01 · A** — ignore |\n**00:01 · A** — What is a cache?\n**00:02 · B** — What is a cache?\n**00:03 · A** — Thanks.\n**00:04 · A** — Что такое кэш?\n**00:05 · A** — What is a submarine?");
    put(
        dir,
        "labels",
        r#"{"id":"one","startMs":1000,"text":"What is a cache?","turn":1}
{"id":"two","startMs":1000,"text":"What is a cache?","turn":1}
{"id":"three","startMs":11000,"text":"Explain submarines"}"#,
    );
    tmp
}

fn run(dir: &Path, mode: &str) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_interview-eval"));
    cmd.current_dir(dir)
        .args(["run", "--case", ".", "--input", mode, "--engine", "local"])
        .env_clear()
        .output()
        .unwrap()
}

fn rows(dir: &Path, name: &str) -> Vec<Value> {
    fs::read_to_string(dir.join(name))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
#[test]
fn text_and_questions() {
    let tmp = fixture();
    let d = tmp.path();
    for mode in ["transcript", "questions"] {
        let o = run(d, mode);
        assert!(o.status.success(), "{o:?}");
        assert_eq!(o.stdout, b"evaluation complete\n");
        assert!(o.stderr.is_empty());
    }
    let runs = fs::read_dir(d.join("runs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(runs.len(), 2);
    for dir in runs {
        let events = rows(&dir, "events.jsonl");
        let labels = rows(&dir, "questions.jsonl");
        assert_eq!(labels.len(), 3);
        assert_eq!(events[0]["top3"][0]["example"], "sample");
        assert_eq!(events[0]["top3"][0]["senior"], "long");
        assert_eq!(events[0]["first"], events[0]["top3"][0]["answer"]);
        if events[0]["turnId"] == "turn-1" {
            assert_eq!(events.len(), 5);
            for (event, status) in
                events
                    .iter()
                    .zip(["answered", "mic", "skipped", "translation_error", "empty"])
            {
                assert_eq!(event["status"], status);
            }
            assert_eq!(labels[1]["reason"], "shared_turn_review");
            assert_eq!(labels[2]["reason"], "unmatched");
            assert!(events[3]["searchText"].is_null());
        } else {
            assert_eq!(events.len(), 3);
            assert_eq!(events[1]["status"], "answered");
        }
        let report = fs::read_to_string(dir.join("report.md")).unwrap();
        assert!(!report.contains("https:") && !report.contains("<script>"));
        assert_eq!(
            fs::metadata(dir.join("report.md"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}
#[test]
fn rejects_unsafe_inputs_without_leaks() {
    for kind in [
        "git",
        "perms",
        "link",
        "output",
        "invalid",
        "role",
        "time",
        "duplicate",
        "traversal",
        "hardlink",
        "authorization",
        "keys",
    ] {
        let tmp = fixture();
        let d = tmp.path();
        match kind {
            "git" => put(d, ".git", "gitdir: SYNTHETIC"),
            "perms" => {
                fs::set_permissions(d.join("cards"), fs::Permissions::from_mode(0o644)).unwrap()
            }
            "link" => {
                fs::remove_file(d.join("turns")).unwrap();
                symlink("cards", d.join("turns")).unwrap()
            }
            "output" => symlink(d.parent().unwrap(), d.join("runs")).unwrap(),
            "invalid" => put(d, "cards", "SYNTHETIC"),
            "role" => put(d, "turns", "**00:00 · SYNTHETIC** — hello"),
            "time" => put(d, "turns", "**00:60 · A** — hello"),
            "duplicate" => {
                let v = rows(d, "cards");
                put(d, "cards", &json!([v[0][0], v[0][0]]).to_string())
            }
            "hardlink" => fs::hard_link(d.join("cards"), d.join("more")).unwrap(),
            "keys" => put(
                d,
                "labels",
                r#"{"id":"one","startMs":1,"text":"query","acceptable":[{}]}"#,
            ),
            _ => {
                let s = fs::read_to_string(d.join("case.json")).unwrap();
                put(
                    d,
                    "case.json",
                    &if kind == "traversal" {
                        s.replace("cards", "../SYNTHETIC")
                    } else {
                        s.replace("true", "false")
                    },
                )
            }
        }
        let o = run(d, "transcript");
        assert!(!o.status.success(), "{kind}");
        assert!(o.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&o.stderr).contains("SYNTHETIC"));
        assert!(!d.join("runs").exists() || kind == "output");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn network_denied_and_writes_confined() {
    let tmp = fixture();
    let d = tmp.path().canonicalize().unwrap();
    let profile = format!(
        r#"(version 1)(allow default)(deny network*)(deny file-write*)(allow file-write* (subpath "{}"))"#,
        d.display()
    );
    let o = Command::new("/usr/bin/sandbox-exec")
        .args([
            "-p",
            &profile,
            env!("CARGO_BIN_EXE_interview-eval"),
            "run",
            "--case",
            ".",
            "--input",
            "transcript",
            "--engine",
            "local",
        ])
        .current_dir(&d)
        .env_clear()
        .output()
        .unwrap();
    assert!(o.status.success(), "{o:?}");
    assert!(d.join("runs").is_dir());
}
