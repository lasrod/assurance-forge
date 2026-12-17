//! RB6: the known gaps, `testdata/rebuild/gaps.toml`. Each names the
//! sample, the construct and the code of the refusal or the difference, and
//! the user's ruling: `deliberate` with its decision, or `gap` with its
//! issue. Until the user rules, a gap found is listed `proposed-deliberate`
//! or `proposed-gap` with the reason (a sample added later; the seven of
//! [`crate::SAMPLES`] were ruled on 17 December 2026). A rebuild fails on a
//! gap not listed, and on a listed one that no longer occurs.

use std::collections::BTreeSet;

use crate::Report;

/// The rulings a gap may have.
pub const RULINGS: [&str; 4] = ["deliberate", "gap", "proposed-deliberate", "proposed-gap"];

/// One known gap.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gap {
    /// The sample's file name, in `testdata/sacm/`.
    pub sample: String,
    pub construct: String,
    pub code: String,
    pub ruling: String,
    /// For `deliberate`: the decision, where it is recorded.
    #[serde(default)]
    pub decision: Option<String>,
    /// For `gap`: its issue, once it is scheduled (RB7).
    #[serde(default)]
    pub issue: Option<u32>,
    /// Why, in a line: for a proposed ruling, the reason it is proposed.
    #[serde(default)]
    pub why: Option<String>,
}

impl Gap {
    /// The ruling, as the report shows it.
    pub fn ruling_text(&self) -> String {
        let mut text = self.ruling.clone();
        if let Some(decision) = &self.decision {
            text.push_str(&format!(": {decision}"));
        }
        if let Some(issue) = self.issue {
            text.push_str(&format!(" (#{issue})"));
        }
        if let Some(why) = &self.why {
            text.push_str(&format!(". {why}"));
        }
        text
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    gap: Vec<Gap>,
}

/// The gaps of `text`, a `gaps.toml`, each checked: a ruling of
/// [`RULINGS`], a decision for `deliberate`, an issue for `gap` (RB7), and
/// no gap listed twice.
///
/// # Errors
///
/// What is wrong with the file, a line each.
pub fn read(text: &str) -> Result<Vec<Gap>, Vec<String>> {
    let file: File = toml::from_str(text).map_err(|error| vec![error.to_string()])?;
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for gap in &file.gap {
        let key = (&gap.sample, &gap.construct, &gap.code);
        if !seen.insert(key) {
            problems.push(format!(
                "{} `{}` {}: listed twice",
                gap.sample, gap.construct, gap.code
            ));
        }
        if !RULINGS.contains(&gap.ruling.as_str()) {
            problems.push(format!(
                "{} `{}` {}: ruling {:?} is none of {RULINGS:?}",
                gap.sample, gap.construct, gap.code, gap.ruling
            ));
        }
        if gap.ruling == "deliberate" && gap.decision.is_none() {
            problems.push(format!(
                "{} `{}` {}: deliberate, with no decision",
                gap.sample, gap.construct, gap.code
            ));
        }
        if gap.ruling == "gap" && gap.issue.is_none() {
            problems.push(format!(
                "{} `{}` {}: gap, with no issue",
                gap.sample, gap.construct, gap.code
            ));
        }
    }
    if problems.is_empty() {
        Ok(file.gap)
    } else {
        Err(problems)
    }
}

/// What does not agree between `report`, the rebuild of `sample`, and
/// `gaps`: each construct found that is not listed, and each listed for
/// `sample` that no longer occurs.
pub fn check(sample: &str, report: &Report, gaps: &[Gap]) -> Vec<String> {
    let found = report.keys();
    let listed: BTreeSet<(String, String)> = gaps
        .iter()
        .filter(|gap| gap.sample == sample)
        .map(|gap| (gap.construct.clone(), gap.code.clone()))
        .collect();
    let mut problems = Vec::new();
    for issue in &report.issues {
        if !listed.contains(&(issue.construct.clone(), issue.code.clone())) {
            problems.push(format!(
                "{sample}: `{}` {} ({}: {}) is not in gaps.toml",
                issue.construct,
                issue.code,
                issue.kind.word(),
                issue.detail
            ));
        }
    }
    for (construct, code) in listed.difference(&found) {
        problems.push(format!(
            "{sample}: `{construct}` {code} is in gaps.toml and no longer occurs: take it off"
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::read;

    const ENTRY: &str = "[[gap]]\nsample = \"a.sacm.xmi\"\nconstruct = \"node G1\"\ncode = \"REBUILD-NO-COMMAND\"\n";

    #[test]
    fn a_decided_ruling_says_where_it_was_decided() {
        assert!(read(&format!("{ENTRY}ruling = \"gap\"\nissue = 1\n")).is_ok());
        assert!(
            read(&format!(
                "{ENTRY}ruling = \"deliberate\"\ndecision = \"d\"\n"
            ))
            .is_ok()
        );
        let problems = read(&format!("{ENTRY}ruling = \"gap\"\n")).unwrap_err();
        assert_eq!(
            problems,
            ["a.sacm.xmi `node G1` REBUILD-NO-COMMAND: gap, with no issue"]
        );
        let problems = read(&format!("{ENTRY}ruling = \"deliberate\"\n")).unwrap_err();
        assert_eq!(
            problems,
            ["a.sacm.xmi `node G1` REBUILD-NO-COMMAND: deliberate, with no decision"]
        );
        assert!(read(&format!("{ENTRY}ruling = \"ruled\"\n")).is_err());
    }
}
