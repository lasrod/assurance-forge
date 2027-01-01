//! How long a case file just under the read limits, of a shape made to be
//! slow, holds the core (#1681; FL2 of `docs/security/threat-model.md`).
//!
//! ```text
//! cargo run --release -p af-api --example hostile -- <shape> <size> [<file to write>]
//! cargo run --release -p af-api --example hostile -- all
//! ```
//!
//! It makes one case, opens it and makes each read the page makes on opening,
//! printing each time as it is known: a run stopped from outside shows which
//! read it was in. `unheard` is the longest the open went without asking
//! whether the user has cancelled it, which is how long a Cancel can wait.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Instant;

use af_api::contract::{ElementKind, OpenPhase};
use af_api::{Core, OpenWatch};
use af_layout::{Fonts, Style};

const SHAPES: [(&str, &str); 39] = [
    ("wide", "one goal, one line to n goals"),
    ("lines", "one goal, n lines, each to a goal of its own"),
    ("defeated", "as lines, each of them defeated"),
    ("chain", "n goals, each under the one before"),
    ("dense", "n goals, each under every one before it"),
    ("cycle", "n goals, each under every other"),
    (
        "points",
        "n lines, each with a claim point to every one of 500 goals",
    ),
    (
        "named",
        "10,000 lines of one relationship with an id of n bytes",
    ),
    (
        "leaf",
        "a context of n bytes of words, shared by 1,000 goals",
    ),
    (
        "away",
        "a goal of n bytes of words, cited by 1,000 goals of another module",
    ),
    ("module", "10,000 goals in a module whose id is of n bytes"),
    (
        "confidence",
        "a chain of 2,000 goals, and n lines with a claim point on its top",
    ),
    ("claims", "one line with n claim points"),
    (
        "promoted",
        "n goals, each citing the next in an interface of its own",
    ),
    (
        "citing",
        "n goals, each cited by one of another module joined to nothing",
    ),
    (
        "counters",
        "n goals, each challenging the challenge before it, the first of nothing",
    ),
    ("cited", "n solutions that cite one resource"),
    (
        "again",
        "one solution that cites one resource, with a name of 10,000 bytes, n times over",
    ),
    (
        "sharers",
        "n solutions that cite one resource, twenty with an identifier of 100,000 bytes",
    ),
    (
        "covering",
        "n solutions that cite one report, which covers n things",
    ),
    (
        "justified",
        "n goals argued by one strategy, which n justifications are for",
    ),
    (
        "challenged",
        "one line to a goal with an identifier of 100,000 bytes, challenged n times",
    ),
    ("balls", "a pattern of one goal, n lines with a ball"),
    ("copies", "a case with n copies of a pattern of one goal"),
    (
        "scoped",
        "a pattern in a case whose id is of n bytes, with 5,000 modules",
    ),
    ("texts", "100 goals, n bytes of words in each"),
    ("word", "one goal, one word of n bytes"),
    ("addresses", "one goal, n web addresses in its words"),
    (
        "brackets",
        "one goal, a web address with n closing brackets",
    ),
    (
        "tokens",
        "a pattern of one goal, n different tokens in its words",
    ),
    (
        "parameters",
        "a pattern of one goal with n tokens, and n parameters it does not use",
    ),
    ("files", "n goals, each citing one of a file of its own"),
    (
        "shared",
        "n goals: one has the largest identifier, the others share one",
    ),
    (
        "paired",
        "n goals: one has the largest identifier, the others share theirs in pairs",
    ),
    ("public", "a GSN Metamodel file of n public goals, imported"),
    (
        "nested",
        "n terms, each starting the next, and one long word of them",
    ),
    (
        "cut",
        "n terms, each starting the next and ending within a word",
    ),
    ("long", "a term of n bytes, and a text nearly like it"),
    (
        "full",
        "n terms as long as are looked for, and a text nearly like them",
    ),
];

