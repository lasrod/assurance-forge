//! The web application's hosting holds the user's decisions of 5 and 8
//! December 2026 (#562, #906; SD16, SD20 of docs/roadmap/security-1-0.md;
//! HO1 to HO3 of docs/security/threat-model.md): this fails when
//!
//! - a workflow triggers on `pull_request_target`;
//! - the job that builds the site (`build` in `.github/workflows/web.yml`)
//!   gains a secret, or more than `contents: read`;
//! - the gate lets a release older than the latest published one, or one
//!   whose commit has not passed its checks, through to production;
//! - a job that sees a secret, or deploys, loses its GitHub Environment,
//!   checks out code, or deploys without the attested site: for daily the one
//!   this run built, for production the one the published release holds, which
//!   the Release workflow built from the same tag and commit (#1688);
//! - the Cloudflare token reaches any job but the two deploys, each in its
//!   own environment;
//! - `deploy/web/_headers` loses the CSP, `frame-ancestors 'none'`, the
//!   wasm core's `script-src 'self' 'wasm-unsafe-eval'`, `nosniff` or HSTS.
//!
//! The workflows are read line by line, as they are written here (block
//! style, two spaces to a level), not by a YAML parser: enough to find a
//! job, its keys and what its steps name. Each rule is shown to fire on the
//! real files changed to break it. `deploy/web/site.test.mjs` checks the
//! header file in more detail (nothing off the origin), as the workflow's
//! build does before it stages the site.

use std::fs;
use std::path::{Path, PathBuf};

const WEB: &str = ".github/workflows/web.yml";
const HEADERS: &str = "deploy/web/_headers";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Every workflow, by its path, and its text.
fn workflows() -> Vec<(String, String)> {
    let folder = root().join(".github/workflows");
    let mut found: Vec<(String, String)> = fs::read_dir(&folder)
        .expect("the workflows")
        .map(|entry| entry.expect("a workflow").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext == "yml" || ext == "yaml")
        })
        .map(|path| {
            let name = format!(
                ".github/workflows/{}",
                path.file_name().unwrap().to_string_lossy()
            );
            (name, fs::read_to_string(&path).expect("a workflow's text"))
        })
        .collect();
    found.sort();
    found
}

/// A line without its comment: none for a comment line or a blank one.
fn code(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    // A comment after the code starts at " #" outside quotes.
    let (mut single, mut double) = (false, false);
    let bytes = line.as_bytes();
    for (at, &byte) in bytes.iter().enumerate() {
        match byte {
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'#' if !single && !double && at > 0 && bytes[at - 1] == b' ' => {
                return Some(line[..at].trim_end());
            }
            _ => {}
        }
    }
    Some(line.trim_end())
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// A workflow's code lines, comments gone, but for a block scalar's
/// (`run: |`, `key: >-`): every line of one is text that GitHub expands
/// `${{ }}` in, a shell's `#` comment included, so each is kept whole.
fn lines(text: &str) -> Vec<&str> {
    let mut kept = Vec::new();
    // The indent of the key whose block scalar the lines are in.
    let mut block: Option<usize> = None;
    for line in text.lines() {
        if let Some(key) = block {
            if line.trim().is_empty() {
                continue;
            }
            if indent(line) > key {
                kept.push(line.trim_end());
                continue;
            }
            block = None;
        }
        let Some(code) = code(line) else { continue };
        if opens_block(code) {
            block = Some(indent(line));
        }
        kept.push(code);
    }
    kept
}

/// Whether a code line is a key whose value is a block scalar: `key: |`,
/// `- run: >-`, with a chomping or an indentation indicator or none.
fn opens_block(code: &str) -> bool {
    code.rsplit_once(' ').is_some_and(|(key, value)| {
        key.ends_with(':')
            && value.starts_with(['|', '>'])
            && value[1..]
                .chars()
                .all(|c| c == '-' || c == '+' || c.is_ascii_digit())
    })
}

/// Whether a line names the word `secrets`, however a secret is read:
/// `secrets.NAME`, `secrets['NAME']`, `toJSON(secrets)`, `secrets: inherit`.
fn names_secrets(line: &str) -> bool {
    line.match_indices("secrets").any(|(at, word)| {
        let part = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        !line[..at].chars().next_back().is_some_and(part)
            && !line[at + word.len()..].chars().next().is_some_and(part)
    })
}

/// A job: its id and its code lines, the id's own line first.
struct Job<'a> {
    id: String,
    lines: Vec<&'a str>,
}

