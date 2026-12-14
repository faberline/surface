//! Generate or verify `crates/surface-material-html/assets/css/{tokens,surface-material}.css`.

use anyhow::{bail, Context, Result};
use std::fs;

use surface_material_html::css::{
    generate_combined_css_from_parts, generate_tokens_css, CSS_FILES,
};

use crate::workspace::Workspace;

pub fn run(ws: &Workspace, args: Vec<String>) -> Result<()> {
    let mut check = false;
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            other => bail!("unknown flag `{other}` for `material-css` (expected `--check`)"),
        }
    }

    let css_dir = ws
        .root
        .join("crates")
        .join("surface-material-html")
        .join("assets")
        .join("css");

    let tokens_path = css_dir.join("tokens.css");
    let combined_path = css_dir.join("surface-material.css");

    let expected_tokens = generate_tokens_css();
    let mut disk_parts = Vec::with_capacity(CSS_FILES.len());
    disk_parts.push(expected_tokens.clone());
    for file in CSS_FILES.iter().skip(1) {
        disk_parts.push(read_part(&css_dir.join(file.name))?);
    }
    let part_refs: Vec<&str> = disk_parts.iter().map(String::as_str).collect();
    let expected_combined = generate_combined_css_from_parts(&part_refs);

    if check {
        let mut stale = Vec::new();
        check_file(&tokens_path, &expected_tokens, &mut stale)?;
        check_file(&combined_path, &expected_combined, &mut stale)?;
        if !stale.is_empty() {
            bail!(
                "Material CSS is out of date ({}). Run `cargo xtask material-css` to regenerate.",
                stale.join(", ")
            );
        }
        println!("material-css: up to date");
        return Ok(());
    }

    fs::create_dir_all(&css_dir)
        .with_context(|| format!("failed to create {}", css_dir.display()))?;
    fs::write(&tokens_path, expected_tokens)
        .with_context(|| format!("failed to write {}", tokens_path.display()))?;
    fs::write(&combined_path, expected_combined)
        .with_context(|| format!("failed to write {}", combined_path.display()))?;

    println!(
        "wrote {} and {}",
        tokens_path.display(),
        combined_path.display()
    );
    Ok(())
}

fn read_part(path: &std::path::Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))
}

fn check_file(path: &std::path::Path, expected: &str, stale: &mut Vec<String>) -> Result<()> {
    let actual = fs::read_to_string(path).unwrap_or_default();
    if actual != expected {
        stale.push(path.display().to_string());
    }
    Ok(())
}
