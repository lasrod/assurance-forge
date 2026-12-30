//! The summary in docs/security/owasp.md follows the requirement-level page
//! it sums up, and the counts said in words follow their tables. What a gap's
//! issue is now is `.github/scripts/owasp_gaps.py`'s to ask.

use std::collections::BTreeMap;

const STATUSES: [&str; 5] = ["met", "partly", "not yet", "accepted", "not applicable"];

fn read(path: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .replace("\r\n", "\n")
}

/// The cells of each table row.
fn rows(page: &str) -> impl Iterator<Item = Vec<&str>> {
    page.lines()
        .filter(|line| line.starts_with("| "))
        .map(|line| {
            line.trim()
                .trim_start_matches('|')
                .trim_end_matches('|')
                .split(" | ")
                .map(str::trim)
                .collect()
        })
}

/// `V4` of `V4.4.1`, when it is a requirement's number.
fn chapter_of(id: &str) -> Option<&str> {
    let parts: Vec<&str> = id.strip_prefix('V')?.split('.').collect();
    let is_number = |part: &&str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    (parts.len() == 3 && parts.iter().all(is_number)).then(|| &id[..=parts[0].len()])
}

/// Each chapter's requirements, with their statuses.
fn requirements(asvs: &str) -> BTreeMap<&str, Vec<(&str, &str)>> {
    let mut chapters: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for cells in rows(asvs) {
        if let Some(chapter) = chapter_of(cells[0]) {
            let status = cells[3];
            assert!(STATUSES.contains(&status), "{}: {status}", cells[0]);
            chapters
                .entry(chapter)
                .or_default()
                .push((cells[0], status));
        }
    }
    chapters
}

fn count(rows: &[(&str, &str)], status: &str) -> usize {
    rows.iter().filter(|(_, of)| *of == status).count()
}

/// The status of a chapter with these requirements.
fn summed_up(rows: &[(&str, &str)]) -> String {
    let accepted = count(rows, "accepted");
    if count(rows, "partly") + count(rows, "not yet") > 0 {
        let is_begun = count(rows, "partly") + count(rows, "met") + accepted > 0;
        return if is_begun { "partly" } else { "not yet" }.to_owned();
    }
    match (count(rows, "met"), accepted) {
        (0, 0) => "not applicable".to_owned(),
        (_, 0) => "met".to_owned(),
        // An accepted requirement is not a met one, and the status says so.
        (met, _) => format!("{met} of {} met, {accepted} accepted", met + accepted),
    }
}

/// The chapter and its number of `[V4 API and Web Service](…)`.
fn chapter_named(cell: &str) -> Option<&str> {
    let name = cell.strip_prefix('[')?.split(' ').next()?;
    let number = name.strip_prefix('V')?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(name)
}

/// What is wrong with the two pages' ASVS tables, beside the rows.
fn asvs_problems(owasp: &str, asvs: &str) -> Vec<String> {
    let chapters = requirements(asvs);
    let mut problems = Vec::new();
    let mut counted = 0;
    for cells in rows(asvs).filter(|cells| cells.len() == 7) {
        let of: Vec<(&str, &str)> = if cells[0] == "**All**" {
            chapters.values().flatten().copied().collect()
        } else if let Some(name) = chapter_named(cells[0]) {
            chapters[name].clone()
        } else {
            continue;
        };
        counted += 1;
        let mut expected = vec![of.len()];
        expected.extend(STATUSES.map(|status| count(&of, status)));
        let said: Vec<usize> = cells[1..]
            .iter()
            .map(|cell| cell.trim_matches('*').parse().expect("a count"))
            .collect();
        if said != expected {
            problems.push(format!(
                "the count of {}: {said:?}, not {expected:?}",
                cells[0]
            ));
        }
    }
    let mut summed = 0;
    for cells in rows(owasp) {
        let Some(name) = chapter_named(cells[0]) else {
            continue;
        };
        summed += 1;
        let of = &chapters[name];
        let expected = summed_up(of);
        if cells[1] != expected {
            problems.push(format!("{name} is \"{}\", not \"{expected}\"", cells[1]));
        }
        let gaps = cells.get(3).copied().unwrap_or_default();
        let named: Vec<&str> = gaps
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '.'))
            .map(|word| word.trim_matches('.'))
            .filter(|word| chapter_of(word).is_some())
            .collect();
        for id in &named {
            if !of.iter().any(|(known, _)| known == id) {
                problems.push(format!("{name}: {id} is not a requirement of it"));
            }
        }
        for (id, status) in of {
            let is_gap = !["met", "not applicable"].contains(status);
            if is_gap != named.contains(id) {
                problems.push(format!(
                    "{name}: {id} is {status}, and its gaps are {named:?}"
                ));
            }
        }
    }
    if (counted, summed) != (chapters.len() + 1, chapters.len()) {
        problems.push(format!("{counted} counts and {summed} chapters are read"));
    }
    problems
}

