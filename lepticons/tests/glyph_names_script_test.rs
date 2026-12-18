//! Guards `.github/scripts/glyph-names.sh`, which the weekly icon workflow uses
//! to report the icon total in its pull request body.
//!
//! The workflow once counted `#[cfg(` lines in the generated data instead of
//! enum variants. Alias constants carry a `cfg` line too, so every alias was
//! counted as an icon and the reported total ran 308 icons high.
//!
//! These tests assume default features, which enable every category. CI and the
//! feedback loop in CLAUDE.md both run `cargo test` that way.

use lepticons::strum::IntoEnumIterator;
use lepticons::LucideGlyph;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("lepticons/ has a parent")
        .to_path_buf()
}

/// Runs the script over the generated data and returns its lines.
fn glyph_names() -> Vec<String> {
    let root = repo_root();
    let script = root.join(".github/scripts/glyph-names.sh");
    let data = root.join("lepticons-data/src/lucide_icon_data.rs");

    let output = Command::new("bash")
        .arg(&script)
        .arg(&data)
        .output()
        .unwrap_or_else(|e| panic!("run {}: {e}", script.display()));

    assert!(
        output.status.success(),
        "{} failed: {}",
        script.display(),
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout)
        .expect("script output is utf-8")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn count_with_prefix(lines: &[String], prefix: &str) -> usize {
    lines.iter().filter(|l| l.starts_with(prefix)).count()
}

#[test]
fn script_variant_count_matches_enum() {
    let lines = glyph_names();
    assert_eq!(
        count_with_prefix(&lines, "variant "),
        LucideGlyph::iter().count(),
        "glyph-names.sh variant count drifted from the LucideGlyph enum"
    );
}

#[test]
fn script_counts_aliases_apart_from_variants() {
    let lines = glyph_names();
    let variants = count_with_prefix(&lines, "variant ");
    let aliases = count_with_prefix(&lines, "alias ");

    assert!(aliases > 0, "no alias constants found; renames are untracked");
    assert_eq!(
        variants + aliases,
        lines.len(),
        "script emitted lines that are neither variant nor alias"
    );
    assert!(
        aliases < variants,
        "alias count {aliases} should stay below variant count {variants}"
    );
}

#[test]
fn script_emits_every_variant_name() {
    let lines = glyph_names();
    let names: Vec<&str> = lines
        .iter()
        .filter_map(|l| l.strip_prefix("variant "))
        .collect();

    for glyph in LucideGlyph::iter() {
        let name: &'static str = glyph.into();
        assert!(
            names.contains(&name),
            "glyph-names.sh missed variant {name}"
        );
    }
}
