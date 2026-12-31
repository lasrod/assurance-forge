//! DE4 of docs/security/threat-model.md: an action or a reusable workflow a
//! GitHub workflow uses is named by the commit it is at, never by a tag or a
//! branch, which its owner can move to other code. The Scorecard job reports
//! one that is not, and passes all the same; this fails.
//!
//! And RL1: the token GitHub gives a workflow's job can write only what is in
//! [`WRITES`], each with the reason beside it in the workflow.

use std::path::Path;

/// What each `uses:` of a workflow names, with its line. The workflows are
/// read line by line, as they are written here: a key and its value on one
/// line.
fn uses(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .filter_map(|(at, line)| {
            let line = line.trim_start();
            let line = line.strip_prefix("- ").unwrap_or(line).trim_start();
            let value = line
                .strip_prefix("uses:")
                .or_else(|| line.strip_prefix("\"uses\":"))
                .or_else(|| line.strip_prefix("'uses':"))?;
            let value = value.split(" #").next().unwrap_or_default().trim();
            Some((at + 1, value.trim_matches(['"', '\''])))
        })
        .collect()
}

/// The lines that have a `uses` key in any spelling: quoted, with a space
/// before its colon, or inside braces. One `uses` does not read is found here.
fn has_uses(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with('#'))
        .filter(|(_, line)| {
            line.match_indices("uses").any(|(at, word)| {
                let before = line[..at].chars().next_back();
                let after = line[at + word.len()..].trim_start_matches(['"', '\'']);
                !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
                    && after.trim_start().starts_with(':')
            })
        })
        .map(|(at, _)| at + 1)
        .collect()
}

/// The lines with a key in quotes, an explicit key (`?`) or a tab, which a
/// comment may begin after: none is written here, and a quoted key can have its letters escaped, so that no
/// search for a word finds it (`"us\u0065s"`). The lines of a text after
/// `key: |` are not read: they are no keys, and a script has JSON in it.
fn unread_keys(text: &str) -> Vec<usize> {
    /// Whether `text` starts with a quoted key, a tag or an anchor before it.
    fn quoted(text: &str) -> bool {
        let mut text = text.trim_start();
        while text.starts_with(['&', '!']) {
            text = text
                .split_once(char::is_whitespace)
                .map_or("", |(_, rest)| rest)
                .trim_start();
        }
        let Some(quote) = text.chars().next().filter(|c| ['"', '\''].contains(c)) else {
            return false;
        };
        let mut escaped = false;
        let end = text[1..].find(|c| {
            let ends = c == quote && !escaped;
            escaped = c == '\\' && quote == '"' && !escaped;
            ends
        });
        // Two quotes together in single quotes are one in the key.
        end.is_some_and(|end| {
            let after = &text[end + 2..];
            after.trim_start().starts_with(':') || quote == '\'' && after.starts_with('\'')
        })
    }
    /// Whether `text` starts with an explicit key's mark.
    fn explicit(text: &str) -> bool {
        text.trim_start()
            .strip_prefix('?')
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    }
    // The column of the key whose text is being passed over.
    let mut within: Option<usize> = None;
    text.lines()
        .enumerate()
        .filter(|(_, whole)| {
            if whole.contains('\t') {
                return true;
            }
            let mut line = whole.trim_start();
            if let Some(key) = within {
                if line.is_empty() || whole.len() - line.len() > key {
                    return false;
                }
                within = None;
            }
            while let Some(rest) = line.strip_prefix("- ") {
                line = rest.trim_start();
            }
            if let Some((key, "|" | ">" | "|-" | ">-" | "|+" | ">+")) = line.split_once(": ")
                && key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
            {
                within = Some(whole.len() - line.len());
            }
            explicit(line)
                || quoted(line)
                || line
                    .match_indices(['{', '[', ','])
                    .any(|(at, _)| quoted(&line[at + 1..]) || explicit(&line[at + 1..]))
        })
        .map(|(at, _)| at + 1)
        .collect()
}

