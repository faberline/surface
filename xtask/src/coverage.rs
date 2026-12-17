//! Checks `docs/material-coverage.json`.

use anyhow::{bail, Result};
use serde_json::Value;
use std::path::Path;

use crate::workspace::Workspace;

const TRACKS: [&str; 3] = ["canvas_native", "canvas_web", "html"];
const STATUSES: [&str; 4] = ["complete", "partial", "declared", "none"];
const PIN_PREFIX: &str = "https://github.com/faberline/surface/tree/";

fn is_pinned(link: &str) -> bool {
    link.strip_prefix(PIN_PREFIX).is_some_and(|rest| {
        let sha = rest.split(['/', '#']).next().unwrap_or("");
        sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

/// Relative file targets of Markdown links in `text`. They resolve against `docs/`.
fn relative_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        rest = &rest[i + 2..];
        let Some(j) = rest.find(')') else { break };
        let target = rest[..j].split('#').next().unwrap_or("");
        if !target.is_empty() && !target.contains("://") && !target.starts_with("mailto:") {
            out.push(target.to_string());
        }
        rest = &rest[j..];
    }
    out
}

fn collect_strings<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::String(s) => out.push(s),
        Value::Array(a) => a.iter().for_each(|v| collect_strings(v, out)),
        Value::Object(o) => o.values().for_each(|v| collect_strings(v, out)),
        _ => {}
    }
}

fn check_track(root: &Path, id: &str, name: &str, track: &Value, found: &mut Vec<String>) {
    let at = format!("{id}.{name}");
    let status = track.get("status").and_then(Value::as_str).unwrap_or("");
    if !STATUSES.contains(&status) {
        found.push(format!("{at}: unknown status `{status}`"));
        return;
    }
    let evidence: Vec<&str> = track
        .get("evidence")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let (mut repo_test, mut run) = (false, false);
    for item in &evidence {
        if item.starts_with("https://") {
            if is_pinned(item) {
                run = true;
            } else {
                found.push(format!("{at}: link is not pinned to a commit: {item}"));
            }
        } else if root.join(item).is_file() {
            if item.contains("/tests/") {
                repo_test = true;
            }
            if item.starts_with("docs/evidence/") {
                run = true;
            }
        } else {
            found.push(format!("{at}: evidence file does not exist: {item}"));
        }
    }
    match status {
        "complete" if !(repo_test && run) => found.push(format!(
            "{at}: `complete` needs a test file in the repo and a pinned run"
        )),
        "partial" if evidence.is_empty() => {
            found.push(format!("{at}: `partial` needs at least one evidence entry"))
        }
        _ => {}
    }
}

/// Return one message for each problem in `json`. Paths resolve against `root`.
pub fn problems(root: &Path, json: &str) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(doc) = serde_json::from_str::<Value>(json) else {
        return vec!["file is not valid JSON".into()];
    };
    if doc
        .get("not_run")
        .and_then(Value::as_array)
        .is_none_or(|a| a.is_empty())
    {
        found.push("`not_run` must list what no run covers".into());
    }
    let families = doc
        .get("families")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    for row in families {
        let id = row.get("id").and_then(Value::as_str).unwrap_or("?");
        if !seen.insert(id) {
            found.push(format!("{id}: duplicate family id"));
        }
        let spec_ok = row
            .get("spec")
            .and_then(Value::as_str)
            .is_some_and(|s| s.starts_with("https://m3.material.io/"));
        if !spec_ok {
            found.push(format!("{id}: spec must be an m3.material.io link"));
        }
        match row.get("stitch_audit").and_then(Value::as_str) {
            None => found.push(format!("{id}: stitch_audit link is missing")),
            Some(path) if !root.join(path).is_file() => {
                found.push(format!("{id}: stitch_audit file does not exist: {path}"))
            }
            Some(_) => {}
        }
        let mut texts = Vec::new();
        collect_strings(row, &mut texts);
        for text in texts {
            for target in relative_links(text) {
                if !root.join("docs").join(&target).exists() {
                    found.push(format!("{id}: linked file does not exist: {target}"));
                }
            }
        }
        for name in TRACKS {
            match row.get("tracks").and_then(|t| t.get(name)) {
                Some(track) => check_track(root, id, name, track, &mut found),
                None => found.push(format!("{id}: track `{name}` is missing")),
            }
        }
    }
    found
}