/// What `all` opens: each shape small, as a file made to be slow, and large,
/// near what is read or as large as opens in some tens of seconds.
const ALL: [(&str, usize); 41] = [
    ("dense", 60),
    ("cycle", 60),
    ("word", 100_000),
    ("addresses", 15_000),
    ("brackets", 170_000),
    ("wide", 110_000),
    ("lines", 60_000),
    ("defeated", 60_000),
    ("chain", 90_000),
    ("dense", 632),
    ("cycle", 400),
    ("points", 250),
    ("named", 3_000),
    ("leaf", 60_000),
    ("away", 30_000),
    ("module", 3_000),
    ("confidence", 240),
    ("claims", 100_000),
    ("promoted", 20_000),
    ("citing", 60_000),
    ("counters", 40_000),
    ("cited", 60_000),
    ("again", 5_000),
    ("covering", 700),
    ("justified", 300),
    ("balls", 60_000),
    ("copies", 6_000),
    ("scoped", 5_000),
    ("texts", 300_000),
    ("word", 4_000_000),
    ("addresses", 1_000_000),
    ("tokens", 300_000),
    ("parameters", 60_000),
    ("files", 150_000),
    ("public", 20_000),
    ("shared", 100_000),
    ("paired", 100_000),
    ("nested", 4_000),
    ("cut", 2_500),
    ("long", 1_000_000),
    ("full", 3_000),
];

/// The longest `all` lets a file take, and a Cancel wait, in milliseconds:
/// several times what they take, for a slower computer.
const LONGEST: u128 = 120_000;
const UNHEARD: u128 = 20_000;

const FACES: [&str; 5] = [
    "IBMPlexSans-Regular.ttf",
    "IBMPlexSans-SemiBold.ttf",
    "AFTestSansJP-Regular.ttf",
    "AFTestSansJP-SemiBold.ttf",
    "IBMPlexMono-Regular.ttf",
];

fn goal(xml: &mut String, at: usize, text: &str) {
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"><name lang=\"en\" content=\"G{at}\"/><description xmi:id=\"d{at}\"><content><value lang=\"en\" content=\"{text}\"/></content></description></argumentElement>"
    );
}

fn line(xml: &mut String, at: usize, sources: impl Iterator<Item = usize>, target: usize) {
    let sources: Vec<String> = sources.map(|source| format!("c{source}")).collect();
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"{}\" target=\"c{target}\"><name content=\"I{at}\"/></argumentElement>",
        sources.join(" ")
    );
}

/// A goal that cites one of a file no other goal cites.
fn citation(xml: &mut String, at: usize) {
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\"><name content=\"G{at}\"/><citedElement href=\"file{at}.sacm#g\"/></argumentElement>"
    );
}

/// A goal whose identifier ends in `number`, or for the first, in the largest
/// there is: none above it is left to give.
fn sharing(xml: &mut String, at: usize, number: usize) {
    let number = if at == 0 { u64::MAX } else { number as u64 };
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"><name content=\"N{at}\"/><taggedValue xmi:id=\"t{at}\"><key><value content=\"assuranceForge.gsn.identifier\"/></key><content><value content=\"G{number}\"/></content></taggedValue></argumentElement>"
    );
}

/// A pattern file of one goal with `tokens` tokens in its words, declaring
/// `parameters` others.
fn pattern(tokens: usize, parameters: usize) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\" isAbstract=\"true\"><name content=\"Pattern\"/><terminologyPackage xmi:id=\"terms\"><name content=\"Parameters\"/>",
    );
    for at in 0..parameters {
        let _ = write!(
            xml,
            "<terminologyElement xmi:type=\"sacm:Term\" xmi:id=\"p{at}\" value=\"{{p{at}}}\" isAbstract=\"true\"><name content=\"p{at}\"/></terminologyElement>"
        );
    }
    xml.push_str(
        "</terminologyPackage><argumentPackage xmi:id=\"pkg\"><name content=\"Argument\"/>",
    );
    let mut text = String::new();
    for at in 0..tokens {
        let _ = write!(text, "{{t{at}}} ");
    }
    goal(&mut xml, 0, &text);
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    xml
}

/// A case of one goal, 200,000 bytes of `word` again and again, and `terms`
/// terms: an `a` after `word` no times, once, twice and so on.
fn starting(word: &str, terms: usize) -> String {
    let terms = (0..terms).map(|at| format!("{}a", word.repeat(at)));
    glossary(terms, word.repeat(200_000 / word.len()).trim_end())
}

/// A case of one goal that says `text`, and `terms`.
fn glossary(terms: impl IntoIterator<Item = String>, text: &str) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"Case\"/><terminologyPackage xmi:id=\"terms\"><name content=\"Terms\"/>",
    );
    for (at, value) in terms.into_iter().enumerate() {
        let _ = write!(
            xml,
            "<terminologyElement xmi:type=\"sacm:Term\" xmi:id=\"p{at}\" value=\"{value}\"><name content=\"p{at}\"/></terminologyElement>"
        );
    }
    xml.push_str(
        "</terminologyPackage><argumentPackage xmi:id=\"pkg\"><name content=\"Argument\"/>",
    );
    goal(&mut xml, 0, text);
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    xml
}