/// Whether `name` ends with a whole commit, or is a workflow of this
/// repository, which is read here itself. An action of the repository is not
/// pinned, whatever its folder is named: what it uses in turn is not read.
fn is_pinned(name: &str) -> bool {
    if name.starts_with('.') {
        return name
            .strip_prefix("./.github/workflows/")
            .is_some_and(|file| !file.contains(['/', '@']));
    }
    name.rsplit_once('@').is_some_and(|(action, commit)| {
        !action.is_empty()
            && commit.len() == 40
            && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

#[test]
fn every_action_a_workflow_uses_is_pinned_to_a_commit() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut read = 0;
    let mut loose = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the workflows") {
        let path = entry.expect("a workflow").path();
        let text = std::fs::read_to_string(&path).expect("a workflow's text");
        let found = uses(&text);
        assert!(
            unread_keys(&text).is_empty(),
            "{}: a key not read at {:?}",
            path.display(),
            unread_keys(&text)
        );
        // One written in a way `uses` does not read is not passed over.
        let lines: Vec<usize> = found.iter().map(|(line, _)| *line).collect();
        assert_eq!(
            lines,
            has_uses(&text),
            "{}: a `uses` not read",
            path.display()
        );
        read += found.len();
        for (line, name) in found {
            if !is_pinned(name) {
                loose.push(format!("{}:{line}: {name}", path.display()));
            }
        }
    }
    assert!(read > 50, "only {read} uses read");
    assert!(
        loose.is_empty(),
        "not pinned to a commit:\n{}",
        loose.join("\n")
    );
}

#[test]
fn an_action_named_by_a_tag_or_a_branch_is_not_pinned() {
    let commit = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    let text = format!(
        "      - uses: actions/checkout@{commit} # v7.0.1\n        uses: \"a/b/.github/workflows/c.yml@{commit}\"\n      - uses: ./.github/workflows/own.yml\n"
    );
    let found = uses(&text);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.iter().all(|(_, name)| is_pinned(name)), "{found:?}");
    for loose in [
        "actions/checkout@v7",
        "actions/checkout@main",
        "actions/checkout@3d3c42e",
        "actions/checkout",
        "docker://alpine:3.22",
        "./.github/actions/own",
        "./.github/workflows/../actions/own",
        "./.github/actions/own@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "./.github/workflows/own@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "../own@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
    ] {
        assert!(!is_pinned(loose), "{loose}");
    }
}

#[test]
fn a_uses_in_another_spelling_is_found() {
    for line in [
        "      - uses : actions/checkout@v7",
        "      - {uses: actions/checkout@v7}",
        "      - {\"uses\": \"actions/checkout@v7\"}",
        "      - 'uses' : actions/checkout@v7",
    ] {
        assert_eq!(has_uses(line), [1], "{line}");
        assert!(uses(line).is_empty(), "{line}");
    }
    assert!(has_uses("# uses: a/b@v1\n      - run: echo this uses nothing").is_empty());
}

#[test]
fn a_key_in_quotes_is_refused_as_its_letters_may_be_escaped() {
    for line in [
        "      - \"us\\u0065s\": actions/checkout@v7",
        "        \"us\\u0065s\" : actions/checkout@v7",
        "      - {\"us\\u0065s\": actions/checkout@v7}",
        "      - {name: x, \"us\\u0065s\": actions/checkout@v7}",
        "      - - \"\\x75ses\": actions/checkout@v7",
        "      - ? \"us\\u0065s\"",
        "      - ?",
        "        ?",
        "      - { ? \"us\\u0065s\" : actions/checkout@v7 }",
        "      - [a, ? uses : actions/checkout@v7]",
        "    steps: [\"us\\u0065s\": actions/checkout@v7]",
        "      - uses: actions/checkout@v7\t#@0123456789012345678901234567890123456789",
        "        &a \"us\\u0065s\": actions/checkout@v7",
        "        !!str \"us\\u0065s\": actions/checkout@v7",
        "        \"a\\\"b\": c",
        "        'uses': actions/checkout@v7",
        "        'us''es': actions/checkout@v7",
    ] {
        assert_eq!(unread_keys(line), [1], "{line}");
    }
    let read = "      - uses: \"a/b@c\"\n        with: {name: \"x\", y: 'z'}\n      - \"a value\"\n      - run: grep -q '\"name\": \"x\"' file\n";
    assert!(unread_keys(read).is_empty(), "{:?}", unread_keys(read));
    // A script's lines are not keys; the first line after it is read again, as
    // is what follows a line that only looks as if a text began.
    let script = "      - run: |\n          echo '{\"a\": 1}'\n\n        \"us\\u0065s\": a/b@v1\n";
    assert_eq!(unread_keys(script), [4]);
    for before in [
        "        # run: |",
        "        name: a |",
        "        run: | # x",
    ] {
        let text = format!("{before}\n          \"us\\u0065s\": a/b@v1\n");
        assert_eq!(unread_keys(&text), [2], "{before}");
    }
}

