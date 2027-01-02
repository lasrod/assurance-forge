//! The OpenSSF Best Practices answers (`docs/security/openssf-best-practices.md`,
//! #1019) kept true against the repository:
//!
//! - the passing criteria are answered once each, in the order and at the
//!   levels of the badge application's `criteria/criteria.yml` at the commit
//!   the page records, and pinned here; the silver criteria likewise;
//! - each answer is one the form takes, `N/A` only where the criterion
//!   allows it, `Maintainer` only for an answer only the maintainer can
//!   give, each answered under its own group's heading, and every `Unmet`
//!   cites an issue of its own and is listed under `## Unmet`;
//! - the counts the page states are those of its tables;
//! - every path of the repository the page cites exists, and every anchor
//!   into a Markdown page names one of its headings;
//! - `.bestpractices.json`, which bestpractices.dev reads, holds the page's
//!   answers Met and N/A (`AF_UPDATE_BADGE=1` writes it).
//!
//! Each check is a function of the page's text that returns what is wrong,
//! so the tests at the end show that each finds what it is for.

use std::path::{Path, PathBuf};

/// The page, from the repository's root.
const PAGE: &str = "docs/security/openssf-best-practices.md";

/// The answers in the form bestpractices.dev reads, from the repository's root.
const ANSWERS_FILE: &str = ".bestpractices.json";

/// The repository's address, as the page's evidence links begin.
const REPOSITORY: &str = "https://github.com/lasrod/assurance-forge";

/// The commit of `coreinfrastructure/best-practices-badge` whose
/// `criteria/criteria.yml` the criteria below are read from: the file's
/// last change before 10 December 2026.
const CRITERIA_COMMIT: &str = "880f1cb943a815f4418980391360d47e707321fa";

