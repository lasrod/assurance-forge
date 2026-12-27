//! Every path af-mcp opens or writes on a file (#1123, MF3, MC16): the case
//! `open_case` names, the files `cases` and `patterns` list, the review
//! report beside the case, read when the case opens and before it is
//! written, and written by `save_review` and by `save`. Each is resolved a
//! part at a time, each link read where it is and its target checked
//! before it is followed, so a link inside an allowed folder to another
//! computer's share is refused (AF-MCP-002) before the system is asked to
//! follow it: on Windows that alone connects to the host and offers it the
//! user's sign-in. Each share is on an address of 192.0.2.0/24, kept for
//! documentation, which no host has, so a path followed there waits for
//! its connection to time out, long past the 2 s allowed. Those links are
//! made in CI alone (`real_links`); `src/tests/away.rs` tries the same everywhere,
//! with a stand-in for the disk.
//! A link that stays inside is followed as before.

#[path = "../../af-files/tests/common/tried.rs"]
mod tried;

#[cfg(windows)]
#[path = "../../af-files/tests/common/real_links.rs"]
mod real_links;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use af_mcp::Server;
use serde_json::{Value, json};
use tried::tried;

const AT: f64 = 1_764_000_000_000.0;
const CASE: &str = "prechecks.sacm.xmi";
const REPORT: &str = "prechecks.review.json";

/// A scratch folder for one test: `allowed`, the one folder af-mcp is
/// allowed, holding the sample case in `allowed/brake`, and `hop` beside
/// it, outside.
struct Scratch {
    root: PathBuf,
    allowed: PathBuf,
    hop: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("af-mcp-paths-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let allowed = root.join("allowed");
        let hop = root.join("hop");
        for folder in [allowed.join("brake"), hop.clone()] {
            std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
        }
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/sacm")
            .join(CASE);
        std::fs::copy(&sample, allowed.join("brake").join(CASE))
            .unwrap_or_else(|error| panic!("setup: {error}"));
        Self { root, allowed, hop }
    }

    fn server(&self) -> Server {
        Server::new(std::slice::from_ref(&self.allowed), "paths")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn answered(server: &mut Server, tool: &str, arguments: Value) -> Value {
    server
        .call(tool, Some(&arguments), None, AT)
        .unwrap_or_else(|refusal| panic!("{tool} {arguments}: {refusal:?}"))
}

/// The code `tool` is refused with, which must come within 2 s: a path
/// followed to another computer would wait far longer.
fn refused_at_once(server: &mut Server, tool: &str, arguments: Value) -> String {
    let started = Instant::now();
    let answer = server.call(tool, Some(&arguments), None, AT);
    let took = started.elapsed();
    assert!(
        took < Duration::from_secs(2),
        "{tool} {arguments}: followed, {took:?}"
    );
    match answer {
        Ok(answer) => panic!("{tool} {arguments}: answered {answer}"),
        Err(refusal) => refusal.code,
    }
}

/// A finding filed on the case open, so its review has a change not saved
/// and `save` writes it.
fn file_a_finding(server: &mut Server) {
    let packet = answered(server, "review_packet", json!({ "node": "G3" }));
    let pass = &packet["packet"]["passes"][0];
    answered(
        server,
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guideline": pass["guideline_ids"][0],
            "problem": "Vague."
        }),
    );
}

/// A link at `link` to the file `target`. Making one needs a right Windows
/// gives only some users: false without it.
fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(target, link).is_ok();
    tried(linked, "a link")
}

/// A link at `link` to the folder `target`: on Windows a junction, which
/// needs no right.
fn link_folder(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|made| made.status.success());
    tried(linked, "a link")
}

