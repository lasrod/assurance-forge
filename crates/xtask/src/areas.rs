//! Which checks a change needs, from `.github/areas.toml`, as CI's Changed
//! areas job reads it (`.github/scripts/changed_areas.py`); the examples in
//! the file hold the two readers to the same answers.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

/// The rules, relative to the repository's root.
pub const RULES: &str = ".github/areas.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Areas {
    none: Vec<String>,
    areas: BTreeMap<String, Vec<String>>,
    /// Read by the tests of both readers.
    examples: BTreeMap<String, BTreeSet<String>>,
}

impl Areas {
    pub fn read(root: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(RULES))
            .map_err(|error| format!("{RULES}: {error}"))?;
        toml::from_str(&text).map_err(|error| format!("{RULES}: {error}"))
    }

    pub fn names(&self) -> BTreeSet<&str> {
        self.areas.keys().map(String::as_str).collect()
    }

    /// The areas `files` need: all of them for a file no area names.
    pub fn of(&self, files: &[String]) -> BTreeSet<&str> {
        let mut needed = BTreeSet::new();
        for file in files {
            let named: Vec<&str> = self
                .areas
                .iter()
                .filter(|(_, patterns)| patterns.iter().any(|pattern| matches(file, pattern)))
                .map(|(area, _)| area.as_str())
                .collect();
            if named.is_empty() && !self.none.iter().any(|pattern| matches(file, pattern)) {
                return self.names();
            }
            needed.extend(named);
        }
        needed
    }

    pub fn examples(&self) -> &BTreeMap<String, BTreeSet<String>> {
        &self.examples
    }
}

fn matches(file: &str, pattern: &str) -> bool {
    if pattern == "/*.md" {
        !file.contains('/') && file.ends_with(".md")
    } else if pattern.ends_with('/') {
        file.starts_with(pattern)
    } else {
        file == pattern
    }
}
