//! What earlier releases wrote is read by this one with its meaning kept
//! (#1497; `docs/testing/compatibility.md`). `testdata/releases/<version>/`
//! holds files that release's own code wrote, and beside each the lines it
//! told of them: they are never written again.

#[path = "../examples/common/kept.rs"]
mod kept;

use af_api::Core;
use af_api::contract::{EditResult, OpenResult, ReviewOpened, ReviewWrite, WriteResult};
use af_layout::Style;
use std::path::{Path, PathBuf};

fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()))
}

/// Each release kept, by its version.
fn releases() -> Vec<(String, PathBuf)> {
    let mut found: Vec<_> = std::fs::read_dir(testdata().join("releases"))
        .unwrap_or_else(|error| panic!("setup: {error}"))
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| name != "cpp")
        .collect();
    found.sort();
    found
}

fn same(what: &str, now: &[String], file: &Path) {
    let then = String::from_utf8_lossy(&read(file)).into_owned();
    let then: Vec<_> = then.lines().collect();
    for (line, (then, now)) in then.iter().zip(now).enumerate() {
        assert_eq!(then, now, "{what}, line {} of what it meant", line + 1);
    }
    assert_eq!(then.len(), now.len(), "{what}: lines");
}

fn opened(what: &str, bytes: &[u8]) -> Core {
    kept::opened(bytes).unwrap_or_else(|error| panic!("{what}: {error}"))
}

fn lines(what: &str, core: &mut Core) -> Vec<String> {
    kept::written(core)
        .and_then(|xmi| kept::case_lines(xmi.as_bytes()))
        .unwrap_or_else(|error| panic!("{what}: {error}"))
}

/// The cases of `folder`: every `.sacm.xmi`.
fn cases(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("setup: {error}"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".sacm.xmi"))
        .collect();
    found.sort();
    found
}

fn beside(case: &Path, end: &str) -> PathBuf {
    PathBuf::from(case.to_string_lossy().replace(".sacm.xmi", end))
}

/// Every element of `xml` in order, with its name, attributes and own text,
/// whatever its layout.
fn parts(xml: &str) -> Vec<String> {
    let read = roxmltree::Document::parse(xml).unwrap_or_else(|error| panic!("setup: {error}"));
    read.descendants()
        .filter(roxmltree::Node::is_element)
        .map(|node| {
            let mut attributes: Vec<_> = node
                .attributes()
                .map(|each| format!("{:?} {}={:?}", each.namespace(), each.name(), each.value()))
                .collect();
            attributes.sort();
            let text = node.text().map(str::trim).unwrap_or_default();
            format!("{:?} {attributes:?} {text:?}", node.tag_name())
        })
        .collect()
}

#[test]
fn a_case_a_release_wrote_means_the_same_opened_and_saved_again() {
    for (version, folder) in releases() {
        let cases = cases(&folder);
        assert!(cases.len() >= 9, "{version}: {} cases", cases.len());
        for case in cases {
            let what = format!("{version}, {}", case.display());
            let expected = beside(&case, ".expected.txt");
            let bytes = read(&case);
            let as_read =
                kept::case_lines(&bytes).unwrap_or_else(|error| panic!("{what}: {error}"));
            same(&what, &as_read, &expected);

            let mut core = opened(&what, &bytes);
            assert!(!core.history().modified, "{what}: nothing to save");
            let saved = kept::written(&mut core).unwrap_or_else(|error| panic!("{what}: {error}"));
            same(
                &what,
                &lines(&what, &mut opened(&what, saved.as_bytes())),
                &expected,
            );
            // Nor is anything lost that the lines do not tell: neither as it
            // is read, which the file's own XML shows, nor as it is saved.
            assert_eq!(
                parts(&String::from_utf8_lossy(&bytes)),
                parts(&saved),
                "{what}: not all of it is written back"
            );
            let document = |bytes: &[u8]| {
                sacm::xmi::read(bytes, &sacm::xmi::ReadOptions::default())
                    .unwrap_or_else(|error| panic!("{what}: {error:?}"))
                    .document()
                    .clone()
            };
            let differ =
                sacm::compare::semantic_compare(&document(&bytes), &document(saved.as_bytes()));
            assert!(differ.is_empty(), "{what}: {differ:?}");
        }
    }
}

#[test]
fn a_review_report_a_release_wrote_is_read_with_all_it_held() {
    for (version, folder) in releases() {
        let mut core = opened(&version, &read(&folder.join("reviewed.sacm.xmi")));
        let read_back = core.open_review(&read(&folder.join("reviewed.review.json")), kept::AT);
        assert!(
            matches!(read_back, ReviewOpened::Opened { .. }),
            "{version}: {read_back:?}"
        );
        same(
            &version,
            &kept::review_lines(&core),
            &folder.join("reviewed.review.expected.txt"),
        );
    }
}

#[test]
fn a_recovery_copy_a_release_kept_is_restored() {
    for (version, folder) in releases() {
        let mut core = opened(&version, &read(&folder.join("reviewed.sacm.xmi")));
        let restored = core.restore(&read(&folder.join("reviewed.recovery.txt")));
        assert!(
            matches!(restored, EditResult::Applied { .. }),
            "{version}: {restored:?}"
        );
        assert!(core.history().modified, "{version}: restored is not saved");
        same(
            &version,
            &lines(&version, &mut core),
            &folder.join("reviewed.recovery.expected.txt"),
        );
        same(
            &version,
            &kept::review_lines(&core),
            &folder.join("reviewed.recovery.review.expected.txt"),
        );
    }
}