/// A criterion: its group (`criteria.yml`'s major group), its id, its level
/// and whether `N/A` is allowed (`na_allowed`).
type Criterion = (&'static str, &'static str, &'static str, bool);

/// The answers the form takes, and `Maintainer` for one only the
/// maintainer can give.
const ANSWERS: [&str; 4] = ["Met", "N/A", "Unmet", "Maintainer"];

/// The criteria only the maintainer can answer: two about a person rather
/// than the repository. The licence pair, once here, was answered Met by
/// the maintainer on 10 December 2026.
const MAINTAINERS: [&str; 2] = ["know_secure_design", "know_common_errors"];

/// The issue the whole badge is tracked by, which names no fix for one
/// criterion.
const TRACKING_ISSUE: &str = "1019";

/// A silver criterion's status for 1.0.
const STATUSES: [&str; 4] = ["Met", "N/A", "Before 1.0", "Open"];

/// The pages of the repository a link may name without a path.
const REPOSITORY_PAGES: [&str; 7] = [
    "",
    "/issues",
    "/issues?q=is%3Aissue",
    "/releases",
    "/tags",
    "/commits/main",
    "/security/advisories",
];

/// The passing criteria (level 0), in `criteria.yml`'s order.
const PASSING: [Criterion; 67] = [
    ("Basics", "description_good", "MUST", false),
    ("Basics", "interact", "MUST", false),
    ("Basics", "contribution", "MUST", false),
    ("Basics", "contribution_requirements", "SHOULD", false),
    ("Basics", "floss_license", "MUST", false),
    ("Basics", "floss_license_osi", "SUGGESTED", false),
    ("Basics", "license_location", "MUST", false),
    ("Basics", "documentation_basics", "MUST", true),
    ("Basics", "documentation_interface", "MUST", true),
    ("Basics", "sites_https", "MUST", false),
    ("Basics", "discussion", "MUST", false),
    ("Basics", "english", "SHOULD", false),
    ("Basics", "maintained", "MUST", false),
    ("Change Control", "repo_public", "MUST", false),
    ("Change Control", "repo_track", "MUST", false),
    ("Change Control", "repo_interim", "MUST", false),
    ("Change Control", "repo_distributed", "SUGGESTED", false),
    ("Change Control", "version_unique", "MUST", false),
    ("Change Control", "version_semver", "SUGGESTED", false),
    ("Change Control", "version_tags", "SUGGESTED", false),
    ("Change Control", "release_notes", "MUST", true),
    ("Change Control", "release_notes_vulns", "MUST", true),
    ("Reporting", "report_process", "MUST", false),
    ("Reporting", "report_tracker", "SHOULD", false),
    ("Reporting", "report_responses", "MUST", false),
    ("Reporting", "enhancement_responses", "SHOULD", false),
    ("Reporting", "report_archive", "MUST", false),
    ("Reporting", "vulnerability_report_process", "MUST", false),
    ("Reporting", "vulnerability_report_private", "MUST", true),
    ("Reporting", "vulnerability_report_response", "MUST", true),
    ("Quality", "build", "MUST", true),
    ("Quality", "build_common_tools", "SUGGESTED", true),
    ("Quality", "build_floss_tools", "SHOULD", true),
    ("Quality", "test", "MUST", false),
    ("Quality", "test_invocation", "SHOULD", false),
    ("Quality", "test_most", "SUGGESTED", false),
    ("Quality", "test_continuous_integration", "SUGGESTED", false),
    ("Quality", "test_policy", "MUST", false),
    ("Quality", "tests_are_added", "MUST", false),
    ("Quality", "tests_documented_added", "SUGGESTED", false),
    ("Quality", "warnings", "MUST", true),
    ("Quality", "warnings_fixed", "MUST", true),
    ("Quality", "warnings_strict", "SUGGESTED", true),
    ("Security", "know_secure_design", "MUST", false),
    ("Security", "know_common_errors", "MUST", false),
    ("Security", "crypto_published", "MUST", true),
    ("Security", "crypto_call", "SHOULD", true),
    ("Security", "crypto_floss", "MUST", true),
    ("Security", "crypto_keylength", "MUST", true),
    ("Security", "crypto_working", "MUST", true),
    ("Security", "crypto_weaknesses", "SHOULD", true),
    ("Security", "crypto_pfs", "SHOULD", true),
    ("Security", "crypto_password_storage", "MUST", true),
    ("Security", "crypto_random", "MUST", true),
    ("Security", "delivery_mitm", "MUST", false),
    ("Security", "delivery_unsigned", "MUST", false),
    ("Security", "vulnerabilities_fixed_60_days", "MUST", false),
    (
        "Security",
        "vulnerabilities_critical_fixed",
        "SHOULD",
        false,
    ),
    ("Security", "no_leaked_credentials", "MUST", false),
    ("Analysis", "static_analysis", "MUST", true),
    (
        "Analysis",
        "static_analysis_common_vulnerabilities",
        "SUGGESTED",
        true,
    ),
    ("Analysis", "static_analysis_fixed", "MUST", true),
    ("Analysis", "static_analysis_often", "SUGGESTED", true),
    ("Analysis", "dynamic_analysis", "SUGGESTED", false),
    ("Analysis", "dynamic_analysis_unsafe", "SUGGESTED", true),
    (
        "Analysis",
        "dynamic_analysis_enable_assertions",
        "SUGGESTED",
        false,
    ),
    ("Analysis", "dynamic_analysis_fixed", "MUST", true),
];

/// The silver criteria (level 1), in `criteria.yml`'s order.
const SILVER: [Criterion; 55] = [
    ("Basics", "achieve_passing", "MUST", false),
    ("Basics", "contribution_requirements", "MUST", false),
    ("Basics", "dco", "SHOULD", false),
    ("Basics", "governance", "MUST", false),
    ("Basics", "code_of_conduct", "MUST", false),
    ("Basics", "roles_responsibilities", "MUST", false),
    ("Basics", "access_continuity", "MUST", false),
    ("Basics", "bus_factor", "SHOULD", false),
    ("Basics", "documentation_roadmap", "MUST", false),
    ("Basics", "documentation_architecture", "MUST", true),
    ("Basics", "documentation_security", "MUST", true),
    ("Basics", "documentation_quick_start", "MUST", true),
    ("Basics", "documentation_current", "MUST", true),
    ("Basics", "documentation_achievements", "MUST", false),
    ("Basics", "accessibility_best_practices", "SHOULD", true),
    ("Basics", "internationalization", "SHOULD", true),
    ("Basics", "sites_password_security", "MUST", true),
    ("Change Control", "maintenance_or_update", "MUST", true),
    ("Reporting", "report_tracker", "MUST", true),
    ("Reporting", "vulnerability_report_credit", "MUST", true),
    ("Reporting", "vulnerability_response_process", "MUST", false),
    ("Quality", "coding_standards", "MUST", true),
    ("Quality", "coding_standards_enforced", "MUST", true),
    ("Quality", "build_standard_variables", "MUST", true),
    ("Quality", "build_preserve_debug", "SHOULD", true),
    ("Quality", "build_non_recursive", "MUST", true),
    ("Quality", "build_repeatable", "MUST", true),
    ("Quality", "installation_common", "MUST", true),
    ("Quality", "installation_standard_variables", "MUST", true),
    ("Quality", "installation_development_quick", "MUST", true),
    ("Quality", "external_dependencies", "MUST", true),
    ("Quality", "dependency_monitoring", "MUST", true),
    ("Quality", "updateable_reused_components", "MUST", true),
    ("Quality", "interfaces_current", "SHOULD", true),
    ("Quality", "automated_integration_testing", "MUST", false),
    ("Quality", "regression_tests_added50", "MUST", true),
    ("Quality", "test_statement_coverage80", "MUST", true),
    ("Quality", "test_policy_mandated", "MUST", true),
    ("Quality", "tests_documented_added", "MUST", true),
    ("Quality", "warnings_strict", "MUST", true),
    ("Security", "implement_secure_design", "MUST", true),
    ("Security", "crypto_weaknesses", "MUST", true),
    ("Security", "crypto_algorithm_agility", "SHOULD", true),
    ("Security", "crypto_credential_agility", "MUST", true),
    ("Security", "crypto_used_network", "SHOULD", true),
    ("Security", "crypto_tls12", "SHOULD", true),
    ("Security", "crypto_certificate_verification", "MUST", true),
    ("Security", "crypto_verification_private", "MUST", true),
    ("Security", "signed_releases", "MUST", true),
    ("Security", "version_tags_signed", "SUGGESTED", false),
    ("Security", "input_validation", "MUST", true),
    ("Security", "hardening", "SHOULD", true),
    ("Security", "assurance_case", "MUST", false),
    (
        "Analysis",
        "static_analysis_common_vulnerabilities",
        "MUST",
        true,
    ),
    ("Analysis", "dynamic_analysis_unsafe", "MUST", true),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn page() -> String {
    let path = root().join(PAGE);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// A row of one of the page's tables: the criterion's id, its level, its
/// answer or status, and the text after them.
#[derive(Debug)]
struct Row {
    id: String,
    level: String,
    answer: String,
    text: String,
}

/// The text of the section `## {name}`, a line of its own, up to the next
/// `## `, if the page has one.
fn section<'a>(page: &'a str, name: &str) -> Option<&'a str> {
    let heading = format!("\n## {name}\n");
    let start = page.find(&heading)? + heading.len();
    let rest = &page[start..];
    let end = rest.find("\n## ").map_or(rest.len(), |end| end + 1);
    Some(&rest[..end])
}

/// The rows of the tables in `text` whose first cell is an id in backticks.
fn rows(text: &str) -> Vec<Row> {
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line
                .strip_prefix('|')?
                .strip_suffix('|')?
                .split('|')
                .map(str::trim)
                .collect();
            let [id, level, answer, text] = cells.as_slice() else {
                return None;
            };
            let id = id.strip_prefix('`')?.strip_suffix('`')?;
            Some(Row {
                id: id.to_owned(),
                level: (*level).to_owned(),
                answer: (*answer).to_owned(),
                text: (*text).to_owned(),
            })
        })
        .collect()
}