/// The statuses in the table under `heading`, whose last cell is what is
/// missing: there for a row not met, and for no other.
fn statuses<'a>(page: &'a str, heading: &str) -> Vec<(&'a str, &'a str)> {
    let from = page.find(heading).unwrap_or_else(|| panic!("no {heading}"));
    let section = &page[from + heading.len()..];
    let table = section[section.find("\n| ").expect("a table") + 1..]
        .split("\n\n")
        .next()
        .expect("a table");
    // `| |` at a row's end is an empty cell.
    rows(table)
        .skip(1)
        .map(|cells| {
            let (row, status) = (cells[0], cells[1]);
            assert!(STATUSES.contains(&status), "{row}: {status}");
            let has_gap = !cells
                .last()
                .expect("a cell")
                .trim_matches('|')
                .trim()
                .is_empty();
            let wants_gap = !["met", "not applicable"].contains(&status);
            assert_eq!(has_gap, wants_gap, "{row} is {status}");
            (row, status)
        })
        .collect()
}

#[test]
fn the_summary_by_chapter_follows_its_requirements() {
    let problems = asvs_problems(
        &read("docs/security/owasp.md"),
        &read("docs/security/asvs-5-l2.md"),
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_summary_that_fell_behind_is_found() {
    let owasp = read("docs/security/owasp.md");
    let asvs = read("docs/security/asvs-5-l2.md");
    let broken = |page: &str, from: &str, to: &str| {
        assert_eq!(page.matches(from).count(), 1, "{from}");
        page.replace(from, to)
    };
    let v2 = "(asvs-5-l2.md#v2-validation-and-business-logic) | met |";
    let status = broken(&owasp, v2, &v2.replace("met", "partly"));
    assert_eq!(asvs_problems(&status, &asvs).len(), 1);
    let row = rows(&asvs)
        .find(|cells| cells[0] == "V2.4.1")
        .expect("V2.4.1")[..4]
        .join(" | ");
    // The count, the count of all, the chapter's status and its gaps.
    let detail = broken(&asvs, &row, &row.replace("| met", "| partly"));
    assert_eq!(asvs_problems(&owasp, &detail).len(), 4);
}

#[test]
fn the_counts_in_words_are_their_tables() {
    let owasp = read("docs/security/owasp.md");
    let said = owasp.replace('\n', " ");
    let mcp = statuses(&owasp, "\n## OWASP MCP Top 10, by risk");
    assert_eq!(mcp.len(), 10);
    let words = format!(
        "{} met, {} partly, {} accepted (#1181) and {} not applicable.",
        count(&mcp, "met"),
        count(&mcp, "partly"),
        count(&mcp, "accepted"),
        count(&mcp, "not applicable"),
    );
    assert!(
        said.contains(&words),
        "the MCP Top 10 should say \"{words}\""
    );
    let ssdf = statuses(&owasp, "\n## NIST SSDF (SP 800-218), by practice");
    assert_eq!(ssdf.len(), 19);
    let case = read("docs/assurance/security-1-0.sacm");
    let asvs = read("docs/security/asvs-5-l2.md");
    let all: Vec<_> = requirements(&asvs).into_values().flatten().collect();
    let [met, partly, not_yet, accepted, _] = STATUSES.map(|status| count(&all, status));
    let applies = met + partly + not_yet + accepted;
    let words = format!(
        "{applies} requirements apply: {met} are met, {accepted} are accepted, {partly} are met in part and {not_yet} are not yet met."
    );
    assert!(said.contains(&words), "the page should say \"{words}\"");
    for words in [
        format!("{} of its 19 practices", count(&ssdf, "partly")),
        format!(
            "Of the {} requirements of Level 2, {applies} apply: {met} are met and {accepted} are accepted in writing",
            all.len()
        ),
        format!(
            "{} risks met, {} met in part, {} accepted in writing and {} not applicable",
            count(&mcp, "met"),
            count(&mcp, "partly"),
            count(&mcp, "accepted"),
            count(&mcp, "not applicable"),
        ),
    ] {
        assert!(
            case.contains(&words),
            "the security case should say \"{words}\""
        );
    }
}