/// Every write a job's token is given: the workflow, the job and the scope. A
/// new one is added here once somebody has read what the job does and found
/// that it cannot do it without.
const WRITES: &[(&str, &str, &str)] = &[
    // actions/deploy-pages asks for both.
    ("docs-pages.yml", "deploy", "pages"),
    ("docs-pages.yml", "deploy", "id-token"),
    // Each opens, labels or comments on an issue with `gh`.
    ("nightly.yml", "report", "issues"),
    ("outside.yml", "label", "issues"),
    ("website-release.yml", "report", "issues"),
    // The draft release and its files, and their attestations.
    ("release.yml", "release", "contents"),
    ("release.yml", "release", "id-token"),
    ("release.yml", "release", "attestations"),
    // The attestation of a record, and of the site.
    ("results.yml", "sign", "id-token"),
    ("results.yml", "sign", "attestations"),
    ("web.yml", "attest", "id-token"),
    ("web.yml", "attest", "attestations"),
    // What codeql-action uploads.
    ("security.yml", "osv-scanner", "security-events"),
    ("security.yml", "codeql", "security-events"),
    ("security.yml", "scorecard", "security-events"),
    // Scorecard publishes its results as this workflow.
    ("security.yml", "scorecard", "id-token"),
];

/// A line's plain key and what follows its colon: `None` for a quoted key, a
/// list's entry, a brace, or anything else.
fn plain_key(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.trim_start().split_once(':')?;
    let plain = !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    (plain && (value.is_empty() || value.starts_with(' '))).then_some((key, value.trim()))
}

/// The writes a workflow's jobs are given, as (job, scope), and what is wrong
/// with its permissions. A workflow is read as they are written here: two
/// spaces to a level, one plain key to a line. At the levels where a
/// permission can be, any other spelling is a problem, never passed over.
fn writes(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut given = Vec::new();
    let mut problems = Vec::new();
    let mut at_the_top = false;
    let mut in_jobs = false;
    let mut job: Option<String> = None;
    // The indent of the `permissions:` the lines are under.
    let mut under: Option<usize> = None;
    // Whether the last line was the name of a job, or `permissions:`: what is
    // in it is on the next line, where it is read.
    let mut opened = false;
    // Some readers of YAML end a line at each of these too, which would hide a
    // key behind a comment.
    if text
        .replace("\r\n", "\n")
        .contains(['\r', '\u{85}', '\u{2028}', '\u{2029}'])
    {
        problems.push("a line ended by another character than a line feed".to_owned());
    }
    // A last line, so that a job or `permissions:` at the end is not left open.
    for (at, line) in text.lines().chain(["end:"]).enumerate() {
        let indent = line.len() - line.trim_start().len();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let mut wrong = |what: &str| problems.push(format!("line {}: {what}: {line}", at + 1));
        if std::mem::take(&mut opened) {
            match under {
                Some(level) if indent != level + 2 => wrong("empty permissions before this"),
                None if indent != 4 => wrong("a job not read before this"),
                _ => {}
            }
        }
        if let Some(level) = under {
            if indent > level {
                let (code, why) = line.split_once(" #").unwrap_or((line, ""));
                let key = plain_key(code).filter(|_| indent == level + 2);
                match (key, &job) {
                    (Some((_, "read" | "none")), _) => {}
                    (Some((_, "write")), None) => wrong("a write for every job"),
                    (Some((scope, "write")), Some(job)) => {
                        if why.trim().is_empty() {
                            wrong("a write with no reason on its line");
                        }
                        given.push((job.clone(), scope.to_owned()));
                    }
                    _ => wrong("a permission not read"),
                }
                continue;
            }
            under = None;
        }
        // Where a job's or the workflow's own keys are.
        let level = match (in_jobs, indent) {
            (_, 0) | (true, 1..=4) => indent,
            (true, _) if job.is_none() => indent,
            _ => continue,
        };
        let code = line.split(" #").next().unwrap_or_default();
        let Some((key, value)) = plain_key(code) else {
            wrong("a key not read");
            continue;
        };
        match level {
            0 => {
                job = None;
                in_jobs = key == "jobs";
                if in_jobs && !value.is_empty() {
                    wrong("jobs not read");
                }
            }
            2 if value.is_empty() => {
                job = Some(key.to_owned());
                opened = true;
            }
            4 if job.is_some() => {}
            _ => wrong("a job not read"),
        }
        if key == "permissions" && level != 2 {
            at_the_top |= level == 0;
            match value {
                "" => {
                    under = Some(level);
                    opened = true;
                }
                "{}" => {}
                _ => wrong("permissions not read"),
            }
        }
    }
    if !at_the_top {
        problems.push("no permissions at the top".to_owned());
    }
    (given, problems)
}