/// The groups of `criteria`, in order, each once.
fn groups(criteria: &[Criterion]) -> Vec<&'static str> {
    let mut groups: Vec<&'static str> = Vec::new();
    for &(group, ..) in criteria {
        if groups.last() != Some(&group) {
            groups.push(group);
        }
    }
    groups
}

/// Whether `text` cites an issue or a pull request, `#` and digits, other
/// than the badge's tracking issue.
fn cites_issue(text: &str) -> bool {
    text.match_indices('#').any(|(at, _)| {
        let digits: String = text[at + 1..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        !digits.is_empty() && digits != TRACKING_ISSUE
    })
}

/// What is wrong with the rows answering `criteria`, against the pinned
/// ids, order, levels and allowed answers; `what` names the table.
fn row_problems(rows: &[Row], criteria: &[Criterion], allowed: &[&str], what: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let found: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let pinned: Vec<&str> = criteria.iter().map(|&(_, id, ..)| id).collect();
    for id in &pinned {
        match found.iter().filter(|found| *found == id).count() {
            1 => {}
            0 => problems.push(format!("{what}: `{id}` is not answered")),
            n => problems.push(format!("{what}: `{id}` is answered {n} times")),
        }
    }
    for id in &found {
        if !pinned.contains(id) {
            problems.push(format!("{what}: `{id}` is no criterion of criteria.yml"));
        }
    }
    if problems.is_empty() && found != pinned {
        let (found, pinned) = found
            .iter()
            .zip(&pinned)
            .find(|(found, pinned)| found != pinned)
            .expect("the same ids in another order differ somewhere");
        problems.push(format!(
            "{what}: out of order: `{found}` stands where `{pinned}` belongs"
        ));
    }
    for row in rows {
        let Some(&(_, _, level, na_allowed)) = criteria.iter().find(|&&(_, id, ..)| id == row.id)
        else {
            continue;
        };
        if row.level != level {
            problems.push(format!(
                "{what}: `{}` is {level} in criteria.yml, not {}",
                row.id, row.level
            ));
        }
        if !allowed.contains(&row.answer.as_str()) {
            problems.push(format!(
                "{what}: `{}` has `{}`, which is none of {allowed:?}",
                row.id, row.answer
            ));
        }
        if row.answer == "N/A" && !na_allowed {
            problems.push(format!("{what}: `{}` may not be N/A", row.id));
        }
        if row.text.is_empty() {
            problems.push(format!("{what}: `{}` says nothing", row.id));
        }
    }
    problems
}

/// What is wrong with the passing tables of `page`: one section per group,
/// in order, each criterion answered once, and each answer its own rules.
fn passing_problems(page: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut answered = Vec::new();
    for group in groups(&PASSING) {
        let Some(text) = section(page, group) else {
            problems.push(format!("no section `## {group}`"));
            continue;
        };
        let rows = rows(text);
        for row in &rows {
            let pinned = PASSING.iter().find(|&&(_, id, ..)| id == row.id);
            if let Some(&(own, ..)) = pinned.filter(|&&(own, ..)| own != group) {
                problems.push(format!(
                    "`{}` is answered under `## {group}`, not `## {own}`",
                    row.id
                ));
            }
        }
        answered.extend(rows);
    }
    problems.extend(row_problems(&answered, &PASSING, &ANSWERS, "passing"));
    for row in &answered {
        let maintainers = MAINTAINERS.contains(&row.id.as_str());
        if row.answer == "Maintainer" && !maintainers {
            problems.push(format!("`{}` is not the maintainer's to answer", row.id));
        }
        if row.answer == "Unmet" && !cites_issue(&row.text) {
            problems.push(format!("`{}` is Unmet and cites no issue", row.id));
        }
        if row.answer == "Met" && !row.text.contains("https://") {
            problems.push(format!("`{}` is Met and links no evidence", row.id));
        }
    }
    problems.extend(unmet_problems(page, &answered));
    problems.extend(maintainer_problems(page, &answered));
    problems.extend(count_problems(page, "Passing", &answered, &ANSWERS));
    problems
}

/// What is wrong with the silver table of `page`.
fn silver_problems(page: &str) -> Vec<String> {
    let Some(text) = section(page, "Silver") else {
        return vec!["no section `## Silver`".to_owned()];
    };
    let answered = rows(text);
    let mut problems = row_problems(&answered, &SILVER, &STATUSES, "silver");
    problems.extend(count_problems(page, "Silver", &answered, &STATUSES));
    problems
}

/// What is wrong with `## Unmet`: it must list, as bullets beginning with
/// the id in backticks, exactly the criteria answered Unmet, each with its
/// issue; with none, it says so, and with some, it does not.
fn unmet_problems(page: &str, answered: &[Row]) -> Vec<String> {
    let Some(text) = section(page, "Unmet") else {
        return vec!["no section `## Unmet`".to_owned()];
    };
    let mut problems = Vec::new();
    let mut listed = Vec::new();
    let mut bullet = String::new();
    // A bullet runs on over its indented lines.
    let mut bullets = Vec::new();
    for line in text.lines() {
        if let Some(start) = line.strip_prefix("- ") {
            if !bullet.is_empty() {
                bullets.push(std::mem::take(&mut bullet));
            }
            bullet.push_str(start);
        } else if line.starts_with("  ") && !bullet.is_empty() {
            bullet.push(' ');
            bullet.push_str(line.trim());
        }
    }
    if !bullet.is_empty() {
        bullets.push(bullet);
    }
    for bullet in &bullets {
        let Some(id) = bullet
            .strip_prefix('`')
            .and_then(|rest| rest.split_once('`'))
            .map(|(id, _)| id)
        else {
            problems.push(format!("`## Unmet`: a bullet names no criterion: {bullet}"));
            continue;
        };
        if !cites_issue(bullet) {
            problems.push(format!("`## Unmet`: `{id}` cites no issue"));
        }
        listed.push(id.to_owned());
    }
    let unmet: Vec<&str> = answered
        .iter()
        .filter(|row| row.answer == "Unmet")
        .map(|row| row.id.as_str())
        .collect();
    for id in &unmet {
        if !listed.iter().any(|listed| listed == id) {
            problems.push(format!("`{id}` is Unmet and not listed under `## Unmet`"));
        }
    }
    for id in &listed {
        if !unmet.contains(&id.as_str()) {
            problems.push(format!(
                "`{id}` is listed under `## Unmet` and not answered Unmet"
            ));
        }
    }
    if unmet.is_empty() && !text.trim_start().starts_with("None") {
        problems.push("`## Unmet` should say None".to_owned());
    }
    if !bullets.is_empty() && text.lines().any(|line| line.starts_with("None")) {
        problems.push("`## Unmet` says None beside its bullets".to_owned());
    }
    problems
}

/// What is wrong with `## The maintainer's answers`: each criterion
/// answered `Maintainer` has a row there.
fn maintainer_problems(page: &str, answered: &[Row]) -> Vec<String> {
    let Some(text) = section(page, "The maintainer's answers") else {
        return vec!["no section `## The maintainer's answers`".to_owned()];
    };
    let proposed = rows(text);
    answered
        .iter()
        .filter(|row| row.answer == "Maintainer")
        .filter(|row| !proposed.iter().any(|proposed| proposed.id == row.id))
        .map(|row| {
            format!(
                "`{}` is the maintainer's and has no proposed answer",
                row.id
            )
        })
        .collect()
}

/// What is wrong with the line `{label}: <n> <answer>, ...` before the
/// first section: it must give each of `kinds` with the count of `rows`.
fn count_problems(page: &str, label: &str, rows: &[Row], kinds: &[&str]) -> Vec<String> {
    let preface = page.split("\n## ").next().unwrap_or_default();
    let counts: Vec<String> = kinds
        .iter()
        .map(|kind| {
            let n = rows.iter().filter(|row| row.answer == *kind).count();
            format!("{n} {kind}")
        })
        .collect();
    let line = format!("{label}: {}.", counts.join(", "));
    if preface.contains(&line) {
        Vec::new()
    } else {
        vec![format!(
            "the page should say, before its first section: {line}"
        )]
    }
}

/// The `https://` addresses in `text`, each ended by a space, a table's
/// bar, a closing bracket, a backtick or a quotation mark, and stripped of
/// a sentence's last stop.
fn addresses(text: &str) -> Vec<&str> {
    text.match_indices("https://")
        .map(|(at, _)| {
            let rest = &text[at..];
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '|' | ')' | '>' | '`' | ']' | '"'))
                .unwrap_or(rest.len());
            rest[..end].trim_end_matches(['.', ',', ';', ':'])
        })
        .collect()
}

