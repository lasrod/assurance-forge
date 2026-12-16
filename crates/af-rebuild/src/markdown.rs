//! The report as Markdown, for a person to read and for a pull request.

use std::fmt::Write as _;

use crate::Report;
use crate::gaps::Gap;

/// `report` of the sample `name` as Markdown: what was made, then each
/// construct not made as the sample has it, with the ruling `gaps` holds
/// for it, then the steps not run for want of what they name.
pub fn markdown(name: &str, report: &Report, gaps: &[Gap]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "## {name}\n");
    let _ = writeln!(
        out,
        "{} of {} nodes made; {} of {} commands ran; {} constructs not made as the sample has them, {} steps not run.\n",
        report.made,
        report.nodes,
        report.ran,
        report.steps,
        report.issues.len(),
        report.blocked.len()
    );
    if !report.commands.is_empty() {
        let commands: Vec<String> = report
            .commands
            .iter()
            .map(|(kind, count)| format!("`{kind}` {count}"))
            .collect();
        let _ = writeln!(out, "Commands: {}.\n", commands.join(", "));
    }
    if report.issues.is_empty() {
        let _ = writeln!(out, "Rebuilt with no difference.\n");
    } else {
        let _ = writeln!(out, "| Construct | Code | Found | Ruling |");
        let _ = writeln!(out, "|---|---|---|---|");
        for issue in &report.issues {
            let ruling = gaps
                .iter()
                .find(|gap| {
                    gap.sample == name && gap.construct == issue.construct && gap.code == issue.code
                })
                .map_or_else(|| "**not listed**".to_owned(), Gap::ruling_text);
            let _ = writeln!(
                out,
                "| `{}` | `{}` | {}: {} | {} |",
                issue.construct,
                issue.code,
                issue.kind.word(),
                issue.detail.replace('|', "\\|"),
                ruling.replace('|', "\\|")
            );
        }
        let _ = writeln!(out);
    }
    if !report.blocked.is_empty() {
        let _ = writeln!(
            out,
            "<details><summary>{} steps not run for want of what they name</summary>\n",
            report.blocked.len()
        );
        for blocked in &report.blocked {
            let _ = writeln!(out, "- `{}`, by `{}`", blocked.construct, blocked.by);
        }
        let _ = writeln!(out, "\n</details>\n");
    }
    out
}