/// A GSN Metamodel file of `goals` public goals.
fn metamodel(goals: usize) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmi:version=\"2.0\" xmlns:xmi=\"http://www.omg.org/XMI\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:gsn_=\"http://scsc.acwg.gsn/2.0\" xmi:id=\"case\"><name content=\"Case\"/><argumentPackage xsi:type=\"gsn_:Module\" xmi:id=\"pkg\"><name content=\"Argument\"/>",
    );
    for at in 0..goals {
        let _ = write!(
            xml,
            "<argumentElement xsi:type=\"gsn_:Goal\" xmi:id=\"c{at}\" assertionDeclaration=\"asserted\" isPublic=\"true\"><name content=\"G{at}\"/></argumentElement>"
        );
    }
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    xml
}

/// A case with `count` copies of a pattern in it, each with an id that starts
/// `id` and `modules` modules of one goal.
fn copies(count: usize, modules: usize, id: &str) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"Case\"/>",
    );
    for copy in 0..count {
        let _ = write!(
            xml,
            "<assuranceCasePackage xmi:id=\"{id}{copy}\" isAbstract=\"true\"><name content=\"Copy {copy}\"/>"
        );
        for module in 0..modules {
            let at = copy * modules + module;
            let _ = write!(
                xml,
                "<argumentPackage xmi:id=\"m{at}\" isAbstract=\"true\"><name content=\"M{at}\"/>"
            );
            goal(&mut xml, at, "The part is acceptably safe.");
            xml.push_str("</argumentPackage>");
        }
        xml.push_str("</assuranceCasePackage>");
    }
    xml.push_str("</sacm:AssuranceCasePackage>");
    xml
}

/// The solutions of `again`, `sharers` and `covering`, and what they cite.
fn evidence(xml: &mut String, shape: &str, n: usize) {
    let solutions = if shape == "again" { 1 } else { n };
    let times = if shape == "again" { n } else { 1 };
    let cited = vec!["r"; times].join(" ");
    for at in 0..solutions {
        let identifier = if shape == "sharers" && at < 20 {
            format!(
                "<taggedValue xmi:id=\"t{at}\"><key><value content=\"assuranceForge.gsn.identifier\"/></key><content><value content=\"{}\"/></content></taggedValue>",
                "s".repeat(100_000 + at)
            )
        } else {
            String::new()
        };
        let _ = write!(
            xml,
            "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"s{at}\" referencedArtifactElement=\"{cited}\"><name content=\"Sn{at}\"/>{identifier}</argumentElement><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e{at}\" source=\"s{at}\" target=\"c0\"/>"
        );
    }
    xml.push_str(
        "</argumentPackage><artifactPackage xmi:id=\"artifacts\"><name content=\"Artifacts\"/>",
    );
    if shape == "covering" {
        xml.push_str("<artifactElement xmi:type=\"sacm:Artifact\" xmi:id=\"r\"><name content=\"R\"/></artifactElement>");
        let mut named = Vec::new();
        for at in 0..n {
            let _ = write!(
                xml,
                "<artifactElement xmi:type=\"sacm:Artifact\" xmi:id=\"in{at}\"/>"
            );
            named.push(format!("in{at}"));
        }
        let _ = write!(
            xml,
            "<artifactElement xmi:type=\"sacm:ArtifactAssetRelationship\" xmi:id=\"covers\" source=\"r\" target=\"{}\"><taggedValue xmi:id=\"on\"><key><value content=\"assuranceForge.dependsOn\"/></key><content><value content=\"true\"/></content></taggedValue></artifactElement>",
            named.join(" ")
        );
    } else {
        let name = if shape == "again" {
            "R".repeat(10_000)
        } else {
            "R".to_owned()
        };
        let _ = write!(
            xml,
            "<artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r\"><name content=\"{name}\"/><location><value content=\"r.pdf\"/></location></artifactElement>"
        );
    }
    xml.push_str("</artifactPackage><argumentPackage xmi:id=\"last\"><name content=\"Last\"/>");
}