impl Job<'_> {
    /// The value of the job's key `key`, with the lines nested under it.
    fn value(&self, key: &str) -> Option<String> {
        let prefix = format!("{key}:");
        let at = self
            .lines
            .iter()
            .position(|line| indent(line) == 4 && line.trim_start().starts_with(&prefix))?;
        let mut value = vec![
            self.lines[at].trim_start()[prefix.len()..]
                .trim()
                .to_owned(),
        ];
        value.extend(
            self.lines[at + 1..]
                .iter()
                .take_while(|line| indent(line) > 4)
                .map(|line| line.trim().to_owned()),
        );
        Some(value.join("\n").trim().to_owned())
    }

    /// The environment the job runs in, by name.
    fn environment(&self) -> Option<String> {
        let value = self.value("environment")?;
        let name = value
            .lines()
            .find_map(|line| line.strip_prefix("name:"))
            .unwrap_or(value.lines().next().unwrap_or(""));
        Some(name.trim().trim_matches(['\'', '"']).to_owned()).filter(|name| !name.is_empty())
    }

    /// The job's permissions, one `scope: access` to an entry.
    fn permissions(&self) -> Vec<String> {
        self.value("permissions")
            .map(|value| {
                value
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn names(&self, text: &str) -> bool {
        self.lines.iter().any(|line| line.contains(text))
    }

    /// Whether the job reads a secret, however it is written: the word
    /// `secrets` anywhere in its code or its scripts.
    fn uses_secrets(&self) -> bool {
        self.lines.iter().any(|line| names_secrets(line))
    }

    fn needs(&self) -> String {
        self.value("needs").unwrap_or_default()
    }
}

/// A workflow's jobs, in order.
fn jobs(text: &str) -> Vec<Job<'_>> {
    let lines = lines(text);
    let Some(start) = lines.iter().position(|line| *line == "jobs:") else {
        return Vec::new();
    };
    let mut jobs: Vec<Job> = Vec::new();
    for line in &lines[start + 1..] {
        if indent(line) == 0 {
            break;
        }
        if indent(line) == 2 && line.ends_with(':') {
            jobs.push(Job {
                id: line.trim().trim_end_matches(':').to_owned(),
                lines: vec![line],
            });
        } else if let Some(job) = jobs.last_mut() {
            job.lines.push(line);
        }
    }
    jobs
}

/// A deploy: the job, the environment it must run in, what its condition
/// must hold, the job it must come after, the workflow that must have built
/// the site it deploys, and how it gets that site.
struct Deploy {
    id: &'static str,
    environment: &'static str,
    condition: &'static str,
    after: &'static str,
    signer: &'static str,
    from: &'static str,
}

const DEPLOYS: [Deploy; 2] = [
    Deploy {
        id: "deploy-daily",
        environment: "daily",
        condition: "github.ref == 'refs/heads/main'",
        after: "attest",
        signer: "web.yml",
        from: "actions/download-artifact@",
    },
    Deploy {
        id: "deploy-production",
        environment: "production",
        condition: "github.event_name == 'release'",
        after: "gate",
        signer: "release.yml",
        from: "gh release download \"$TAG\"",
    },
];

/// How a deploy verifies its site: signed by `signer`, for the ref and the
/// commit of this run, on GitHub's own runners.
fn verifies(job: &Job, signer: &str) -> bool {
    let script = job.lines.join("\n");
    let Some(at) = script.find("gh attestation verify ") else {
        return false;
    };
    let mut command = String::new();
    for line in script[at..].lines() {
        let line = line.trim();
        let Some(more) = line.strip_suffix('\\') else {
            command.push_str(line);
            break;
        };
        command.push_str(more);
    }
    [
        "--repo \"$GH_REPO\"",
        &format!("--signer-workflow \"$GH_REPO/.github/workflows/{signer}\""),
        "--source-ref \"$GITHUB_REF\"",
        "--source-digest \"$GITHUB_SHA\"",
        "--deny-self-hosted-runners",
    ]
    .iter()
    .all(|part| command.contains(part))
        && !command.contains("||")
}

/// What the workflows break of the 8 December decision, each a sentence.
fn workflow_problems(workflows: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, text) in workflows {
        let code = lines(text).join("\n");
        if code.contains("pull_request_target") {
            problems.push(format!("{path} uses pull_request_target"));
        }
        if path != WEB && (code.contains("CLOUDFLARE") || code.contains("wrangler")) {
            problems.push(format!(
                "{path} names Cloudflare: only {WEB}'s deploy jobs may"
            ));
        }
    }
    let Some((_, web)) = workflows.iter().find(|(path, _)| path == WEB) else {
        problems.push(format!("no {WEB}"));
        return problems;
    };
    // What every job inherits: the workflow's own env, defaults and the like.
    let preamble = lines(web);
    let preamble = &preamble[..preamble
        .iter()
        .position(|line| *line == "jobs:")
        .unwrap_or(preamble.len())];
    if preamble.iter().any(|line| names_secrets(line)) {
        problems.push(format!(
            "{WEB}: the workflow names a secret outside its jobs, which every job sees"
        ));
    }
    if !lines(web).contains(&"permissions: {}") {
        problems.push(format!(
            "{WEB}: the workflow's token is not `permissions: {{}}`"
        ));
    }
    let jobs = jobs(web);
    match jobs.iter().find(|job| job.id == "build") {
        None => problems.push(format!("{WEB}: no build job")),
        Some(build) => {
            if build.uses_secrets() {
                problems.push(format!("{WEB}: the build job uses a secret"));
            }
            if build.environment().is_some() {
                problems.push(format!(
                    "{WEB}: the build job runs in an environment, where secrets are"
                ));
            }
            if build.permissions() != ["contents: read"] {
                problems.push(format!(
                    "{WEB}: the build job's token is {:?}, not contents: read alone",
                    build.permissions()
                ));
            }
        }
    }
    // A release goes to production only when it is the latest, and, as
    // main does to daily, only once its commit's checks passed.
    match jobs.iter().find(|job| job.id == "gate") {
        None => problems.push(format!("{WEB}: no gate job")),
        Some(gate) => {
            if !gate.names("node deploy/web/site.mjs release") {
                problems.push(format!(
                    "{WEB}: the gate does not refuse a release older than the latest"
                ));
            }
            let checked = gate
                .lines
                .iter()
                .filter(|line| line.contains("! checks_passed"))
                .count();
            if checked < 2 {
                problems.push(format!(
                    "{WEB}: the gate does not check both channels' CI and Security runs"
                ));
            }
        }
    }
    match jobs.iter().find(|job| job.id == "attest") {
        Some(attest) if attest.needs().contains("build") => {}
        _ => problems.push(format!("{WEB}: no attest job after the build")),
    }
    for job in &jobs {
        let deploys = job
            .lines
            .iter()
            .any(|line| line.contains("wrangler deploy") && !line.contains("--dry-run"));
        let secret = job.uses_secrets();
        if !(deploys || secret) {
            continue;
        }
        let Some(Deploy {
            environment,
            condition,
            after,
            signer,
            from,
            ..
        }) = DEPLOYS.iter().find(|deploy| deploy.id == job.id)
        else {
            problems.push(format!(
                "{WEB}: job {} {}: only the deploy jobs may",
                job.id,
                if deploys { "deploys" } else { "uses a secret" }
            ));
            continue;
        };
        if job.environment().as_deref() != Some(environment) {
            problems.push(format!(
                "{WEB}: job {} is not in the {environment} environment",
                job.id
            ));
        }
        if job.names("actions/checkout") {
            problems.push(format!("{WEB}: job {} checks out code", job.id));
        }
        if !job.needs().contains(after) || !job.names(from) || !verifies(job, signer) {
            problems.push(format!(
                "{WEB}: job {} deploys without verifying the attested site",
                job.id
            ));
        }
        if !job.value("if").unwrap_or_default().contains(condition) {
            problems.push(format!(
                "{WEB}: job {}'s condition lacks {condition}",
                job.id
            ));
        }
    }
    for (path, text) in workflows {
        for job in self::jobs(text) {
            if job.names("node-version-file:") && !job.names("actions/checkout") {
                problems.push(format!(
                    "{path}: job {} reads a file of a checkout it does not have",
                    job.id
                ));
            }
        }
    }
    for Deploy { id, .. } in DEPLOYS {
        if !jobs
            .iter()
            .any(|job| job.id == id && job.names("secrets.CLOUDFLARE_API_TOKEN"))
        {
            problems.push(format!("{WEB}: no deploy job {id} with the token"));
        }
    }
    problems
}