/// The relative targets of the Markdown links in `text`: `](target)`, not
/// an address and not an anchor of the page itself.
fn relative_links(text: &str) -> Vec<&str> {
    text.match_indices("](")
        .filter_map(|(at, _)| {
            let rest = &text[at + 2..];
            let target = &rest[..rest.find(')')?];
            (!target.starts_with("https://") && !target.starts_with("http://")).then_some(target)
        })
        .collect()
}

/// A heading's anchor as GitHub makes it: lower case, letters, digits, `-`
/// and `_` kept, a space made `-`, the rest dropped.
fn anchor(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// The anchors of the headings of a Markdown text, as GitHub makes them:
/// not of a line in a fenced block, and a heading's anchor that another
/// has already taken followed by `-1`, `-2` and so on.
fn anchors(markdown: &str) -> Vec<String> {
    let mut anchors: Vec<String> = Vec::new();
    let mut fenced = false;
    for line in markdown.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        let hashes = line.chars().take_while(|&c| c == '#').count();
        if fenced || !(1..=6).contains(&hashes) {
            continue;
        }
        let Some(heading) = line[hashes..].strip_prefix(' ') else {
            continue;
        };
        let base = anchor(heading);
        let taken = anchors
            .iter()
            .filter(|anchor| {
                **anchor == base
                    || anchor
                        .strip_prefix(&base)
                        .and_then(|rest| rest.strip_prefix('-'))
                        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            })
            .count();
        anchors.push(if taken == 0 {
            base
        } else {
            format!("{base}-{taken}")
        });
    }
    anchors
}