/// The releases before 0.11.0, which wrote no review of these kinds.
const WITHOUT_ANSWERS: [&str; 6] = ["0.5.0", "0.6.0", "0.7.0", "0.8.0", "0.9.0", "0.10.0"];

/// An agent's word that a finding no longer applies, its confirmations, and
/// the findings a proposal answers (#1929), from the report and, with a
/// finding that was not saved, from the recovery copy.
#[test]
fn what_was_answered_and_confirmed_in_a_release_is_read_and_restored() {
    for (version, folder) in releases() {
        if WITHOUT_ANSWERS.contains(&version.as_str()) {
            continue;
        }
        let case = read(&folder.join("answered.sacm.xmi"));
        let mut core = opened(&version, &case);
        let read_back = core.open_review(&read(&folder.join("answered.review.json")), kept::AT);
        assert!(
            matches!(read_back, ReviewOpened::Opened { .. }),
            "{version}: {read_back:?}"
        );
        let saved = kept::answer_lines(&core);
        same(
            &version,
            &saved,
            &folder.join("answered.review.expected.txt"),
        );

        // And all of it is written again.
        let ReviewWrite::Written { json, .. } = core.write_review("answered.sacm.xmi", kept::AT)
        else {
            panic!("{version}: the report is not written");
        };
        let mut again = opened(&version, &case);
        let _ = again.open_review(json.as_bytes(), kept::AT);
        assert_eq!(kept::answer_lines(&again), saved, "{version}: saved again");

        // The case is as it was saved; the review alone is not.
        let restored = core.restore(&read(&folder.join("answered.recovery.txt")));
        assert!(
            matches!(restored, EditResult::Reviewed { .. }),
            "{version}: {restored:?}"
        );
        let restored = kept::answer_lines(&core);
        assert_ne!(saved, restored, "{version}: the finding not saved");
        same(
            &version,
            &restored,
            &folder.join("answered.recovery.review.expected.txt"),
        );
    }
}

/// A release in the changelog, from 0.5.0 on, has its files here: its pull
/// request makes them (CONTRIBUTING.md, "Releasing").
#[test]
fn every_release_since_0_5_0_has_its_files_kept() {
    let changelog = read(&testdata().join("../CHANGELOG.md"));
    let changelog = String::from_utf8_lossy(&changelog).into_owned();
    let released: Vec<_> = changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## [")?.split_once("] - "))
        .map(|(version, _)| version)
        .collect();
    let first = released
        .iter()
        .position(|version| *version == "0.5.0")
        .unwrap_or_else(|| panic!("setup: 0.5.0 is in the changelog"));
    let kept: Vec<_> = releases().into_iter().map(|(version, _)| version).collect();
    for version in &released[..=first] {
        assert!(
            kept.iter().any(|kept| kept == version),
            "{version} is released, and testdata/releases/{version}/ is not there: \
             cargo run -p af-api --example kept"
        );
    }
}

/// The maker works on this version, so the next release's files can be made.
#[test]
fn this_version_makes_files_it_reads() {
    let made = kept::made(&testdata()).unwrap_or_else(|error| panic!("{error}"));
    let of = |name: &str| {
        made.iter()
            .find(|(file, _)| file == name)
            .map(|(_, text)| text.clone())
            .unwrap_or_else(|| panic!("{name} is not made"))
    };
    let mut core = opened("reviewed", of("reviewed.sacm.xmi").as_bytes());
    let _ = core.open_review(of("reviewed.review.json").as_bytes(), kept::AT);
    assert_eq!(
        kept::text(&kept::review_lines(&core)),
        of("reviewed.review.expected.txt")
    );

    let mut core = opened("answered", of("answered.sacm.xmi").as_bytes());
    let _ = core.open_review(of("answered.review.json").as_bytes(), kept::AT);
    assert_eq!(
        kept::text(&kept::answer_lines(&core)),
        of("answered.review.expected.txt")
    );
    let _ = core.restore(of("answered.recovery.txt").as_bytes());
    assert_eq!(
        kept::text(&kept::answer_lines(&core)),
        of("answered.recovery.review.expected.txt")
    );
}

/// What is not read is refused with a code and its place, and nothing is
/// opened that a save could write over the file with.
fn refused(what: &str, bytes: &[u8], code: &str) {
    let mut core = Core::without_fonts(Style::default(), "en");
    match core.open(bytes) {
        OpenResult::Refused(refusal) => {
            assert_eq!(refusal.code, code, "{what}: {refusal:?}");
            assert!(refusal.line.is_some(), "{what}: {refusal:?}");
        }
        other => panic!("{what}: {other:?}"),
    }
    assert!(
        matches!(core.write(), WriteResult::Refused { .. }),
        "{what}: nothing is open to save"
    );
}

#[test]
fn a_file_of_the_cpp_application_is_refused_by_its_namespace() {
    refused(
        "the C++ application's dialect",
        &read(&testdata().join("releases/cpp/sample.sacm.xml")),
        "SACM-XMI-008",
    );
}