/// A link that stays inside the allowed folder is followed on every path,
/// as before #1123: a case opened through a folder linked (a junction on
/// Windows) and through a file linked, listed by `cases`, its report read
/// and written where the folder resolves, by `save_review` and by `save`.
#[test]
fn a_link_that_stays_inside_is_followed_on_every_path() {
    let scratch = Scratch::new("inside");
    let brake = scratch.allowed.join("brake");
    if !link_folder(&brake, &scratch.allowed.join("alias")) {
        return;
    }
    let mut server = scratch.server();
    let cases = answered(&mut server, "cases", json!({}));
    assert!(
        cases["cases"].to_string().contains("alias"),
        "a case through a link inside is listed: {cases}"
    );
    let opened = answered(
        &mut server,
        "open_case",
        json!({ "path": "alias/prechecks.sacm.xmi" }),
    );
    assert_eq!(opened["review"], Value::Null);
    let saved = answered(&mut server, "save_review", json!({}));
    assert_eq!(saved["report"], REPORT);
    assert!(brake.join(REPORT).is_file());
    // Read back when the case opens again, through the link.
    let opened = answered(
        &mut server,
        "open_case",
        json!({ "path": "alias/prechecks.sacm.xmi", "discard_review": true }),
    );
    assert_eq!(opened["review"], REPORT);
    file_a_finding(&mut server);
    let saved = answered(&mut server, "save", json!({}));
    assert_eq!(saved["review"], REPORT, "{saved}");
    // On Windows, a folder linked by a path from the root with no drive,
    // which is the link's own drive.
    #[cfg(windows)]
    {
        let text = brake.to_string_lossy().into_owned();
        if let Some(rooted) = text
            .get(2..)
            .filter(|_| text.as_bytes().get(1) == Some(&b':'))
            && tried(
                std::os::windows::fs::symlink_dir(rooted, scratch.allowed.join("rooted")).is_ok(),
                "a link",
            )
        {
            let opened = answered(
                &mut server,
                "open_case",
                json!({ "path": "rooted/prechecks.sacm.xmi", "discard_review": true }),
            );
            assert_eq!(opened["review"], REPORT, "{opened}");
        }
    }
    // A file linked inside, relatively: its report goes beside the link.
    if link_file(
        &Path::new("brake").join(CASE),
        &scratch.allowed.join("linked.sacm.xmi"),
    ) {
        answered(
            &mut server,
            "open_case",
            json!({ "path": "linked.sacm.xmi", "discard_review": true }),
        );
        let saved = answered(&mut server, "save_review", json!({}));
        assert_eq!(saved["report"], "linked.review.json");
        assert!(scratch.allowed.join("linked.review.json").is_file());
    }
}

/// What an entry is comes from its folder's list (#1736), and for a link
/// from what it leads to: a folder named as a case is searched and not
/// listed, one linked too, and a case linked is listed and not searched.
#[test]
fn cases_tells_a_folder_from_a_case_whatever_its_name() {
    let scratch = Scratch::new("named");
    let folder = scratch.allowed.join("old.sacm");
    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
    let case = scratch.allowed.join("brake").join(CASE);
    std::fs::copy(&case, folder.join("in.sacm")).unwrap_or_else(|error| panic!("setup: {error}"));
    let linked = link_folder(&folder, &scratch.allowed.join("link.sacm"));
    let file = link_file(&case, &scratch.allowed.join("one.sacm"));
    let mut server = scratch.server();
    let cases = answered(&mut server, "cases", json!({}));
    let listed: Vec<String> = cases["cases"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|path| path.replace('\\', "/"))
        .collect();
    let has = |end: &str| listed.iter().any(|path| path.ends_with(end));
    assert!(has("/old.sacm/in.sacm"), "{listed:?}");
    assert!(!has("/old.sacm"), "{listed:?}");
    assert_eq!(has("/link.sacm/in.sacm"), linked, "{listed:?}");
    assert!(!has("/link.sacm"), "{listed:?}");
    assert_eq!(has("/one.sacm"), file, "{listed:?}");
}

