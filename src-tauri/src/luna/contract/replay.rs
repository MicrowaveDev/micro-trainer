use super::*;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs::File, io::Read, path::PathBuf};

#[derive(Deserialize)]
struct Row {
    path: PathBuf,
    sha256: [u8; 32],
    candidates: usize,
    strict: bool,
    expected: Outcome,
}

#[derive(Deserialize, PartialEq)]
enum Outcome {
    Card(usize),
    Draft(Vec<Vec<usize>>),
    Abstain,
    Refused,
    Invalid,
}

fn observe(bytes: &[u8], candidates: usize) -> (Outcome, &'static str, &'static str) {
    match decode(bytes).and_then(|v| parse(&v, candidates)) {
        Ok(d) => match d.kind.as_str() {
            "card" => (Outcome::Card(d.choice), d.rule, "card"),
            "draft" => (
                Outcome::Draft(d.claims.into_iter().map(|c| c.sources).collect()),
                d.rule,
                "draft",
            ),
            "abstain" => (Outcome::Abstain, d.rule, "abstain"),
            _ => panic!("unexpected decision kind"),
        },
        Err("refusal") => (Outcome::Refused, "rejected", "refused"),
        Err("invalid response") => (Outcome::Invalid, "rejected", "invalid"),
        Err(_) => panic!("unexpected reader error"),
    }
}

#[test]
fn detects_swapped_valid_citations() {
    let expected = Outcome::Draft(vec![vec![1], vec![2]]);
    for (a, b, matches) in [(1, 2, true), (2, 1, false)] {
        let reply = json!({"kind":"draft","choice":0,"claims":[
            {"sentence":"First.","sources":[a]}, {"sentence":"Second.","sources":[b]}
        ]});
        let bytes = serde_json::to_vec(&fake(&reply.to_string())).unwrap();
        let (actual, _, _) = observe(&bytes, 2);
        assert!(matches!(actual, Outcome::Draft(_)));
        assert_eq!(actual == expected, matches);
    }
}

#[test]
#[ignore = "requires a verified private manifest"]
fn historical_responses() -> Result<()> {
    let path = std::env::var_os("MT_LUNA_REPLAY").ok_or("missing MT_LUNA_REPLAY")?;
    let manifest = File::open(path).map_err(|_| "cannot open manifest")?;
    let groups: [[Row; 30]; 6] =
        serde_json::from_reader(manifest).map_err(|_| "invalid manifest")?;
    let labels = [
        "source E", "paired A", "paired B", "typed A", "typed B", "simple C",
    ];
    let mut changes = 0;
    for (label, rows) in labels.into_iter().zip(groups) {
        let mut counts = BTreeMap::new();
        for row in rows {
            let bytes = checked_response(row.path, row.sha256)?;
            let (actual, rule, kind) = observe(&bytes, row.candidates);
            let changed = actual != row.expected;
            changes += usize::from(changed);
            *counts.entry((row.strict, rule, kind, changed)).or_insert(0) += 1;
        }
        for ((strict, rule, kind, changed), count) in counts {
            println!("{label} archived_strict={strict} rule={rule} outcome={kind} changed={changed} count={count}");
        }
    }
    assert_eq!(changes, 0, "historical decisions changed");
    Ok(())
}

fn checked_response(path: PathBuf, checksum: [u8; 32]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "cannot read response")?;
    if bytes.len() > MAX_BYTES {
        return Err("oversize response");
    }
    if Sha256::digest(&bytes)[..] != checksum {
        return Err("response checksum mismatch");
    }
    Ok(bytes)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SyntheticRow {
    folder: String,
    sha256: [u8; 32],
    candidates: usize,
    expected: Outcome,
}

#[test]
#[ignore = "requires the offline capture_demo.py synthetic run"]
fn synthetic_capture() -> Result<()> {
    let root = PathBuf::from(std::env::var_os("MT_LUNA_SYNTHETIC").ok_or("missing synthetic run")?);
    let manifest = std::env::var("MT_LUNA_SYNTHETIC_ROWS").map_err(|_| "missing synthetic rows")?;
    let rows: Vec<SyntheticRow> =
        serde_json::from_str(&manifest).map_err(|_| "invalid synthetic rows")?;
    let mut seen = std::collections::BTreeSet::new();
    if rows.is_empty() {
        return Err("empty synthetic run");
    }
    for row in rows {
        if row.folder.len() != 64
            || !row
                .folder
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || !(1..=10).contains(&row.candidates)
            || !seen.insert(row.folder.clone())
        {
            return Err("invalid synthetic row");
        }
        let folder = root.join(row.folder);
        let path = folder.join("response");
        if folder.is_symlink() || path.is_symlink() || !path.is_file() {
            return Err("invalid synthetic path");
        }
        let bytes = checked_response(path, row.sha256)?;
        let (actual, rule, kind) = observe(&bytes, row.candidates);
        if actual != row.expected {
            return Err("synthetic decision changed");
        }
        println!("origin=synthetic rule={rule} outcome={kind}");
    }
    println!("synthetic capture verified={}", seen.len());
    Ok(())
}