/// What is wrong with `target`, a path from the repository's root with an
/// optional `#anchor`: the path is not there, or not a `kind` ("file" or
/// "folder"), or the anchor names no heading of the Markdown file.
/// `read` gives a file's text, `folder` whether a folder exists.
fn target_problems(
    target: &str,
    kind: &str,
    read: &dyn Fn(&str) -> Option<String>,
    folder: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let (path, fragment) = target.split_once('#').unwrap_or((target, ""));
    if kind == "folder" {
        return if folder(path) {
            Vec::new()
        } else {
            vec![format!("`{path}` is no folder of the repository")]
        };
    }
    let Some(text) = read(path) else {
        return vec![format!("`{path}` is no file of the repository")];
    };
    if fragment.is_empty() || !path.ends_with(".md") {
        return Vec::new();
    }
    if anchors(&text).iter().any(|anchor| anchor == fragment) {
        Vec::new()
    } else {
        vec![format!("`{path}` has no heading `#{fragment}`")]
    }
}

/// Joins `relative`, a link from the page's folder, to that folder:
/// `../` steps up.
fn joined(relative: &str) -> String {
    let mut parts: Vec<&str> = PAGE.split('/').collect();
    parts.pop();
    for part in relative.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// What is wrong with the links of `page`: an address into the repository
/// that names a path not there or a heading not there, or a page of the
/// repository not known; a relative link to a file not there; an anchor of
/// the page itself that names none of its headings.
fn link_problems(
    page: &str,
    read: &dyn Fn(&str) -> Option<String>,
    folder: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    let blob = format!("{REPOSITORY}/blob/main/");
    let tree = format!("{REPOSITORY}/tree/main/");
    for address in addresses(page) {
        if let Some(target) = address.strip_prefix(&blob) {
            problems.extend(target_problems(target, "file", read, folder));
        } else if let Some(target) = address.strip_prefix(&tree) {
            problems.extend(target_problems(target, "folder", read, folder));
        } else if let Some(rest) = address.strip_prefix(REPOSITORY)
            && !REPOSITORY_PAGES.contains(&rest)
        {
            problems.push(format!(
                "`{address}` is no page of the repository known here"
            ));
        }
    }
    let own = anchors(page);
    for target in relative_links(page) {
        if let Some(fragment) = target.strip_prefix('#') {
            if !own.iter().any(|anchor| anchor == fragment) {
                problems.push(format!("the page has no heading `#{fragment}`"));
            }
        } else {
            let (path, fragment) = target.split_once('#').unwrap_or((target, ""));
            let path = joined(path);
            let target = if fragment.is_empty() {
                path
            } else {
                format!("{path}#{fragment}")
            };
            problems.extend(target_problems(&target, "file", read, folder));
        }
    }
    problems
}

fn read_from_root(path: &str) -> Option<String> {
    let path = root().join(path);
    if path.is_file() {
        Some(std::fs::read_to_string(&path).unwrap_or_default())
    } else {
        None
    }
}

fn folder_from_root(path: &str) -> bool {
    root().join(path).is_dir()
}

fn assert_none(problems: &[String]) {
    assert!(
        problems.is_empty(),
        "{PAGE}:\n{}",
        problems
            .iter()
            .map(|problem| format!("- {problem}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_page_records_the_criteria_it_was_read_against() {
    assert!(
        page().contains(&format!("`{CRITERIA_COMMIT}`")),
        "{PAGE} should name the commit of criteria.yml it was read against, {CRITERIA_COMMIT}"
    );
}

#[test]
fn every_passing_criterion_is_answered_once_in_order_and_counted() {
    assert_none(&passing_problems(&page()));
}

#[test]
fn every_silver_criterion_has_its_status_for_1_0_and_is_counted() {
    assert_none(&silver_problems(&page()));
}

#[test]
fn every_path_and_heading_the_page_cites_is_there() {
    assert_none(&link_problems(&page(), &read_from_root, &folder_from_root));
}

/// `warnings_strict` answered Met holds only while the interface's `check`
/// script, which CI runs, fails on an ESLint warning (#1289): ESLint fails
/// on errors alone unless given `--max-warnings 0`.
fn warnings_strict_problems(page: &str, package: &str) -> Vec<String> {
    let met = rows(page)
        .iter()
        .any(|row| row.id == "warnings_strict" && row.answer == "Met");
    if !met {
        return Vec::new();
    }
    // The script's text, without the JSON string's quotes and comma.
    let check = package
        .lines()
        .find_map(|line| line.trim().strip_prefix("\"check\": "))
        .map(|value| value.trim_end_matches(',').trim_matches('"'))
        .unwrap_or_default();
    // Each command, cut at `&&`, `||` and `;`: ESLint is one of them.
    let commands: Vec<&str> = check
        .split("&&")
        .flat_map(|part| part.split("||"))
        .flat_map(|part| part.split(';'))
        .map(str::trim)
        .collect();
    let eslint: Vec<usize> = commands
        .iter()
        .enumerate()
        .filter(|(_, command)| {
            let words: Vec<&str> = command.split_whitespace().collect();
            words.first() == Some(&"eslint") || words.windows(2).any(|pair| pair[1] == "eslint")
        })
        .map(|(at, _)| at)
        .collect();
    if eslint.is_empty() {
        return vec![
            "`warnings_strict` is Met, but ui/package.json's `check` runs no ESLint".to_owned(),
        ];
    }
    let mut problems = Vec::new();
    for at in eslint {
        let command = commands[at];
        let words: Vec<&str> = command.split_whitespace().collect();
        let strict = words.contains(&"--max-warnings=0")
            || words.windows(2).any(|pair| pair == ["--max-warnings", "0"]);
        if !strict {
            problems.push(format!(
                "`warnings_strict` is Met, but `{command}` in ui/package.json's `check` \
                 passes a warning: give it `--max-warnings 0`"
            ));
        }
        // Only `&&` lets its failure fail the check.
        let rest = &check[check.find(command).map_or(0, |found| found + command.len())..];
        let next = rest.trim_start();
        if next.starts_with("||") || next.starts_with(';') {
            problems.push(format!(
                "`warnings_strict` is Met, but `{command}` in ui/package.json's `check` \
                 is followed by `||` or `;`, so its failure does not fail the check"
            ));
        }
    }
    problems
}

#[test]
fn warnings_strict_is_met_only_while_eslint_fails_on_a_warning() {
    let package = read_from_root("ui/package.json").expect("ui/package.json");
    assert_none(&warnings_strict_problems(&page(), &package));
}

// Each check finds what it is for, on the page changed in one place.

/// The page with `from` replaced by `to`, which must be in it once.
fn changed(from: &str, to: &str) -> String {
    let page = page();
    assert_eq!(page.matches(from).count(), 1, "`{from}` once in the page");
    page.replacen(from, to, 1)
}

#[test]
fn a_criterion_answered_at_another_level_or_dropped_is_found() {
    let level = changed(
        "| `maintained` | MUST | Met |",
        "| `maintained` | SHOULD | Met |",
    );
    assert!(
        passing_problems(&level)
            .iter()
            .any(|problem| problem.contains("`maintained` is MUST"))
    );
    let page = page();
    let line = page
        .lines()
        .find(|line| line.starts_with("| `english` |"))
        .expect("english answered");
    let dropped = page.replacen(&format!("{line}\n"), "", 1);
    assert!(
        passing_problems(&dropped)
            .iter()
            .any(|problem| problem.contains("`english` is not answered"))
    );
}

#[test]
fn an_answer_the_criterion_does_not_allow_is_found() {
    let not_allowed = changed(
        "| `repo_public` | MUST | Met |",
        "| `repo_public` | MUST | N/A |",
    );
    assert!(
        passing_problems(&not_allowed)
            .iter()
            .any(|problem| problem.contains("`repo_public` may not be N/A"))
    );
}

#[test]
fn an_unmet_answer_not_listed_or_without_an_issue_is_found() {
    let unlisted = changed(
        "| `english` | SHOULD | Met | The documentation is in English",
        "| `english` | SHOULD | Unmet | The documentation is in English",
    );
    let problems = passing_problems(&unlisted);
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("`english` is Unmet and not listed"))
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("`english` is Unmet and cites no issue"))
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.starts_with("the page should say"))
    );
}