/// A link out of the allowed folder, to `hop` beside it, is refused on
/// every path, as before #1123: a case opened through a folder linked out,
/// and the report written when the case's folder is made such a link since
/// the case opened, writing nothing there.
#[test]
fn a_link_out_is_refused_on_every_path() {
    let scratch = Scratch::new("out");
    let brake = scratch.allowed.join("brake");
    std::fs::copy(brake.join(CASE), scratch.hop.join(CASE))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    if !link_folder(&scratch.hop, &scratch.allowed.join("out")) {
        return;
    }
    let mut server = scratch.server();
    assert_eq!(
        refused_at_once(
            &mut server,
            "open_case",
            json!({ "path": "out/prechecks.sacm.xmi" })
        ),
        "AF-MCP-002"
    );
    answered(
        &mut server,
        "open_case",
        json!({ "path": "brake/prechecks.sacm.xmi" }),
    );
    std::fs::rename(&brake, scratch.allowed.join("moved"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(link_folder(&scratch.hop, &brake));
    assert_eq!(
        refused_at_once(&mut server, "save_review", json!({})),
        "AF-MCP-002"
    );
    assert!(!scratch.hop.join(REPORT).exists());
}

/// A link inside to a file outside is refused alike whether or not that
/// file is there, so nothing is said of what lies outside (MF3); a path
/// inside an allowed folder in a folder not there is a case not there.
/// Missing or outside is told by the nearest folder there on the path's
/// way, links followed, as `cited_file` and the files a case cites tell it.
#[test]
fn a_link_out_is_refused_alike_whether_or_not_its_target_is_there() {
    let scratch = Scratch::new("dangling");
    std::fs::copy(
        scratch.allowed.join("brake").join(CASE),
        scratch.hop.join("present.sacm.xmi"),
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let mut server = scratch.server();
    if link_file(
        &scratch.hop.join("present.sacm.xmi"),
        &scratch.allowed.join("present.sacm.xmi"),
    ) && link_file(
        &scratch.hop.join("absent.sacm.xmi"),
        &scratch.allowed.join("absent.sacm.xmi"),
    ) {
        for path in ["present.sacm.xmi", "absent.sacm.xmi"] {
            assert_eq!(
                refused_at_once(&mut server, "open_case", json!({ "path": path })),
                "AF-MCP-002",
                "{path}"
            );
        }
    }
    assert_eq!(
        refused_at_once(
            &mut server,
            "open_case",
            json!({ "path": "brake/gone/x.sacm.xmi" })
        ),
        "AF-MCP-003",
        "in a folder not there, inside"
    );
}

/// A share on another computer, `\\192.0.2.<host>\share`: 192.0.2.0/24
/// is kept for documentation, so no host answers there and a path followed
/// to it waits for its connection to time out. Each link a test makes is to
/// a host of its own: the system remembers a host that did not answer for
/// a while, and a second look at the same one would fail at once, followed
/// or not.
#[cfg(windows)]
fn share(host: u8) -> PathBuf {
    PathBuf::from(format!(r"\\192.0.2.{host}\share"))
}

/// A junction at `link` to `onward`, then `onward` made a link to `target`
/// (to a folder, or to a file when `file`): a junction to a link, made so
/// that nothing follows the link while it is made (`mklink /J` looks at
/// its target, which would connect to the share).
#[cfg(windows)]
fn junction_to_link(link: &Path, onward: &Path, target: &Path, file: bool) -> bool {
    use std::os::windows::fs::{symlink_dir, symlink_file};
    let made = std::fs::create_dir_all(onward).is_ok()
        && link_folder(onward, link)
        && std::fs::remove_dir(onward).is_ok()
        && if file {
            symlink_file(target, onward)
        } else {
            symlink_dir(target, onward)
        }
        .is_ok();
    tried(made, "a junction to a link")
}

/// What is wrong with `tool`'s answer, if anything: it must be refused with
/// AF-MCP-002 within 2 s. Said, not asserted, so each way a test makes is
/// told apart.
#[cfg(windows)]
fn not_refused_at_once(server: &mut Server, tool: &str, arguments: &Value) -> Option<String> {
    let started = Instant::now();
    let answer = server.call(tool, Some(arguments), None, AT);
    let took = started.elapsed();
    match answer {
        _ if took >= Duration::from_secs(2) => {
            Some(format!("{tool} {arguments}: followed, {took:?}"))
        }
        Err(refusal) if refusal.code == "AF-MCP-002" => None,
        Err(refusal) => Some(format!("{tool} {arguments}: {refusal:?}")),
        Ok(answer) => Some(format!("{tool} {arguments}: answered {answer}")),
    }
}

/// Each path `listed` names under `folder`, relative to it: what a listing
/// holds, apart from the folder's own path.
#[cfg(windows)]
fn under(listed: &Value, folder: &Path) -> Vec<String> {
    fn strings<'a>(value: &'a Value, all: &mut Vec<&'a str>) {
        match value {
            Value::String(text) => all.push(text),
            Value::Array(items) => items.iter().for_each(|item| strings(item, all)),
            Value::Object(fields) => fields.values().for_each(|field| strings(field, all)),
            _ => {}
        }
    }
    let resolved = std::fs::canonicalize(folder).unwrap_or_else(|error| panic!("{error}"));
    let resolved = resolved.to_string_lossy();
    let shown = resolved.strip_prefix(r"\\?\").unwrap_or(&resolved);
    let mut all = Vec::new();
    strings(listed, &mut all);
    all.into_iter()
        .filter(|text| {
            text.get(..shown.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(shown))
        })
        .map(|text| {
            text[shown.len()..]
                .trim_start_matches(['/', '\\'])
                .to_owned()
        })
        .collect()
}

/// Each way a test made, and what was wrong with it, if anything: none may
/// be wrong, and `tried` says of one not made.
#[cfg(windows)]
fn all_refused_at_once(ways: &[(&str, Option<String>)]) {
    let wrong: Vec<String> = ways
        .iter()
        .filter_map(|(way, wrong)| wrong.as_ref().map(|wrong| format!("{way}: {wrong}")))
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `open_case` and the listings: a case file linked to a share, a folder
/// linked to one, a junction to a link to one, and a junction to a folder
/// outside that holds a link to one. Each is refused, and `cases` and
/// `patterns` list none of them, within 2 s.
#[cfg(windows)]
#[test]
fn open_case_refuses_a_link_to_another_computer_before_following_it() {
    use std::os::windows::fs::{symlink_dir, symlink_file};
    if !real_links::made_here("open_case_refuses_a_link_to_another_computer_before_following_it") {
        return;
    }
    let scratch = Scratch::new("open");
    let mut paths = Vec::new();
    if tried(
        symlink_file(
            share(11).join(CASE),
            scratch.allowed.join("remote.sacm.xmi"),
        )
        .is_ok(),
        "a link",
    ) {
        paths.push(("a file link", "remote.sacm.xmi"));
    }
    if tried(
        symlink_dir(share(12), scratch.allowed.join("share")).is_ok(),
        "a link",
    ) {
        paths.push(("a folder link", "share/prechecks.sacm.xmi"));
    }
    if junction_to_link(
        &scratch.allowed.join("onward"),
        &scratch.root.join("onward"),
        &share(13),
        false,
    ) {
        paths.push(("a junction to a link", "onward/prechecks.sacm.xmi"));
    }
    if tried(
        symlink_dir(share(14), scratch.hop.join("share")).is_ok(),
        "a link",
    ) && link_folder(&scratch.hop, &scratch.allowed.join("hop"))
    {
        paths.push((
            "a junction to a folder holding a link",
            "hop/share/prechecks.sacm.xmi",
        ));
    }
    let mut server = scratch.server();
    let mut ways: Vec<(&str, Option<String>)> = paths
        .iter()
        .map(|(way, path)| {
            (
                *way,
                not_refused_at_once(&mut server, "open_case", &json!({ "path": path })),
            )
        })
        .collect();
    if !paths.is_empty() {
        for tool in ["cases", "patterns"] {
            let started = Instant::now();
            let listed = answered(&mut server, tool, json!({}));
            let took = started.elapsed();
            let entries = under(&listed, &scratch.allowed);
            let first = |entry: &String| {
                entry
                    .split(['/', '\\'])
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            };
            let wrong = if took >= Duration::from_secs(2) {
                Some(format!("followed, {took:?}"))
            } else if entries.iter().any(|entry| {
                ["remote.sacm.xmi", "share", "onward", "hop"].contains(&first(entry).as_str())
            }) {
                Some(format!("listed: {entries:?}"))
            } else if tool == "cases" && !entries.iter().any(|entry| first(entry) == "brake") {
                // The case inside is listed: the check above looked at a
                // listing that holds something.
                Some(format!("the case inside not listed: {listed}"))
            } else {
                None
            };
            ways.push((tool, wrong));
        }
    }
    all_refused_at_once(&ways);
}

/// The report beside the case, read when it opens: a link to a report on a
/// share, and a junction to a link to one, refuse the case within 2 s.
/// What is at the report's name was already looked at, not followed,
/// before #1123; its folder is the case's, which `open_case` resolved.
#[cfg(windows)]
#[test]
fn the_report_read_refuses_a_link_to_another_computer_before_following_it() {
    use std::os::windows::fs::symlink_file;
    if !real_links::made_here(
        "the_report_read_refuses_a_link_to_another_computer_before_following_it",
    ) {
        return;
    }
    let scratch = Scratch::new("report-read");
    let report = scratch.allowed.join("brake").join(REPORT);
    let open = json!({ "path": "brake/prechecks.sacm.xmi" });
    let mut server = scratch.server();
    let mut ways = Vec::new();
    if tried(
        symlink_file(share(21).join(REPORT), &report).is_ok(),
        "a link",
    ) {
        ways.push((
            "a link",
            not_refused_at_once(&mut server, "open_case", &open),
        ));
        let _ = std::fs::remove_file(&report);
    }
    if junction_to_link(
        &report,
        &scratch.hop.join("remote.review.json"),
        &share(22).join(REPORT),
        true,
    ) {
        ways.push((
            "a junction to a link",
            not_refused_at_once(&mut server, "open_case", &open),
        ));
    }
    all_refused_at_once(&ways);
}

/// The report written: the case's folder, made since the case opened a
/// link to a share, or a junction to a link to one, refuses `tool`
/// (`save_review`, or `save` with a finding not saved) within 2 s, writing
/// nothing. `hosts` are the shares' hosts, one for each way.
#[cfg(windows)]
fn a_save_refuses_a_folder_linked_to_another_computer(tool: &str, hosts: [u8; 2]) {
    use std::os::windows::fs::symlink_dir;
    if !real_links::made_here(&format!(
        "{tool}_refuses_a_folder_linked_to_another_computer_before_following_it"
    )) {
        return;
    }
    let scratch = Scratch::new(tool);
    let brake = scratch.allowed.join("brake");
    let moved = scratch.allowed.join("moved");
    let mut server = scratch.server();
    answered(
        &mut server,
        "open_case",
        json!({ "path": "brake/prechecks.sacm.xmi" }),
    );
    if tool == "save" {
        file_a_finding(&mut server);
    }
    std::fs::rename(&brake, &moved).unwrap_or_else(|error| panic!("{error}"));
    let mut ways = Vec::new();
    if tried(symlink_dir(share(hosts[0]), &brake).is_ok(), "a link") {
        ways.push(("a link", not_refused_at_once(&mut server, tool, &json!({}))));
        let _ = std::fs::remove_dir(&brake);
    }
    if junction_to_link(&brake, &scratch.hop.join("share"), &share(hosts[1]), false) {
        ways.push((
            "a junction to a link",
            not_refused_at_once(&mut server, tool, &json!({})),
        ));
    }
    all_refused_at_once(&ways);
    assert!(!moved.join(REPORT).exists());
}

#[cfg(windows)]
#[test]
fn save_review_refuses_a_folder_linked_to_another_computer_before_following_it() {
    a_save_refuses_a_folder_linked_to_another_computer("save_review", [31, 32]);
}

#[cfg(windows)]
#[test]
fn save_refuses_a_folder_linked_to_another_computer_before_following_it() {
    a_save_refuses_a_folder_linked_to_another_computer("save", [41, 42]);
}