fn case(shape: &str, n: usize) -> Option<String> {
    match shape {
        "tokens" => return Some(pattern(n, 0)),
        "parameters" => return Some(pattern(n, n)),
        "public" => return Some(metamodel(n)),
        "copies" => return Some(copies(n, 1, "copy")),
        "scoped" => return Some(copies(1, 5_000, &"p".repeat(n))),
        "nested" => return Some(starting("a", n)),
        "cut" => return Some(starting("aa ", n)),
        "long" => {
            let text = "aa ".repeat(n / 3);
            return Some(glossary([format!("{text}b")], text.trim_end()));
        }
        "full" => {
            // Kana is compared at each character, not at each word.
            let text = "あ".repeat(af_terms::TERM_LOOKED_FOR_MAX - 1);
            let ends = ('\u{3400}'..).take(n).map(|end| format!("{text}{end}"));
            return Some(glossary(ends, &"あ".repeat(330_000)));
        }
        _ => {}
    }
    let package = "p".repeat(if shape == "module" { n } else { 3 });
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"Case\"/><argumentPackage xmi:id=\"{package}\"><name content=\"Argument\"/>",
    );
    let short = "The part is acceptably safe.";
    let (goals, text) = match shape {
        "points" => (500.max(n + 1), short.to_owned()),
        "named" => (10_001, short.to_owned()),
        "leaf" | "away" => (1_001, short.to_owned()),
        "module" => (10_000, short.to_owned()),
        "confidence" => (2_001, short.to_owned()),
        "promoted" | "cited" | "balls" => (1, short.to_owned()),
        "texts" => (100, "brake ".repeat(n / 6)),
        "word" => (1, "b".repeat(n)),
        "addresses" => (1, "http://a.b ".repeat(n)),
        "brackets" => (1, format!("http://a.b/{}", ")".repeat(n))),
        _ => (n, short.to_owned()),
    };
    for at in 0..goals {
        match shape {
            "files" => citation(&mut xml, at),
            "shared" => sharing(&mut xml, at, 1),
            "paired" => sharing(&mut xml, at, at.div_ceil(2)),
            _ => goal(&mut xml, at, &text),
        }
    }
    match shape {
        "wide" | "texts" => line(&mut xml, 0, 1..goals, 0),
        "lines" => (1..n).for_each(|at| line(&mut xml, at, at..at + 1, 0)),
        "defeated" => {
            (1..n).for_each(|at| line(&mut xml, at, at..at + 1, 0));
            let defeated = "target=\"c0\" assertionDeclaration=\"defeated\"";
            xml = xml.replace("target=\"c0\"", defeated);
        }
        "balls" => {
            let mut tagged = String::new();
            (1..n).for_each(|at| line(&mut xml, at, at..at + 1, 0));
            for at in 1..n {
                let _ = write!(
                    tagged,
                    "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"><name content=\"G{at}\"/><taggedValue xmi:id=\"b{at}\"><key><value content=\"assuranceForge.gsn.multiplicity\"/></key><content><value content=\"many\"/></content></taggedValue></argumentElement>"
                );
            }
            xml.push_str(&tagged);
        }
        "citing" => {
            xml.push_str(
                "</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"Other\"/>",
            );
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"a{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"c{at}\"><name content=\"A{at}\"/></argumentElement>"
                );
            }
        }
        "counters" => {
            // Each targets the next, and the last a goal that is not there to
            // be challenged: a relationship that is itself no line.
            for at in 0..n {
                let target = if at + 1 == n {
                    "ppp".to_owned()
                } else {
                    format!("k{}", at + 1)
                };
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"k{at}\" source=\"c{at}\" target=\"{target}\" isCounter=\"true\"/>"
                );
            }
        }
        "cited" => {
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"s{at}\" referencedArtifactElement=\"r\"><name content=\"Sn{at}\"/></argumentElement><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e{at}\" source=\"s{at}\" target=\"c0\"/>"
                );
            }
            xml.push_str(
                "</argumentPackage><artifactPackage xmi:id=\"artifacts\"><name content=\"Artifacts\"/><artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r\"><name content=\"R\"/><location><value content=\"r.pdf\"/></location></artifactElement></artifactPackage><argumentPackage xmi:id=\"last\"><name content=\"Last\"/>",
            );
        }
        "challenged" => {
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"g\"><taggedValue xmi:id=\"t\"><key><value content=\"assuranceForge.gsn.identifier\"/></key><content><value content=\"{}\"/></content></taggedValue></argumentElement><argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"s\"/><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e\" source=\"s\" target=\"g\"/>",
                "g".repeat(100_000)
            );
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"k{at}\"/><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"n{at}\" isCounter=\"true\" source=\"k{at}\" target=\"e\"/>"
                );
            }
        }
        "again" | "sharers" | "covering" => evidence(&mut xml, shape, n),
        "justified" => {
            xml.push_str("<argumentElement xmi:type=\"sacm:ArgumentReasoning\" xmi:id=\"s\"><name content=\"S1\"/></argumentElement>");
            let mut named = Vec::new();
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"g{at}\"/><argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"s{at}\"><taggedValue xmi:id=\"t{at}\"><key><value content=\"sacm.import.extensionType\"/></key><content><value content=\"{{http://acwg.org/3.0/gsn}}Solution\"/></content></taggedValue></argumentElement><argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"e{at}\" source=\"s{at}\" target=\"g{at}\" reasoning=\"s\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"j{at}\" assertionDeclaration=\"axiomatic\"/>"
                );
                named.push(format!("j{at}"));
            }
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:AssertedContext\" xmi:id=\"x\" source=\"{}\" target=\"s\"/>",
                named.join(" ")
            );
        }
        "chain" => (1..n).for_each(|at| line(&mut xml, at, at..at + 1, at - 1)),
        "dense" => (0..n - 1).for_each(|at| line(&mut xml, at, at + 1..n, at)),
        "cycle" => (0..n).for_each(|at| line(&mut xml, at, (0..n).filter(|each| *each != at), at)),
        "points" => {
            let named: Vec<String> = (0..500).map(|claim| format!("c{claim}")).collect();
            let named = named.join(" ");
            for at in 1..=n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"c{at}\" target=\"c0\" metaClaim=\"{named}\"><name content=\"I{at}\"/></argumentElement>"
                );
            }
        }
        "named" => {
            let id = "i".repeat(n);
            let sources: Vec<String> = (1..goals).map(|at| format!("c{at}")).collect();
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"{id}\" source=\"{}\" target=\"c0\"/>",
                sources.join(" ")
            );
        }
        "leaf" => {
            line(&mut xml, 0, 1..goals, 0);
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"ctx\"><name content=\"C1\"/><description xmi:id=\"dctx\"><content><value lang=\"en\" content=\"{}\"/></content></description></argumentElement>",
                "brake ".repeat(n / 6)
            );
            for at in 1..goals {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:AssertedContext\" xmi:id=\"x{at}\" source=\"ctx\" target=\"c{at}\"/>"
                );
            }
        }
        "away" => {
            xml.push_str(
                "</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"Other\"/>",
            );
            for at in 0..goals {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"a{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"big\"><name content=\"A{at}\"/></argumentElement>"
                );
            }
            xml.push_str(
                "</argumentPackage><argumentPackage xmi:id=\"third\"><name content=\"Third\"/>",
            );
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"big\"><name content=\"B1\"/><description xmi:id=\"dbig\"><content><value lang=\"en\" content=\"{}\"/></content></description></argumentElement>",
                "brake ".repeat(n / 6)
            );
        }
        "confidence" => {
            (2..goals).for_each(|at| line(&mut xml, at, at..at + 1, at - 1));
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"p{at}\" source=\"c2000\" target=\"c0\" metaClaim=\"c1\"/>"
                );
            }
        }
        "claims" => {
            let named: Vec<String> = (1..n).map(|at| format!("c{at}")).collect();
            let _ = write!(
                xml,
                "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i\" source=\"c1\" target=\"c0\" metaClaim=\"{}\"/>",
                named.join(" ")
            );
        }
        "promoted" => {
            xml.push_str("</argumentPackage>");
            for at in 0..n {
                let cited = if at + 1 == n {
                    "c0".to_owned()
                } else {
                    format!("n{}", at + 1)
                };
                let _ = write!(
                    xml,
                    "<argumentPackage xmi:type=\"sacm:ArgumentPackageInterface\" xmi:id=\"f{at}\" implements=\"ppp\"><name content=\"F{at}\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"n{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"{cited}\"><name content=\"N{at}\"/></argumentElement></argumentPackage>"
                );
            }
            xml.push_str("<argumentPackage xmi:id=\"citing\"><name content=\"Citing\"/>");
            for at in 0..n {
                let _ = write!(
                    xml,
                    "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"a{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"n{at}\"><name content=\"A{at}\"/></argumentElement>"
                );
            }
        }
        "word" | "addresses" | "brackets" | "files" | "shared" | "paired" | "module" => {}
        _ => return None,
    }
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    Some(xml)
}