#[test]
fn a_silver_status_not_known_is_found() {
    let status = changed(
        "| `bus_factor` | SHOULD | Open |",
        "| `bus_factor` | SHOULD | Later |",
    );
    assert!(
        silver_problems(&status)
            .iter()
            .any(|problem| problem.contains("`bus_factor` has `Later`"))
    );
}

#[test]
fn a_path_or_heading_not_there_is_found() {
    let path = changed(
        "blob/main/rust-toolchain.toml",
        "blob/main/rust-toolchain.yml",
    );
    assert!(
        link_problems(&path, &read_from_root, &folder_from_root)
            .iter()
            .any(|problem| problem.contains("`rust-toolchain.yml` is no file"))
    );
    let heading = changed(
        "SECURITY.md#remediation-time-frames",
        "SECURITY.md#remediation",
    );
    assert!(
        link_problems(&heading, &read_from_root, &folder_from_root)
            .iter()
            .any(|problem| problem.contains("`SECURITY.md` has no heading `#remediation`"))
    );
}

#[test]
fn a_criterion_under_another_groups_heading_is_found() {
    // `maintained` ends Basics: moved to the top of Change Control, the
    // order of all the rows is still the pinned one.
    let page = page();
    let line = page
        .lines()
        .find(|line| line.starts_with("| `maintained` |"))
        .expect("maintained answered");
    let without = page.replacen(&format!("{line}\n"), "", 1);
    let header = "## Change Control\n\n| Criterion | Level | Answer | Justification to paste |\n|---|---|---|---|\n";
    assert_eq!(
        without.matches(header).count(),
        1,
        "the Change Control table"
    );
    let moved = without.replacen(header, &format!("{header}{line}\n"), 1);
    assert!(
        passing_problems(&moved)
            .iter()
            .any(|problem| problem.contains("`maintained` is answered under `## Change Control`"))
    );
}