/// The value of the `/*` rule's header `name`, from the header file.
fn every_response(headers: &str, name: &str) -> Option<String> {
    let mut in_all = false;
    for line in headers.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if indent(line) == 0 {
            in_all = line.trim() == "/*";
            continue;
        }
        if in_all
            && let Some((key, value)) = line.trim().split_once(':')
            && key.eq_ignore_ascii_case(name)
        {
            return Some(value.trim().to_owned());
        }
    }
    None
}

/// What the header file lacks of SD16, each a sentence.
fn header_problems(headers: &str) -> Vec<String> {
    let mut problems = Vec::new();
    match every_response(headers, "Content-Security-Policy") {
        None => problems.push(format!("{HEADERS}: no CSP on every response")),
        Some(policy) => {
            let directives: Vec<Vec<&str>> = policy
                .split(';')
                .map(|part| part.split_whitespace().collect())
                .collect();
            let directive =
                |name: &str| directives.iter().find(|parts| parts.first() == Some(&name));
            if directive("frame-ancestors").map(|parts| &parts[1..]) != Some(&["'none'"][..]) {
                problems.push(format!("{HEADERS}: the CSP is not frame-ancestors 'none'"));
            }
            if directive("script-src").map(|parts| &parts[1..])
                != Some(&["'self'", "'wasm-unsafe-eval'"][..])
            {
                problems.push(format!(
                    "{HEADERS}: the CSP's script-src is not 'self' 'wasm-unsafe-eval' alone"
                ));
            }
            if directive("default-src").map(|parts| &parts[1..]) != Some(&["'none'"][..]) {
                problems.push(format!("{HEADERS}: the CSP's default-src is not 'none'"));
            }
        }
    }
    if !every_response(headers, "X-Content-Type-Options").is_some_and(|value| value == "nosniff") {
        problems.push(format!("{HEADERS}: no X-Content-Type-Options: nosniff"));
    }
    if !every_response(headers, "Strict-Transport-Security")
        .is_some_and(|value| value.contains("max-age="))
    {
        problems.push(format!("{HEADERS}: no Strict-Transport-Security"));
    }
    problems
}

