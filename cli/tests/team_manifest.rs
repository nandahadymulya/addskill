use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const NO_SOURCE: &str = "--source must be a local Git repository";

/// Runs `sync` against a catalog that does not exist, so a manifest that passes
/// the static checks fails only when the first fetch is attempted.
fn sync(manifest: &[u8]) -> Output {
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("plugin.json"), manifest).unwrap();
    Command::new(env!("CARGO_BIN_EXE_addskill"))
        .current_dir(project.path())
        .args(["sync", "--client", "codex", "--manifest", "plugin.json"])
        .args(["--source", "absent"])
        .output()
        .unwrap()
}

#[test]
fn accepts_and_rejects_the_shared_examples_before_fetching() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/team-manifests");
    let index: Value =
        serde_json::from_slice(&fs::read(examples.join("index.json")).unwrap()).unwrap();
    for example in index.as_array().unwrap() {
        let file = example["file"].as_str().unwrap();
        let output = sync(&fs::read(examples.join(file)).unwrap());
        assert!(!output.status.success(), "{file}");
        let error = String::from_utf8_lossy(&output.stderr);
        if example["sync"].as_bool().unwrap() {
            assert!(error.contains(NO_SOURCE), "{file}: {error}");
            continue;
        }
        assert!(!error.contains(NO_SOURCE), "{file}: {error}");
        for expected in example["errors"].as_array().unwrap() {
            let expected = expected.as_str().unwrap();
            assert!(
                error.contains(expected),
                "{file}: missing {expected:?} in {error}"
            );
        }
    }
}

#[test]
fn rejects_an_oversize_manifest() {
    let output = sync(&vec![b' '; 64 * 1024 + 1]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("Manifest exceeds 64 KiB."));
}