#[test]
fn an_unmet_answer_citing_only_the_tracking_issue_is_found() {
    // `english` answered Unmet and listed, each citing only #1019.
    let unmet = changed(
        "| `english` | SHOULD | Met | The documentation is in English",
        "| `english` | SHOULD | Unmet | See #1019. The documentation is in English",
    );
    let only = with_unmet(&unmet, "- `english`: see #1019.\n");
    let problems = passing_problems(&only);
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("`## Unmet`: `english` cites no issue")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("`english` is Unmet and cites no issue")),
        "{problems:?}"
    );
}

/// `page` with the text of its `## Unmet` section replaced by `text`.
fn with_unmet(page: &str, text: &str) -> String {
    let heading = "\n## Unmet\n";
    let start = page.find(heading).expect("a section `## Unmet`") + heading.len();
    let end = page[start..]
        .find("\n## ")
        .map_or(page.len(), |end| start + end + 1);
    format!("{}\n{text}\n{}", &page[..start], &page[end..])
}

#[test]
fn none_beside_an_unmet_bullet_is_found() {
    let unmet = changed(
        "| `english` | SHOULD | Met | The documentation is in English",
        "| `english` | SHOULD | Unmet | See #1031. The documentation is in English",
    );
    let section_problems = |page: &str| -> Vec<String> {
        passing_problems(page)
            .into_iter()
            .filter(|problem| problem.contains("## Unmet"))
            .collect()
    };
    let listed = with_unmet(&unmet, "- `english`: #1031.\n");
    assert_none(&section_problems(&listed));
    let both = with_unmet(&unmet, "- `english`: #1031.\n\nNone.\n");
    assert!(
        section_problems(&both)
            .iter()
            .any(|problem| problem.contains("`## Unmet` says None beside its bullets")),
        "{:?}",
        section_problems(&both)
    );
}

