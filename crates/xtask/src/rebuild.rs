//! `cargo xtask rebuild [<sample>…]`: each sample rebuilt from an empty case
//! by the interface's own commands and compared with it by meaning
//! (`docs/roadmap/rebuild-testing.md`, step 1), written as Markdown with the
//! ruling `testdata/rebuild/gaps.toml` holds for each construct found: the
//! cases the editor made itself first (RB8), then the samples named, or
//! `af_rebuild::SAMPLES` when none is.

use std::path::Path;

/// The known gaps (RB6).
pub const GAPS: &str = "testdata/rebuild/gaps.toml";
/// Where a sample named by its file name alone is.
pub const SAMPLES: &str = "testdata/sacm";

/// The report of `samples` under `root`, and the problems found: a sample
/// not read, a gap not listed or listed and gone.
pub fn report(root: &Path, samples: &[String]) -> (String, Vec<String>) {
    let mut problems = Vec::new();
    let gaps = match std::fs::read_to_string(root.join(GAPS)) {
        Ok(text) => af_rebuild::gaps::read(&text).unwrap_or_else(|found| {
            problems.extend(found);
            Vec::new()
        }),
        Err(error) => {
            problems.push(format!("{GAPS}: {error}"));
            Vec::new()
        }
    };
    let mut out = String::from("# The samples rebuilt by the interface's commands\n\n");
    for (name, document) in af_rebuild::editor_made::cases() {
        let found = af_rebuild::rebuild(&document);
        if !found.issues.is_empty() {
            problems.push(format!(
                "{name}: {} constructs not made, where none may be (RB8)",
                found.issues.len()
            ));
        }
        out.push_str(&af_rebuild::markdown(name, &found, &gaps));
    }
    let named: Vec<String> = if samples.is_empty() {
        af_rebuild::SAMPLES
            .iter()
            .map(|&name| name.to_owned())
            .collect()
    } else {
        samples.to_vec()
    };
    for sample in &named {
        let path = if sample.contains('/') || sample.contains('\\') {
            Path::new(sample).to_path_buf()
        } else {
            root.join(SAMPLES).join(sample)
        };
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let document = std::fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| af_rebuild::read(&bytes));
        match document {
            Ok(document) => {
                let found = af_rebuild::rebuild(&document);
                problems.extend(af_rebuild::gaps::check(&name, &found, &gaps));
                out.push_str(&af_rebuild::markdown(&name, &found, &gaps));
            }
            Err(error) => problems.push(format!("{}: {error}", path.display())),
        }
    }
    // What waits on the user, said in every report (RB6).
    let names: Vec<&str> = named
        .iter()
        .filter_map(|sample| Path::new(sample).file_name()?.to_str())
        .collect();
    let unruled = af_rebuild::gaps::unruled(&gaps, &names);
    if !unruled.is_empty() {
        out.push_str(&format!("## Not ruled yet ({})\n\n", unruled.len()));
        for line in unruled {
            out.push_str(&format!("- {line}\n"));
        }
        out.push('\n');
    }
    (out, problems)
}