#[test]
fn a_workflows_token_writes_only_what_a_job_is_listed_to_need() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the workflows") {
        let path = entry.expect("a workflow").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).expect("a workflow's text");
        let (given, problems) = writes(&text);
        wrong.extend(problems.iter().map(|problem| format!("{name}: {problem}")));
        found.extend(
            given
                .into_iter()
                .map(|(job, scope)| (name.clone(), job, scope)),
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let mut listed: Vec<_> = WRITES
        .iter()
        .map(|(file, job, scope)| ((*file).to_owned(), (*job).to_owned(), (*scope).to_owned()))
        .collect();
    listed.sort();
    found.sort();
    assert_eq!(found, listed, "the writes given, and those listed");
    // One written as the others are, with a reason, is found, and is not
    // listed.
    let more = "permissions:\n  contents: read\njobs:\n  report:\n    permissions:\n      contents: write # to say so\n      issues: write # to say so\n    runs-on: x\n";
    let (given, problems) = writes(more);
    assert!(problems.is_empty(), "{problems:?}");
    let unlisted: Vec<_> = given
        .iter()
        .filter(|(job, scope)| !WRITES.contains(&("nightly.yml", job, scope)))
        .collect();
    assert_eq!(unlisted, [&("report".to_owned(), "contents".to_owned())]);
}

#[test]
fn a_permission_in_another_spelling_or_place_is_refused() {
    let good = "name: A\non:\n  push:\npermissions:\n  contents: read\njobs:\n  one:\n    runs-on: x\n    permissions:\n      issues: write # to say so\n    steps:\n      - run: echo permissions\n  two:\n    runs-on: x\n";
    assert_eq!(
        writes(good),
        (vec![("one".to_owned(), "issues".to_owned())], Vec::new())
    );
    let top = "permissions:\n  contents: read\n";
    let own = "    permissions:\n      issues: write # to say so\n";
    for (from, to) in [
        // At the top: none, a write, every write.
        (top, ""),
        (top, "permissions:\n  contents: write # to say so\n"),
        (top, "permissions: write-all\n"),
        (top, "permissions: {contents: write}\n"),
        (top, "permissions: read-all\n"),
        (
            top,
            "permissions:\n  contents: read\n\"permissions\": write-all\n",
        ),
        // On a job: no reason, every write, and spellings not read.
        (own, "    permissions:\n      issues: write\n"),
        (own, "    permissions:\n      issues: write #\n"),
        (own, "    permissions: write-all\n"),
        (own, "    permissions: {issues: write}\n"),
        (own, "    permissions: { \"issues\": \"write\" }\n"),
        (own, "    permissions:\n      {issues: write}\n"),
        (own, "    permissions: *all\n"),
        (own, "    permissions : write-all\n"),
        (
            own,
            "    \"permissions\":\n      issues: write # to say so\n",
        ),
        (own, "    'permissions': write-all\n"),
        (own, "    \"permission\\u0073\": write-all\n"),
        (own, "    ? permissions\n    : write-all\n"),
        (
            own,
            "    permissions:\n      \"issues\": write # to say so\n",
        ),
        (own, "    permissions:\n      issues: 'write' # to say so\n"),
        (
            own,
            "    permissions:\n      issues: \"write\" # to say so\n",
        ),
        (own, "    permissions:\n      issues: >-\n        write\n"),
        (own, "    permissions:\n        issues: write # to say so\n"),
        (own, "    # said\r    permissions: write-all\n"),
        (own, "    # said\u{85}    permissions: write-all\n"),
        (own, "    # said\u{2028}    permissions: write-all\n"),
        (own, "    # said\u{2029}    permissions: write-all\n"),
        // Nothing in it.
        (own, "    permissions:\n"),
        (top, "permissions:\n"),
        // A job itself in another spelling.
        (
            "  two:\n    runs-on: x\n",
            "  two: {permissions: write-all}\n",
        ),
        // Its keys further in, or in braces on the next line, or none.
        (
            "  two:\n    runs-on: x\n",
            "  two:\n      permissions: write-all\n",
        ),
        (
            "  two:\n    runs-on: x\n",
            "  two:\n    # said\n      permissions: write-all\n",
        ),
        (
            "  two:\n    runs-on: x\n",
            "  two:\n      {permissions: write-all}\n",
        ),
        (
            "  two:\n    runs-on: x\n",
            "  two:\n    {permissions: write-all}\n",
        ),
        ("  two:\n    runs-on: x\n", "  two:\n"),
        ("  two:\n", "  \"two\":\n"),
        ("  two:\n    runs-on: x\n", "  two: *one\n"),
        ("jobs:\n  one:\n", "jobs:\n    one:\n"),
        ("jobs:\n", "jobs: &all\n"),
        ("jobs:\n", "\"jobs\":\n"),
    ] {
        let text = good.replacen(from, to, 1);
        assert_ne!(text, good, "{from}");
        assert!(!writes(&text).1.is_empty(), "passed over:\n{text}");
    }
}
