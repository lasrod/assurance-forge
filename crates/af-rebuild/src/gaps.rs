//! RB6: the known gaps, `testdata/rebuild/gaps.toml`. Each names the
//! sample, the construct and the code of the refusal or the difference, and
//! the user's ruling: `deliberate` with its decision, or `gap` with its
//! issue. Until the user rules, a gap found is listed `proposed-deliberate`
//! or `proposed-gap` with the reason, and [`unruled`] prints it (the first
//! seven of [`crate::SAMPLES`] were ruled on 17 December 2026). A rebuild fails on a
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
    /// Whether the user has ruled on it: a proposed ruling is not one.
    pub fn ruled(&self) -> bool {
        !self.ruling.starts_with("proposed-")
    }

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
        if !gap.ruled() && gap.why.is_none() {
            problems.push(format!(
                "{} `{}` {}: {}, with no why",
                gap.sample, gap.construct, gap.code, gap.ruling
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

/// The gaps of `gaps` in `samples` the user has not ruled on yet, a line
/// each; empty when every one is ruled.
pub fn unruled(gaps: &[Gap], samples: &[&str]) -> Vec<String> {
    gaps.iter()
        .filter(|gap| !gap.ruled() && samples.contains(&gap.sample.as_str()))
        .map(|gap| {
            format!(
                "{}: `{}` {}: {}",
                gap.sample,
                gap.construct,
                gap.code,
                gap.ruling_text()
            )
        })
        .collect()
}

/// What does not agree between `report`, the rebuild of `sample`, and
/// `gaps`: each construct found that is not listed, each listed for
/// `sample` that no longer occurs, and each step not run for a cause that
/// is no construct found, which would otherwise pass unseen.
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
    // A step is not run for want of what an issue left unmade; a cause that
    // is no issue (a line not found again, an id never mapped) is reported
    // here, since the step's own difference is folded into it.
    let reported: BTreeSet<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect();
    let mut causes = BTreeSet::new();
    for blocked in &report.blocked {
        if !reported.contains(blocked.by.as_str()) && causes.insert(blocked.by.as_str()) {
            problems.push(format!(
                "{sample}: `{}` was not run, by `{}`, which is no construct found: what it names was not found in the case rebuilt",
                blocked.construct, blocked.by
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
    use super::{check, read, unruled};
    use crate::{Blocked, Issue, Kind, Report};

    #[test]
    fn a_step_not_run_for_a_cause_no_issue_names_fails_the_check() {
        let mut report = Report {
            steps: 2,
            ran: 1,
            nodes: 1,
            made: 1,
            issues: Vec::new(),
            blocked: vec![Blocked {
                construct: "defeated R2".to_owned(),
                by: "line R2 G1>R1".to_owned(),
            }],
            commands: Vec::new(),
        };
        let problems = check("a.sacm.xmi", &report, &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("`defeated R2` was not run, by `line R2 G1>R1`"));
        // Blocked by an issue found: that issue is what gaps.toml lists.
        report.issues.push(Issue {
            construct: "line R2 G1>R1".to_owned(),
            code: "AF-EDIT-000".to_owned(),
            kind: Kind::Refused,
            detail: String::new(),
        });
        let problems = check("a.sacm.xmi", &report, &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("is not in gaps.toml"));
    }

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
        // Proposed, it is not ruled: accepted with no decision, and said.
        assert!(read(&format!("{ENTRY}ruling = \"proposed-gap\"\n")).is_err());
        let gaps = read(&format!("{ENTRY}ruling = \"proposed-gap\"\nwhy = \"w\"\n")).unwrap();
        assert_eq!(
            unruled(&gaps, &["a.sacm.xmi"]),
            ["a.sacm.xmi: `node G1` REBUILD-NO-COMMAND: proposed-gap. w"]
        );
        assert!(unruled(&gaps, &["b.sacm.xmi"]).is_empty());
    }
}