#[test]
fn anchors_skip_fenced_lines_and_number_a_heading_taken_twice() {
    let markdown = "# Title\n\n```bash\n# what to expect\n```\n\n## Notes\n\n## Notes\n";
    assert_eq!(anchors(markdown), ["title", "notes", "notes-1"]);
}

#[test]
fn an_eslint_that_passes_a_warning_is_found() {
    let page = page();
    assert!(
        warnings_strict_problems(&page, r#""check": "eslint .","#).len() == 1,
        "setup: the page answers warnings_strict Met"
    );
    let package = read_from_root("ui/package.json").expect("ui/package.json");
    let passes = package.replacen("eslint . --max-warnings 0", "eslint .", 1);
    assert_ne!(
        passes, package,
        "setup: the check runs eslint with --max-warnings 0"
    );
    let found = warnings_strict_problems(&page, &passes);
    assert!(
        found.iter().any(|problem| problem.contains("`eslint .`")),
        "{found:?}"
    );
    // Its failure ignored, or its flag written another way, or last.
    let ignored = package.replacen("--max-warnings 0 &&", "--max-warnings 0 || true &&", 1);
    let found = warnings_strict_problems(&page, &ignored);
    assert!(
        found.iter().any(|problem| problem.contains("`||` or `;`")),
        "{found:?}"
    );
    for fine in [
        r#""check": "tsc && eslint . --max-warnings=0 && vitest run","#,
        r#""check": "vitest run && eslint . --max-warnings 0""#,
        r#""check": "pnpm exec eslint . --max-warnings 0 && vitest run","#,
    ] {
        assert_eq!(
            warnings_strict_problems(&page, fine),
            Vec::<String>::new(),
            "{fine}"
        );
    }
}

/// `.bestpractices.json` as `page` makes it: a status and a justification for
/// each criterion answered Met or N/A, in the page's order. The form has one
/// answer for a criterion at both levels, which is passing's here. The error
/// names a criterion the two levels answer differently.
fn answers_file(page: &str) -> Result<String, String> {
    let mut answers: Vec<Row> = Vec::new();
    let sections = groups(&PASSING).into_iter().chain(["Silver"]);
    for row in sections.flat_map(|name| rows(section(page, name).unwrap_or_default())) {
        match answers.iter().find(|known| known.id == row.id) {
            Some(known) if known.answer != row.answer => {
                return Err(format!(
                    "`{}` is {} at passing and {} at silver",
                    row.id, known.answer, row.answer
                ));
            }
            Some(_) => {}
            None => answers.push(row),
        }
    }
    let quoted = |text: &str| serde_json::to_string(text).expect("a string is JSON");
    let fields: Vec<String> = answers
        .iter()
        .filter(|row| ["Met", "N/A"].contains(&row.answer.as_str()))
        .map(|row| {
            format!(
                "  \"{0}_status\": {1},\n  \"{0}_justification\": {2}",
                row.id,
                quoted(&row.answer),
                quoted(&row.text)
            )
        })
        .collect();
    Ok(format!("{{\n{}\n}}\n", fields.join(",\n")))
}

#[test]
fn the_file_bestpractices_dev_reads_holds_the_pages_answers() {
    let made = answers_file(&page()).expect("one answer for each criterion");
    let path = root().join(ANSWERS_FILE);
    if std::env::var_os("AF_UPDATE_BADGE").is_some() {
        std::fs::write(&path, &made).expect("the file is written");
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept.replace("\r\n", "\n") == made,
        "{ANSWERS_FILE} is not what {PAGE} makes: run \
         `AF_UPDATE_BADGE=1 cargo test -p xtask --test openssf_best_practices`"
    );
}

#[test]
fn the_file_leaves_out_what_is_open_and_refuses_two_answers() {
    let made = answers_file(&page()).expect("one answer for each criterion");
    let read: serde_json::Value = serde_json::from_str(&made).expect("it is JSON");
    assert_eq!(read["repo_public_status"], "Met");
    assert_eq!(read["crypto_password_storage_status"], "N/A");
    for open in ["bus_factor_status", "documentation_roadmap_status"] {
        assert!(read.get(open).is_none(), "{open}");
    }
    let two = changed(
        "| `report_tracker` | MUST | Met |",
        "| `report_tracker` | MUST | N/A |",
    );
    assert_eq!(
        answers_file(&two),
        Err("`report_tracker` is Met at passing and N/A at silver".to_owned())
    );
}
