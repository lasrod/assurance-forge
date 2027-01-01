//! `find` as an agent asks it (FN16 of `docs/architecture/find.md`): the
//! interface's search, in pages, saying what it did not look through.

use af_agent::{Answer, FileFinding, FindAnswer, FindRequest, PacketRequest, Refusal, Request};
use af_api::contract::{
    FindFilters, FindProblem, FindProblems, OpenResult, ProblemSeverity, TextField,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn opened(name: &str) -> Core {
    let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup: {name}"
    );
    core
}

fn braking() -> Core {
    opened("demo/braking/braking.sacm")
}

fn asked(text: &str) -> FindRequest {
    FindRequest {
        text: (!text.is_empty()).then(|| text.to_owned()),
        ..FindRequest::default()
    }
}

fn one(word: &str) -> Option<Vec<String>> {
    Some(vec![word.to_owned()])
}

fn ask(core: &mut Core, asked: FindRequest) -> Result<FindAnswer, Refusal> {
    match core.answer(Request::Find(asked), context()) {
        Ok(Answer::Find(answer)) => Ok(answer),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err(refusal),
    }
}

fn find(core: &mut Core, asked: FindRequest) -> FindAnswer {
    ask(core, asked).unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

fn refused(core: &mut Core, asked: FindRequest) -> (String, Vec<String>) {
    match ask(core, asked) {
        Ok(answer) => panic!("answered: {answer:?}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

#[test]
fn an_agent_finds_what_the_interface_finds_in_the_same_order() {
    let mut core = braking();
    for typed in ["sensor failure", "FR-118", "G9", "センサ", "FMEA"] {
        let shown = core
            .find(typed, 200, &FindFilters::default(), None)
            .unwrap_or_else(|| panic!("open"));
        let ids: Vec<&str> = shown
            .groups
            .iter()
            .flat_map(|group| &group.hits)
            .map(|hit| hit.id.as_str())
            .collect();
        let mut request = asked(typed);
        request.limit = Some(200);
        let found = find(&mut core, request);
        let rows: Vec<&str> = found.rows.iter().map(|row| row.id.as_str()).collect();
        assert!(!rows.is_empty(), "{typed}");
        assert_eq!(rows, ids, "{typed}");
        assert_eq!(found.total as usize, rows.len(), "{typed}");
        assert_eq!(found.next, None, "{typed}");
    }
}

#[test]
fn a_row_says_why_it_is_there() {
    let mut core = braking();
    let found = find(&mut core, asked("sensor failure"));
    let first = &found.rows[0];
    assert_eq!(
        (first.identifier.as_str(), first.group.as_str()),
        ("C3", "someWords")
    );
    assert_eq!(first.kind, "context");
    assert_eq!(first.lacks, ["failure"]);
    assert!(!first.under.is_empty());
    let text = first.text.as_ref().unwrap_or_else(|| panic!("{first:?}"));
    assert!(text.text.to_lowercase().contains("sensor"), "{text:?}");

    let cites = find(&mut core, asked("FR-118"));
    assert_eq!(cites.rows[0].group, "cites");
    assert_eq!(cites.rows[0].kind, "solution");
}

#[test]
fn nothing_found_says_what_was_not_looked_through() {
    let mut core = braking();
    let found = find(&mut core, asked("cybersecurity"));
    assert_eq!((found.total, found.rows.len()), (0, 0));
    assert_eq!(found.nowhere, ["cybersecurity"]);
    let elements = found.looked.iter().find(|count| count.name == "elements");
    assert_eq!(elements.map(|count| count.count), Some(55));
    for what in [
        "linkedContents",
        "uncited",
        "assessments",
        "problems",
        "notDrawn",
    ] {
        assert!(found.not_searched.iter().any(|it| it == what), "{what}");
    }
}

/// The interface hands its problem list in, in the user's language: an agent
/// reads problems with `problems`, by code, and is not given that list.
#[test]
fn the_interfaces_problem_list_is_not_an_agents() {
    let mut core = braking();
    core.find_in_problems(FindProblems {
        revision: core.revision(),
        problems: vec![FindProblem {
            place: 0,
            code: "AF-TEST-001".to_owned(),
            severity: ProblemSeverity::Warning,
            text: "Zeppelin".to_owned(),
            elements: Vec::new(),
        }],
    });
    let shown = |core: &Core| {
        core.find("zeppelin", 5, &FindFilters::default(), None)
            .map_or(0, |found| found.groups.len())
    };
    assert_eq!(shown(&core), 1);
    let found = find(&mut core, asked("zeppelin"));
    assert_eq!(found.total, 0);
    assert!(found.not_searched.iter().any(|it| it == "problems"));
    assert!(found.looked.iter().all(|count| count.name != "problems"));
    assert_eq!(shown(&core), 1, "the interface's own search keeps it");
}

#[test]
fn pages_give_every_row_once_across_the_groups() {
    let mut core = braking();
    let mut request = asked("failure analysis");
    request.limit = Some(200);
    let whole = find(&mut core, request.clone());
    assert!(whole.rows.len() > 7, "setup: {}", whole.rows.len());
    // A page has the end of one group and the start of the next.
    let first = whole.groups[0].count;
    assert!(
        whole.groups.len() > 1 && !first.is_multiple_of(3),
        "setup: {whole:?}"
    );

    request.limit = Some(3);
    let mut rows = Vec::new();
    loop {
        let page = find(&mut core, request.clone());
        // Full, over the end of a group too, but for the last.
        assert_eq!(page.rows.len(), 3.min(whole.rows.len() - rows.len()));
        assert_eq!(page.total, whole.total);
        rows.extend(page.rows);
        request.cursor = page.next;
        if request.cursor.is_none() {
            break;
        }
    }
    assert_eq!(rows, whole.rows);
}

#[test]
fn a_cursor_is_of_its_search_and_of_the_case_and_the_review_then() {
    let mut core = braking();
    let mut request = asked("sensor failure");
    request.limit = Some(2);
    request.cursor = find(&mut core, request.clone()).next;
    assert!(request.cursor.is_some(), "setup");
    // The page may be another size.
    request.limit = Some(4);
    assert_eq!(find(&mut core, request.clone()).rows.len(), 4);

    let mut other = request.clone();
    other.text = Some("braking".to_owned());
    assert_eq!(refused(&mut core, other).0, "AF-MCP-012");
    let mut other = request.clone();
    other.kind = one("goal");
    assert_eq!(refused(&mut core, other).0, "AF-MCP-012");

    let id = find(&mut core, asked("G9")).rows[0].id.clone();
    core.set_text(&id, TextField::Statement, "Sensor.");
    assert_eq!(refused(&mut core, request.clone()).0, "AF-MCP-012");
    request.cursor = None;
    request.limit = Some(2);
    request.cursor = find(&mut core, request.clone()).next;
    core.file_finding(&id, &["CL.1".to_owned()], "Sensor?", None, None, 1.0);
    assert_eq!(refused(&mut core, request).0, "AF-MCP-012");
}

#[test]
fn filters_alone_list_what_they_allow_and_with_words_say_what_they_leave_out() {
    let mut core = braking();
    let mut request = asked("");
    request.kind = one("solution");
    let found = find(&mut core, request);
    assert!(found.total > 0);
    assert!(
        found
            .rows
            .iter()
            .all(|row| row.kind == "solution" && row.group == "filtered")
    );
    assert!(found.without_filters.is_empty());

    let mut request = asked("sensor");
    request.kind = one("justification");
    let found = find(&mut core, request);
    let many = |counts: &[af_agent::FoundCount]| counts.iter().map(|it| it.count).sum::<u32>();
    assert!(many(&found.without_filters) > found.total, "{found:?}");
    assert!(
        find(&mut core, asked("sensor")).without_filters.is_empty(),
        "without filters there is nothing to say"
    );
}

type List = fn(&mut FindRequest) -> &mut Option<Vec<String>>;

const LISTS: [(&str, List); 5] = [
    ("kind", |asked| &mut asked.kind),
    ("state", |asked| &mut asked.state),
    ("module", |asked| &mut asked.module),
    ("language", |asked| &mut asked.language),
    ("under", |asked| &mut asked.under),
];

/// An agent does not see the marks on the diagram.
#[test]
fn a_row_says_what_the_case_has_its_element_as() {
    let mut core = braking();
    let open = find(&mut core, asked("G9"));
    assert_eq!(open.rows[0].states, ["undeveloped"], "{:?}", open.rows[0]);
    assert_eq!(open.rows[0].standing, None);
    let held = find(&mut core, asked("G2"));
    assert!(held.rows[0].states.is_empty(), "{:?}", held.rows[0]);
    let mut request = asked("");
    request.state = Some(vec!["undeveloped".to_owned(), "defeated".to_owned()]);
    let either = find(&mut core, request);
    assert!(either.rows.iter().all(|row| !row.states.is_empty()));
    let defeated = |row: &&af_agent::FindRow| row.standing.as_deref() == Some("defeated");
    let gone = either.rows.iter().find(defeated);
    assert_eq!(
        gone.map(|row| row.states.clone()),
        Some(vec!["defeated".to_owned()])
    );
}

#[test]
fn a_module_and_what_stands_under_an_element_hold_their_own_alone() {
    let mut core = braking();
    let all = find(&mut core, asked("failure"));
    let mut request = asked("failure");
    request.module = one("pkg_fmea");
    let held = find(&mut core, request);
    assert!(held.total > 0 && held.total < all.total);
    let is_held =
        |row: &af_agent::FindRow| row.module.as_ref().is_some_and(|it| it.id == "pkg_fmea");
    assert!(held.rows.iter().all(is_held), "{:?}", held.rows);
    let mut request = asked("failure");
    request.under = one("G5");
    let under = find(&mut core, request);
    let ids: Vec<&str> = under.rows.iter().map(|row| row.id.as_str()).collect();
    assert!(ids.contains(&"Sn3") && !ids.contains(&"G2"), "{ids:?}");
}

#[test]
fn a_text_cut_says_so() {
    let mut core = braking();
    let found = find(&mut core, asked("failure"));
    let cut = |id: &str| {
        let row = found.rows.iter().find(|row| row.id == id);
        row.and_then(|row| row.text.as_ref()).map(|text| text.cut)
    };
    assert_eq!((cut("G2"), cut("A1")), (Some(true), Some(false)));
}

/// The words are looked for in the texts of the languages given alone.
#[test]
fn a_language_leaves_out_what_only_another_has() {
    let mut core = braking();
    for (word, has, lacks) in [("センサ", "ja-JP", "en"), ("sensor", "en", "ja")] {
        let mut request = asked(word);
        request.language = one(has);
        assert!(find(&mut core, request).total > 0, "{word} in {has}");
        let mut request = asked(word);
        request.language = one(lacks);
        let found = find(&mut core, request);
        assert_eq!(found.total, 0, "{word} in {lacks}: {found:?}");
        assert!(!found.without_filters.is_empty(), "{word}");
    }
}

/// A value the case does not have would allow nothing, which reads as
/// nothing there (#592).
#[test]
fn what_would_read_as_nothing_there_is_refused() {
    let mut core = braking();
    let argument = |name: &str, value: &[&str]| {
        let mut arguments = vec![name.to_owned()];
        arguments.extend(value.iter().map(|it| (*it).to_owned()));
        ("AF-MCP-011".to_owned(), arguments)
    };
    assert_eq!(refused(&mut core, asked("")), argument("text", &[]));
    assert_eq!(refused(&mut core, asked("  ")), argument("text", &[]));
    let long = "a".repeat(301);
    assert_eq!(refused(&mut core, asked(&long)), argument("text", &[]));
    for word in ["problem", "Goal", "contract"] {
        let mut request = asked("sensor");
        request.kind = one(word);
        assert_eq!(refused(&mut core, request), argument("kind", &[word]));
    }
    let mut request = asked("sensor");
    request.state = one("done");
    assert_eq!(refused(&mut core, request), argument("state", &["done"]));
    let mut request = asked("sensor");
    request.module = one("nope");
    assert_eq!(refused(&mut core, request), argument("module", &["nope"]));
    let mut request = asked("sensor");
    request.under = one("nope");
    assert_eq!(refused(&mut core, request), argument("under", &["nope"]));
    let mut request = asked("sensor");
    request.language = one("de");
    assert_eq!(refused(&mut core, request), argument("language", &["de"]));
    // Not a tag of the case's: with it, nothing would be looked in.
    let mut request = asked("センサ");
    request.language = one("ja_JP");
    assert_eq!(
        refused(&mut core, request),
        argument("language", &["ja_JP"])
    );
    // An element is no module, and is there to look under.
    let mut request = asked("sensor");
    (request.module, request.under) = (one("G2"), one("G2"));
    assert_eq!(refused(&mut core, request), argument("module", &["G2"]));
    // No word in it, with a filter too.
    for text in ["", " ", "\"\"", "\u{200b}"] {
        let mut request = asked("");
        request.text = Some(text.to_owned());
        assert_eq!(refused(&mut core, request.clone()), argument("text", &[]));
        request.kind = one("goal");
        assert_eq!(refused(&mut core, request), argument("text", &[]));
    }
    // With nothing in it, a filter is not one left out.
    for (name, set) in LISTS {
        let mut request = asked("sensor");
        *set(&mut request) = Some(Vec::new());
        assert_eq!(refused(&mut core, request), argument(name, &[]));
    }
    let mut request = asked("sensor");
    request.limit = Some(201);
    assert_eq!(refused(&mut core, request), argument("limit", &["201"]));

    let mut none = Core::without_fonts(Style::default(), "en");
    assert_eq!(refused(&mut none, asked("sensor")).0, "AF-MCP-001");
}

#[test]
fn a_finding_is_found_by_the_id_review_gives_it() {
    let mut core = opened("sacm/prechecks.sacm.xmi");
    let packet = core.answer(
        Request::ReviewPacket(PacketRequest {
            node: "G2".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
        context(),
    );
    let Ok(Answer::Packet(packet)) = packet else {
        panic!("setup: {packet:?}");
    };
    let pass = &packet.packet["passes"][0];
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_owned();
    let filed = core.answer(
        Request::FileFinding(FileFinding {
            packet: packet.packet_ref.clone(),
            pass: Some(text(&pass["id"])),
            guideline: text(&pass["guideline_ids"][0]),
            problem: "Zeppelin is vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
        context(),
    );
    let Ok(Answer::Filed(filed)) = filed else {
        panic!("setup: {filed:?}");
    };
    let found = find(&mut core, asked("zeppelin"));
    assert_eq!(found.rows.len(), 1);
    let row = &found.rows[0];
    assert_eq!(row.kind, "finding");
    assert_eq!(Some(&row.id), filed.finding.as_ref());
    assert_eq!(row.standing.as_deref(), Some("open"));
    assert_eq!(row.on[0].id, "G2");
    let by_id = find(&mut core, asked(&row.id));
    assert_eq!(
        (&by_id.rows[0].id, by_id.rows[0].group.as_str()),
        (&row.id, "identifier")
    );
}