pub fn run(ws: &Workspace) -> Result<()> {
    let path = ws.root.join("docs/material-coverage.json");
    let json = std::fs::read_to_string(&path)?;
    let found = problems(&ws.root, &json);
    if !found.is_empty() {
        for p in &found {
            eprintln!("coverage: {p}");
        }
        bail!("{} problem(s) in docs/material-coverage.json", found.len());
    }
    println!("coverage: docs/material-coverage.json ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn tree(files: &[&str]) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "xtask-coverage-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        for f in files {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        }
        root
    }

    fn pinned() -> String {
        format!("https://github.com/faberline/surface/tree/{SHA}/docs/evidence/md3/x")
    }

    fn track(status: &str, evidence: Vec<String>) -> Value {
        json!({"status": status, "evidence": evidence, "note": "n"})
    }

    fn good() -> Value {
        json!({
            "not_run": ["Safari"],
            "families": [{
                "id": "buttons",
                "spec": "https://m3.material.io/components/buttons/overview",
                "stitch_audit": "docs/stitch-md3/buttons.md",
                "variant_review": "See [audit](stitch-md3/buttons.md).",
                "tracks": {
                    "canvas_native": track("complete", vec!["crates/a/tests/t.rs".into(), pinned()]),
                    "canvas_web": track("partial", vec!["crates/a/tests/t.rs".into()]),
                    "html": track("declared", vec![])
                }
            }]
        })
    }

    const FILES: &[&str] = &["docs/stitch-md3/buttons.md", "crates/a/tests/t.rs"];

    fn check(v: &Value) -> Vec<String> {
        problems(&tree(FILES), &v.to_string())
    }

    fn has(found: &[String], needle: &str) -> bool {
        found.iter().any(|p| p.contains(needle))
    }

    #[test]
    fn valid_file_has_no_problems() {
        assert_eq!(check(&good()), Vec::<String>::new());
    }

    #[test]
    fn invalid_json_is_a_problem() {
        assert!(has(&problems(&tree(&[]), "{"), "JSON"));
    }

    #[test]
    fn missing_stitch_audit_link_fails() {
        let mut v = good();
        v["families"][0]
            .as_object_mut()
            .unwrap()
            .remove("stitch_audit");
        assert!(has(&check(&v), "stitch_audit"));
    }

    #[test]
    fn stitch_audit_to_missing_file_fails() {
        let mut v = good();
        v["families"][0]["stitch_audit"] = json!("docs/stitch-md3/gone.md");
        assert!(has(&check(&v), "docs/stitch-md3/gone.md"));
    }

    #[test]
    fn evidence_path_to_missing_file_fails() {
        let mut v = good();
        v["families"][0]["tracks"]["canvas_web"]["evidence"] = json!(["crates/a/tests/gone.rs"]);
        assert!(has(&check(&v), "crates/a/tests/gone.rs"));
    }

    #[test]
    fn relative_markdown_link_to_missing_file_fails() {
        let mut v = good();
        v["families"][0]["variant_review"] = json!("See [audit](stitch-md3/gone.md).");
        assert!(has(&check(&v), "stitch-md3/gone.md"));
    }

    #[test]
    fn web_links_and_anchors_in_text_are_not_files() {
        let mut v = good();
        v["families"][0]["variant_review"] =
            json!("[a](https://m3.material.io/x) [b](#top) [c](stitch-md3/buttons.md#h)");
        assert_eq!(check(&v), Vec::<String>::new());
    }

    #[test]
    fn unpinned_link_fails() {
        let mut v = good();
        v["families"][0]["tracks"]["canvas_web"]["evidence"] =
            json!(["https://github.com/faberline/surface/tree/main/docs"]);
        assert!(has(&check(&v), "pinned"));
    }

    #[test]
    fn complete_needs_a_pinned_run() {
        let mut v = good();
        v["families"][0]["tracks"]["canvas_native"]["evidence"] = json!(["crates/a/tests/t.rs"]);
        assert!(has(&check(&v), "complete"));
    }

    #[test]
    fn complete_needs_a_repo_test_file() {
        let mut v = good();
        v["families"][0]["tracks"]["canvas_native"]["evidence"] = json!([pinned()]);
        assert!(has(&check(&v), "complete"));
    }

    #[test]
    fn partial_needs_some_evidence() {
        let mut v = good();
        v["families"][0]["tracks"]["canvas_web"]["evidence"] = json!([]);
        assert!(has(&check(&v), "partial"));
    }

    #[test]
    fn unknown_status_fails() {
        let mut v = good();
        v["families"][0]["tracks"]["html"]["status"] = json!("done");
        assert!(has(&check(&v), "status"));
    }

    #[test]
    fn missing_track_fails() {
        let mut v = good();
        v["families"][0]["tracks"]
            .as_object_mut()
            .unwrap()
            .remove("html");
        assert!(has(&check(&v), "html"));
    }

    #[test]
    fn empty_not_run_list_fails() {
        let mut v = good();
        v["not_run"] = json!([]);
        assert!(has(&check(&v), "not_run"));
    }

    #[test]
    fn duplicate_family_id_fails() {
        let mut v = good();
        let row = v["families"][0].clone();
        v["families"].as_array_mut().unwrap().push(row);
        assert!(has(&check(&v), "duplicate"));
    }

    #[test]
    fn spec_must_be_an_m3_link() {
        let mut v = good();
        v["families"][0]["spec"] = json!("https://example.com/x");
        assert!(has(&check(&v), "spec"));
    }

    #[test]
    fn repository_file_passes() {
        let ws = Workspace::locate().unwrap();
        let json = std::fs::read_to_string(ws.root.join("docs/material-coverage.json")).unwrap();
        assert_eq!(problems(&ws.root, &json), Vec::<String>::new());
    }

    #[test]
    fn repository_file_has_forty_families() {
        let ws = Workspace::locate().unwrap();
        let json = std::fs::read_to_string(ws.root.join("docs/material-coverage.json")).unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["families"].as_array().unwrap().len(), 40);
    }
}