#[test]
fn the_hosting_holds_the_decisions_of_5_and_8_december() {
    let mut problems = workflow_problems(&workflows());
    problems.extend(header_problems(&read(HEADERS)));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The workflows with web.yml's text changed from `from` to `to`, which it must hold.
fn with_web(from: &str, to: &str) -> Vec<(String, String)> {
    workflows()
        .into_iter()
        .map(|(path, text)| {
            if path == WEB {
                assert!(text.contains(from), "{WEB} holds {from:?}");
                let changed = text.replacen(from, to, 1);
                (path, changed)
            } else {
                (path, text)
            }
        })
        .collect()
}

fn fires(problems: Vec<String>, expected: &str) {
    assert!(
        problems.iter().any(|problem| problem.contains(expected)),
        "expected {expected:?} among {problems:#?}"
    );
}

#[test]
fn a_deploy_job_that_loses_its_environment_fails() {
    fires(
        workflow_problems(&with_web(
            "    environment:\n      name: daily\n      url: https://daily.assurance-forge.com\n",
            "",
        )),
        "job deploy-daily is not in the daily environment",
    );
    fires(
        workflow_problems(&with_web("      name: production\n", "      name: daily\n")),
        "job deploy-production is not in the production environment",
    );
}

#[test]
fn a_build_job_that_gains_a_secret_or_a_wider_token_fails() {
    fires(
        workflow_problems(&with_web(
            "      CHANNEL: ${{ needs.gate.outputs.channel }}\n",
            "      CHANNEL: ${{ needs.gate.outputs.channel }}\n      TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}\n",
        )),
        "the build job uses a secret",
    );
    for written in [
        "${{ secrets['CLOUDFLARE_API_TOKEN'] }}",
        "${{ toJSON(secrets) }}",
        "${{ secrets[format('{0}', 'CLOUDFLARE_API_TOKEN')] }}",
    ] {
        fires(
            workflow_problems(&with_web(
                "      CHANNEL: ${{ needs.gate.outputs.channel }}\n",
                &format!(
                    "      CHANNEL: ${{{{ needs.gate.outputs.channel }}}}\n      TOKEN: {written}\n"
                ),
            )),
            "the build job uses a secret",
        );
    }
    // In a script, after a shell's `#` or on a comment line of its own:
    // GitHub expands it there all the same.
    for planted in [
        "          true # ${{ secrets.CLOUDFLARE_API_TOKEN }}\n",
        "          # ${{ secrets.CLOUDFLARE_API_TOKEN }}\n",
    ] {
        fires(
            workflow_problems(&with_web(
                "          rm -rf \"$RUNNER_TEMP/site/node_modules\"",
                &format!("{planted}          rm -rf \"$RUNNER_TEMP/site/node_modules\""),
            )),
            "the build job uses a secret",
        );
    }
    // In the workflow's own env, which the build job inherits.
    fires(
        workflow_problems(&with_web(
            "\npermissions: {}\n",
            "\npermissions: {}\n\nenv:\n  TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}\n",
        )),
        "names a secret outside its jobs",
    );
    // A name that only holds the word is no secret.
    assert!(
        !workflow_problems(&with_web(
            "      CHANNEL: ${{ needs.gate.outputs.channel }}\n",
            "      CHANNEL: ${{ needs.gate.outputs.channel }}\n      NO_SECRETS_HERE: none\n",
        ))
        .iter()
        .any(|problem| problem.contains("uses a secret"))
    );
    fires(
        workflow_problems(&with_web(
            "    permissions:\n      contents: read\n    env:\n      CHANNEL",
            "    permissions:\n      contents: read\n      id-token: write\n    env:\n      CHANNEL",
        )),
        "the build job's token",
    );
}

#[test]
fn a_release_gate_without_the_latest_or_the_checks_fails() {
    fires(
        workflow_problems(&with_web(
            "if ! node deploy/web/site.mjs release",
            "if ! true",
        )),
        "the gate does not refuse a release older than the latest",
    );
    fires(
        workflow_problems(&with_web(
            "            elif ! checks_passed; then\n              echo \"::error::",
            "            elif false; then\n              echo \"::error::",
        )),
        "the gate does not check both channels' CI and Security runs",
    );
}

#[test]
fn a_deploy_that_reads_the_node_version_from_a_checkout_fails() {
    // A deploy checks nothing out, and a pull request's dry run skips it:
    // nothing else shows this before the night's deploy.
    fires(
        workflow_problems(&with_web(
            "          node-version: ${{ needs.gate.outputs.node }}",
            "          node-version-file: .node-version",
        )),
        "reads a file of a checkout it does not have",
    );
}

#[test]
fn pull_request_target_anywhere_fails() {
    fires(
        workflow_problems(&with_web("  pull_request:\n", "  pull_request_target:\n")),
        "uses pull_request_target",
    );
    // In a comment it is only words.
    assert!(
        !workflow_problems(&with_web(
            "  pull_request:\n",
            "  pull_request: # not pull_request_target\n"
        ))
        .iter()
        .any(|problem| problem.contains("pull_request_target"))
    );
}

#[test]
fn a_secret_in_another_job_or_a_deploy_without_the_attestation_fails() {
    fires(
        workflow_problems(&with_web(
            "          GH_TOKEN: ${{ github.token }}\n          GH_REPO: ${{ github.repository }}\n        run: |\n          version=",
            "          GH_TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}\n          GH_REPO: ${{ github.repository }}\n        run: |\n          version=",
        )),
        "job gate uses a secret",
    );
    fires(
        workflow_problems(&with_web(
            "    needs: [gate, build, attest]\n    if: >-\n      needs.gate.outputs.deploy == 'true' && needs.gate.outputs.channel == 'daily'",
            "    needs: [gate, build]\n    if: >-\n      needs.gate.outputs.deploy == 'true' && needs.gate.outputs.channel == 'daily'",
        )),
        "job deploy-daily deploys without verifying the attested site",
    );
    fires(
        workflow_problems(&with_web(
            "      github.event_name == 'release' && startsWith",
            "      startsWith",
        )),
        "job deploy-production's condition lacks github.event_name == 'release'",
    );
}

#[test]
fn a_release_deployed_from_anything_but_its_own_attested_site_fails() {
    let expected = "job deploy-production deploys without verifying the attested site";
    for (from, to) in [
        // Built by another workflow, or of another tag or commit.
        ("workflows/release.yml\" \\", "workflows/web.yml\" \\"),
        (
            "release.yml\" \\\n            --source-ref \"$GITHUB_REF\" --source-digest \"$GITHUB_SHA\"",
            "release.yml\" \\\n            --source-ref \"$GITHUB_REF\"",
        ),
        (
            "release.yml\" \\\n            --source-ref \"$GITHUB_REF\"",
            "release.yml\" \\\n           ",
        ),
        // Not the file on the release.
        ("gh release download \"$TAG\"", "gh run download"),
        (
            "gh attestation verify \"$RUNNER_TEMP/out/$file\"",
            "true \"$RUNNER_TEMP/out/$file\"",
        ),
        // Before the gate has said that it may be.
        (
            "    needs: gate\n    if: >-\n",
            "    needs: prepare\n    if: >-\n",
        ),
    ] {
        fires(workflow_problems(&with_web(from, to)), expected);
    }
}

#[test]
fn headers_without_the_csp_or_frame_ancestors_fail() {
    let headers = read(HEADERS);
    let changed = |from: &str, to: &str| {
        assert!(headers.contains(from), "{HEADERS} holds {from:?}");
        header_problems(&headers.replacen(from, to, 1))
    };
    fires(changed("  Content-Security-Policy:", "  X-Gone:"), "no CSP");
    fires(
        changed("; frame-ancestors 'none'", ""),
        "frame-ancestors 'none'",
    );
    fires(
        changed("frame-ancestors 'none'", "frame-ancestors 'self'"),
        "frame-ancestors 'none'",
    );
    fires(
        changed("'wasm-unsafe-eval'", "'wasm-unsafe-eval' 'unsafe-inline'"),
        "script-src",
    );
    fires(
        changed(
            "X-Content-Type-Options: nosniff",
            "X-Content-Type-Options: none",
        ),
        "nosniff",
    );
    fires(
        changed("  Strict-Transport-Security:", "  X-Gone-Too:"),
        "Strict-Transport-Security",
    );
}