/// When the open last asked whether it is cancelled, and the longest it went
/// without, with the phase it was in.
struct Asked {
    last: Instant,
    phase: OpenPhase,
    longest: (u128, OpenPhase),
}

impl OpenWatch for Asked {
    fn phase(&mut self, phase: OpenPhase) {
        self.phase = phase;
    }

    fn cancelled(&mut self) -> bool {
        let unheard = self.last.elapsed().as_millis();
        if unheard >= self.longest.0 {
            self.longest = (unheard, self.phase);
        }
        self.last = Instant::now();
        false
    }
}

fn timed<T>(name: &str, call: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let answer = call();
    print!(" {name}={}ms", start.elapsed().as_millis());
    let _ = std::io::Write::flush(&mut std::io::stdout());
    answer
}

fn fonts() -> Fonts {
    let face = |name: &str| {
        let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("a face")
    };
    Fonts::new(
        face(FACES[0]),
        face(FACES[1]),
        face(FACES[2]),
        face(FACES[3]),
        face(FACES[4]),
    )
    .expect("the faces")
}

/// Opens `xml` and makes the page's reads: how long all of it took, and the
/// longest a Cancel would have waited, or `None` for a file refused.
fn open(xml: &str) -> Option<(u128, u128)> {
    let mut core = Core::new(fonts(), Style::default(), "en");
    let start = Instant::now();
    let mut asked = Asked {
        last: start,
        phase: OpenPhase::Reading,
        longest: (0, OpenPhase::Reading),
    };
    timed("open", || {
        drop(core.open_watched(xml.as_bytes(), &mut asked));
    });
    let (unheard, phase) = asked.longest;
    print!(" unheard={unheard}ms in {}", phase.code());
    if !core.is_open() {
        println!(" refused");
        return None;
    }
    timed("diagram", || core.diagram_ref().is_some());
    timed("json", || {
        serde_json::to_string(&core.diagram_ref())
            .map(|json| json.len())
            .ok()
    });
    timed("outline", || core.outline().is_some());
    timed("problems", || core.problems().is_some());
    timed("evidence", || core.evidence().is_some());
    timed("cse", || core.cse().is_some());
    timed("glossary", || core.glossary().is_some());
    timed("term_uses", || core.term_uses().is_some());
    timed("review", || core.review().is_some());
    timed("files", || core.linked_files().len());
    if xml.contains(&format!("\"G{}\"", u64::MAX)) {
        let revision = core.diagram_ref().map_or(0, |diagram| diagram.revision);
        timed("add", || {
            core.add(None, ElementKind::Goal, revision);
        });
    }
    if core.is_pattern() {
        timed("summary", || drop(core.pattern_summary(xml)));
    }
    if xml.contains("scsc.acwg.gsn") {
        timed("import", || drop(core.import_gsn_metamodel()));
    }
    println!();
    Some((start.elapsed().as_millis(), unheard))
}

/// Opens every file of [`ALL`], and fails when one is refused, takes longer
/// than [`LONGEST`] or leaves a Cancel unheard for longer than [`UNHEARD`].
fn all() -> ExitCode {
    let mut failed = 0;
    for (shape, n) in ALL {
        let xml = case(shape, n).expect("a shape of its own");
        print!("{shape} {n} {}KB:", xml.len() / 1024);
        let Some((took, unheard)) = open(&xml) else {
            println!("  FAILED: refused, so it measures nothing");
            failed += 1;
            continue;
        };
        if took > LONGEST || unheard > UNHEARD {
            println!("  FAILED: at most {LONGEST} ms, and a Cancel heard within {UNHEARD} ms");
            failed += 1;
        }
    }
    println!("{} files opened, {failed} failed", ALL.len());
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1).peekable();
    if args.next_if(|first| first == "all").is_some() {
        return all();
    }
    if args.next_if(|first| first == "read").is_some() {
        let path = args.next().expect("a file");
        let xml = std::fs::read_to_string(path).expect("the file is read");
        let _ = open(&xml);
        return ExitCode::SUCCESS;
    }
    let made = args.next().zip(args.next().and_then(|n| n.parse().ok()));
    let Some((shape, n, xml)) =
        made.and_then(|(shape, n)| case(&shape, n).map(|xml| (shape, n, xml)))
    else {
        eprintln!("hostile all | <shape> <size> [<file>]");
        for (name, what) in SHAPES {
            eprintln!("  {name}: {what}");
        }
        return ExitCode::FAILURE;
    };
    if let Some(file) = args.next() {
        std::fs::write(file, &xml).expect("the case is written");
        return ExitCode::SUCCESS;
    }
    print!("{shape} {n} {}KB:", xml.len() / 1024);
    let _ = open(&xml);
    ExitCode::SUCCESS
}
