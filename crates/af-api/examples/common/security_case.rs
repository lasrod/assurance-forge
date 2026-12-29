//! The security assurance case (SR14 and SD21 of
//! `docs/roadmap/security-1-0.md`): Assurance Forge's own security for 1.0,
//! argued in GSN and held as SACM 2.3, made by the core's own commands (a
//! new case, then adds, text sets, undeveloped marks, challenges and
//! evidence locations), so it is a file the editor would write.
//!
//! The argument is written here, as data ([`argument`]), and the case at
//! `docs/assurance/security-1-0.sacm` is what [`make`] makes of it: it is
//! changed by changing this and making it again
//! (`cargo run -p af-api --example security_case`), never by hand, and
//! `tests/security_case.rs` fails while the two differ.
//!
//! Each Solution names an artifact of this repository, by its
//! path from the repository's root and a part of it, `path#name`, so it
//! says where in the file the support is (SCCG EV.4): a test's function in
//! a Rust file, a function in a Python script, a job's id in a workflow, a
//! table in a TOML file, a heading's anchor in a Markdown page, or in a
//! script of the interface a test's title or a lint rule's name as its
//! anchor. The test checks that each one is there. The case gives it as its
//! address on GitHub at a fixed commit, so that it opens from wherever the
//! case is shown ([`super::cited`]). At the release checkpoint (SR15) the
//! case is made again with
//! [`Pin`], which gives each Solution an artifact whose version is the
//! release commit and whose date is the release's (SD17).
//!
//! The few Solutions `docs/assurance/baseline.json` names (#1503) have such
//! an artifact already, of the release the file names, and say what each
//! covers, so that `cargo xtask assurance` can tell which to look at again.
//! Only a person moves that baseline, so a pin to another release is refused
//! until it is moved.
//!
//! Shared by the example (`examples/security_case.rs`) and its test
//! (`tests/security_case.rs`).

use std::collections::{HashMap, HashSet};

use af_api::Core;
use af_api::contract::{
    ArtifactField, EditResult, ElementKind, OpenResult, TermField, TextField, WriteResult,
};
use af_layout::Style;
use serde::Deserialize;

use super::cited::{Links, links};

/// The release the pilot's evidence was accepted at, and what each piece
/// covers (#1503).
#[derive(Deserialize)]
pub struct Baseline {
    #[allow(dead_code)] // The example finds its page of results by it.
    pub release: String,
    pub commit: String,
    pub date: String,
    pub inputs: Vec<BaselineInput>,
    pub evidence: Vec<BaselineEvidence>,
}

/// A file, a folder or a locked crate, at the version it had there.
#[derive(Deserialize)]
pub struct BaselineInput {
    pub key: String,
    pub version: String,
}

/// A Solution, by its location, and the keys of what it covers.
#[derive(Deserialize)]
pub struct BaselineEvidence {
    pub location: String,
    pub covers: Vec<String>,
}

/// `docs/assurance/baseline.json`.
///
/// # Errors
///
/// What in it cannot be read.
pub fn baseline() -> Result<Baseline, String> {
    serde_json::from_str(include_str!("../../../../docs/assurance/baseline.json"))
        .map_err(|error| format!("docs/assurance/baseline.json: {error}"))
}

/// The case's path from the repository's root.
pub const PATH: &str = "docs/assurance/security-1-0.sacm";

/// What the top module holds.
const TOP: &str = "The claim about Assurance Forge 1.0 as a whole, what it is about and what it rests on. Each part of its argument is a module of its own.";

/// The name of the glossary's package.
const GLOSSARY_PACKAGE: &str = "Glossary";

/// The name of the package the evidence's resources are made in.
const EVIDENCE_PACKAGE: &str = "Evidence";

/// The release the evidence is pinned to (SD17, SR15): each Solution cites
/// an artifact of this version and date.
#[derive(Clone, Copy, Debug)]
pub struct Pin<'a> {
    /// The release commit.
    pub commit: &'a str,
    /// The release's date, as `YYYY-MM-DD`.
    pub date: &'a str,
}

/// A node of the argument, with what is drawn under it.
pub enum Node {
    /// A Goal, developed by what is under it.
    Goal(&'static str, &'static str, Vec<Node>),
    /// A Goal marked undeveloped: the evidence does not reach it yet. Only
    /// context is under it.
    Undeveloped(&'static str, &'static str, Vec<Node>),
    /// A Strategy: its identifier is its Goal's, `S` for `G`.
    Strategy(&'static str, Vec<Node>),
    /// A Solution and the location of the artifact it is.
    Solution(&'static str, &'static str),
    Context(&'static str),
    /// A Context that shows a term of [`GLOSSARY`], by its name.
    Term(&'static str),
    /// An away goal or an away assumption, by the identifier of the node it
    /// cites, which is in a module made before and is marked public.
    Away(&'static str),
    Assumption(&'static str),
    Justification(&'static str),
    /// A counter-claim challenging the node it is under (GSN v3 §1:6), and
    /// what supports it: where the doubt is recorded.
    Challenge(&'static str, Vec<Node>),
}

use Node::{
    Assumption, Away, Challenge, Context, Goal, Justification, Solution, Strategy, Term,
    Undeveloped,
};

/// The argument. G1 and G1.1 to G1.8 are SD21's; each is
/// developed as far as the evidence goes, and the rest is marked
/// undeveloped (SD21). What the threat model and the ASVS assessment list
/// as open is an undeveloped claim or a challenge, never a claim made as if
/// it were met.
#[allow(clippy::too_many_lines)]
pub fn argument() -> Node {
    Goal(
        "G1",
        "Assurance Forge 1.0 is sufficiently secure for its defined role in its intended operating environment.",
        vec![
            Term("Assurance Forge 1.0"),
            Context(
                "Its role: an AI-assisted assurance engineering tool. A person builds and reviews safety cases on their own computer, as their own user. An agent the user set up may read a case, file findings and propose changes; only a person accepts a change.",
            ),
            Context(
                "The operating environment: Windows on x64, macOS on Apple silicon or Linux on x64, under the user's own account; or a current browser.",
            ),
            Context(
                "Sufficiently: every threat in the threat model is answered by a control or accepted in writing, and every requirement of OWASP ASVS 5.0 Level 2 that applies is met or accepted in writing.",
            ),
            Context(
                "The other standards that apply, by decision SD3: the OWASP Top 10 for LLM Applications (2025), OWASP SAMM 2, NIST SSDF 1.1 and the OWASP MCP Top 10.",
            ),
            Context(
                "What is protected: the user's safety cases and what is said of them, the two secrets (af-link's token and the pairing code), the user's consent, and the integrity of what ships.",
            ),
            Context(
                "What this does not claim: that Assurance Forge is free of vulnerabilities, that an agent's findings or proposals are correct, or anything of the user's agent and the model it reaches.",
            ),
            Context(
                "Not yet established: this is the claim for the release checkpoint. Still open are connections by the webview while the application is used, or left open for longer, on Windows (G1.1.3.6) and on macOS and Linux (G1.1.3.4), connections by a dependency (G1.1.3.5), another computer contacted by looking up a file (G1.1.3.7), a search for threats the threat model leaves out (G1.1.5), a case file that freezes the application (G1.2.15) or holds a value that stops it (G1.2.16), a review report that causes later review work to be lost (G1.2.17), harm by a pattern or GSN Metamodel file (G1.2.18), acceptance of the gaps in NIST SSDF (G1.5.6), what opens .sacm files after a removal on macOS and Linux (G1.6.14), acceptance of what stays open (G1.7.4), evidence tied to the release (G1.8.4), the review of this case (G1.8.5), a check that each Solution shows what its goal claims (G1.8.6), and an answer to every threat in the threat model (G1.9). The fault in glib on Linux (Ch17) is accepted.",
            ),
            Strategy(
                "Argument over the eight parts of the claim, each in a module of its own, and over the two conditions C4 sets.",
                vec![
                    Justification(
                        "Decision SD21, in the plan docs/roadmap/security-1-0.md, sets these eight parts as the structure of the argument and has each developed as far as its evidence goes.",
                    ),
                    Away("G1.1"),
                    Away("G1.2"),
                    Away("G1.3"),
                    Away("G1.4"),
                    Away("G1.5"),
                    Away("G1.6"),
                    Away("G1.7"),
                    Away("G1.8"),
                    Undeveloped(
                        "G1.9",
                        "Every threat in the threat model is answered by a control or accepted in writing.",
                        vec![Context(
                            "Still open: that this holds for each threat has not been checked one by one, and two are known to be neither answered nor accepted: harmful code in a library or tool that passes the checks (gap GP21 of the threat model, Ch14), and harmful code in an AI agent's own work that passes the tests and the agents' review (gap GP22, Ch15).",
                        )],
                    ),
                    Goal(
                        "G1.10",
                        "Every requirement of OWASP ASVS 5.0 Level 2 that applies is met or accepted in writing.",
                        vec![
                            Context(
                                "Of the 105 requirements that apply, 94 are met and 11 are accepted in writing. The assessment is the maintainer's own (Ch10).",
                            ),
                            Solution(
                                "The count of the ASVS assessment, requirement by requirement.",
                                "docs/security/asvs-5-l2.md#the-count",
                            ),
                        ],
                    ),
                ],
            ),
            Away("A1"),
            Away("A2"),
            Away("A3"),
        ],
    )
}

/// A module below the top one: an argument package of its own, whose top
/// Goal is public and is cited there by an away goal.
pub struct Module {
    pub name: &'static str,
    pub description: &'static str,
    pub argument: Node,
}

/// The modules. Each is made when the top module cites its Goal, so one may
/// cite only what an earlier one holds.
pub fn modules() -> Vec<Module> {
    vec![
        Module {
            name: "Architecture",
            description: "The principles the architecture is built on, and the threat model that reads it.",
            argument: architecture(),
        },
        Module {
            name: "User data",
            description: "How the user's cases, copies and exports are protected: the user's files, the page and the core, browser storage, and exports.",
            argument: data(),
        },
        Module {
            name: "Agents",
            description: "What an agent can reach and do: on a file, over af-link to the desktop application, and over the web link to the page.",
            argument: agents(),
        },
        Module {
            name: "Accountability",
            description: "That a person decides every change to a case, that an agent's work is recorded as an agent's, and that the user is told its limits.",
            argument: accountability(),
        },
        Module {
            name: "Development",
            description: "The security requirements assessed, and the checks a change passes before it is part of the software.",
            argument: development(),
        },
        Module {
            name: "Supply chain",
            description: "The dependencies, and how a release is built and can be checked.",
            argument: supply_chain(),
        },
        Module {
            name: "Residual risk",
            description: "How what is found is recorded, given a time to be fixed, and accepted.",
            argument: residual_risk(),
        },
        Module {
            name: "This case",
            description: "How this case is made and checked, and what ties its evidence to the release.",
            argument: this_case(),
        },
    ]
}

/// The glossary, by category: each term, its definition, and where in the
/// repository it is said in full, or nothing. A threat, a boundary and a
/// decision is a term by its code, so that a reader who meets the code can
/// see what it is. A [`Term`] node draws one as the context of a node.
pub type Terms = &'static [(&'static str, &'static str, &'static str)];
pub const GLOSSARY: &[(&str, Terms)] = &[
    (
        "Assurance Forge and its words",
        &[
            (
                "Assurance Forge 1.0",
                "The desktop application on Windows, macOS and Linux, the web application, and af-mcp, at release 1.0.",
                "docs/security/threat-model.md#the-components",
            ),
            (
                "af-mcp",
                "The MCP server that the user's agent starts. It works on a case file, or on the case open in the application, and is all an agent has of Assurance Forge.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "af-link",
                "The link between af-mcp and the open desktop application, on one computer: a named pipe on Windows, a Unix socket on macOS and Linux.",
                "docs/architecture/agents-on-the-desktop.md",
            ),
            (
                "web link",
                "The link between af-mcp and the page of the web application, on one computer: a WebSocket on the loopback address 127.0.0.1.",
                "docs/architecture/web-link.md",
            ),
            (
                "agent",
                "An AI assistant that the user runs and connects over MCP. It is not part of Assurance Forge.",
                "docs/security/guide.md#letting-an-agent-reach-your-cases",
            ),
            (
                "core",
                "The part of Assurance Forge that holds the case and makes every change to it: the crates from libSACM up to af-api.",
                "ARCHITECTURE.md",
            ),
            (
                "shell",
                "What runs the core and gives it files, time and connections: af-desktop for the desktop application, af-wasm for the browser, and af-mcp for an agent.",
                "ARCHITECTURE.md",
            ),
            (
                "finding",
                "A problem that a person or an agent reports on a node of the case. It changes nothing in the case.",
                "docs/architecture/review-findings.md",
            ),
            (
                "security issue",
                "A vulnerability in what ships, a gap in the threat model, or a security requirement or practice that is not met in full.",
                "docs/roadmap/security-1-0.md#sd22-remediation-time-frames",
            ),
            (
                "proposal",
                "A set of changes to the case, filed for the user to look at. It changes the case only when the user accepts it.",
                "docs/architecture/review-proposals.md",
            ),
            (
                "grant",
                "The user's leave for one agent's client: to read a case, to file into its review, to save it, or to read the files it cites. It lasts for a session or while the case is open, and for filing it may be always.",
                "docs/security/guide.md#the-grants",
            ),
            (
                "pairing code",
                "The secret the user copies from the page to the agent, with which af-mcp and the page prove themselves to each other. It is never sent over the web link.",
                "docs/architecture/web-link.md",
            ),
            (
                "review report",
                "The file beside a case that holds its review: findings, proposals, and who filed them.",
                "docs/architecture/review-reports.md",
            ),
            (
                "recovery copy",
                "A copy of the case and its review, kept while there are changes not saved, so that a crash loses little.",
                "docs/roadmap/milestone-2-recovery.md",
            ),
            (
                "trust boundary",
                "A place where data or control passes between parts that do not trust each other alike. The threat model names eleven.",
                "docs/security/threat-model.md#the-data-flows-and-the-trust-boundaries",
            ),
            (
                "content security policy",
                "The rules a page is given for what it may load, run and connect to, which the browser or the webview enforces.",
                "docs/security/web-hosting.md#the-headers",
            ),
            (
                "software bill of materials",
                "The list of the components a build is made of, with their versions and licences.",
                "docs/engineering/licences.md",
            ),
            (
                "release checkpoint",
                "The step before 1.0 is published: the evidence is tied to the release commit, and what stays open is accepted in writing.",
                "docs/roadmap/security-1-0.md",
            ),
        ],
    ),
    (
        "Abbreviations",
        &[
            (
                "AI",
                "Artificial intelligence. Here, the large language model behind the user's agent.",
                "docs/security/owasp.md#ai-risks-and-known-limitations",
            ),
            (
                "ASVS",
                "The Application Security Verification Standard of OWASP. Its Level 2 is for applications that hold sensitive data.",
                "docs/security/asvs-5-l2.md",
            ),
            (
                "CI",
                "Continuous integration: the checks GitHub Actions runs on a change, and on the main branch.",
                "docs/engineering/development.md",
            ),
            (
                "DATUM",
                "The design system the interface is built with, in packages of its own.",
                "docs/engineering/licences.md",
            ),
            (
                "GSN",
                "The Goal Structuring Notation, which this case is drawn in.",
                "docs/standards/sacm-gsn-mapping.md",
            ),
            (
                "GTK",
                "The toolkit that Tauri draws the application's window with on Linux.",
                "",
            ),
            ("HTML", "The language of web pages.", ""),
            ("HTTP", "The protocol of web pages.", ""),
            ("JSON", "A text format for data.", ""),
            ("LLM", "Large language model.", ""),
            (
                "MCP",
                "The Model Context Protocol, by which an AI assistant uses the tools of another program.",
                "docs/reference/mcp.md",
            ),
            (
                "NIST",
                "The National Institute of Standards and Technology of the United States.",
                "",
            ),
            ("NSIS", "The program that makes the Windows installer.", ""),
            (
                "OWASP",
                "The Open Worldwide Application Security Project, which publishes the standards this case is measured against.",
                "docs/security/owasp.md#what-is-measured-and-why",
            ),
            (
                "PS",
                "The group of SSDF's practices that protect the software.",
                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
            ),
            (
                "PW",
                "The group of SSDF's practices for producing well-secured software.",
                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
            ),
            (
                "SAMM",
                "The Software Assurance Maturity Model of OWASP.",
                "docs/security/owasp.md",
            ),
            (
                "SCCG",
                "The Safety Case Core Guidelines, which a review checks a case against.",
                "",
            ),
            (
                "SHA-256",
                "The checksum by which a downloaded file is compared with the one that was built.",
                "docs/security/guide.md#1-the-checksum",
            ),
            (
                "SSDF",
                "The Secure Software Development Framework of NIST, SP 800-218.",
                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
            ),
            (
                "STRIDE",
                "Six kinds of threat: spoofing, tampering, repudiation, information disclosure, denial of service and elevation of privilege.",
                "docs/security/threat-model.md#threats-by-boundary",
            ),
            (
                "SVG",
                "A format for drawings, which a browser can open.",
                "",
            ),
            ("URL", "The address of a page or a file.", ""),
        ],
    ),
    (
        "Trust boundaries",
        &[
            (
                "B1",
                "Trust boundary: the user's files.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "B2",
                "Trust boundary: the page and the core.",
                "docs/security/threat-model.md#b2-the-page-and-the-core",
            ),
            (
                "B3",
                "Trust boundary: the system's webview and the application's native code.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "B4",
                "Trust boundary: the agent and af-mcp on a file, with the folders allowed to it.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "B5",
                "Trust boundary: af-mcp and the desktop application, over af-link.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "B6",
                "Trust boundary: af-mcp and the page, over the web link.",
                "docs/security/threat-model.md#b6-af-mcp-and-the-page-over-the-web-link",
            ),
            (
                "B7",
                "Trust boundary: browser storage.",
                "docs/security/threat-model.md#b7-browser-storage",
            ),
            (
                "B8",
                "Trust boundary: the web application's hosting and how it is deployed.",
                "docs/security/threat-model.md#b8-the-hosting-and-its-deploy",
            ),
            (
                "B9",
                "Trust boundary: exports and copies the user gives away.",
                "docs/security/threat-model.md#b9-exports-and-copies-the-user-gives-away",
            ),
            (
                "B10",
                "Trust boundary: dependencies, DATUM and the SCCG catalogue.",
                "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
            ),
            (
                "B11",
                "Trust boundary: the build and release path.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
        ],
    ),
    (
        "Threats",
        &[
            (
                "FL1",
                "Threat: a case file declares an entity, to read another file or to expand without end.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL2",
                "Threat: a case file nested deep, or very large, exhausts memory.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL3",
                "Threat: a file is read or written with its meaning changed, without the user knowing.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL4",
                "Threat: a save leaves half a file, or overwrites another program's change.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL5",
                "Threat: a crash loses work, or a recovery copy of other content is restored over the case.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL6",
                "Threat: a review report from someone else carries fields that are taken for something else, or is huge.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "FL7",
                "Threat: a script in the page names a file for the desktop to read or write.",
                "docs/security/threat-model.md#b1-the-users-files",
            ),
            (
                "PG1",
                "Threat: a case's text, or a dependency, gets script to run in the page, with the page's commands and storage.",
                "docs/security/threat-model.md#b2-the-page-and-the-core",
            ),
            (
                "PG4",
                "Threat: a release build loads the development address or opens devtools, a form sends what the page holds, or the page is framed.",
                "docs/security/threat-model.md#b2-the-page-and-the-core",
            ),
            (
                "PG5",
                "Threat: a switch made for the tests, such as a pretended agent, acts in the released page.",
                "docs/security/threat-model.md#b2-the-page-and-the-core",
            ),
            (
                "NB3",
                "Threat: a dependency's unsafe code that reads untrusted input corrupts memory.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "NB4",
                "Threat: glib 0.18, which Tauri's GTK 3 uses on Linux, is unsound.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "MC1",
                "Threat: an agent reads a case outside the folders the user allowed, by a path or a link.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC2",
                "Threat: an agent writes outside the allowed folders, through a link put in place after the check.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC3",
                "Threat: an agent changes the case file.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC5",
                "Threat: a case's text, written to mislead, steers the agent through the server's own words.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC6",
                "Threat: an unknown or wrong argument is taken as success.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC7",
                "Threat: a request or an answer without a bound wears the agent or af-mcp down.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC8",
                "Threat: an agent files against a case that has changed since it read it.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC9",
                "Threat: what an agent filed cannot be told from what a person filed.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC10",
                "Threat: af-mcp's log carries a case's text.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "LK1",
                "Threat: another user's process, or a remote one, connects to af-link.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK2",
                "Threat: a process of the user's that does not hold the token connects to af-link.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK3",
                "Threat: a process of the user's reads the token, or names itself as a client the user always allows to file.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK4",
                "Threat: an agent reads the case before the user lets it or after agents are turned off, or reads the pattern library on leave to read the case.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK5",
                "Threat: an agent files, or changes the case, without the user's leave.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK7",
                "Threat: a change is made twice when af-link drops during it.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK8",
                "Threat: a connection that never greets, many at once, or a line without end wears the application down.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK9",
                "Threat: the user cannot tell later which client connected, was refused or was granted what.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK10",
                "Threat: another account reads the record that holds af-link's token.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "WB1",
                "Threat: another website's page connects to af-mcp.",
                "docs/security/threat-model.md#b6-af-mcp-and-the-page-over-the-web-link",
            ),
            (
                "WB8",
                "Threat: connections held open, or huge messages, wear af-mcp or the page down.",
                "docs/security/threat-model.md#b6-af-mcp-and-the-page-over-the-web-link",
            ),
            (
                "BS1",
                "Threat: another site's page reads the copies the browser keeps.",
                "docs/security/threat-model.md#b7-browser-storage",
            ),
            (
                "EX1",
                "Threat: a case's text in an interactive page or a website kit ends its data block and runs script in the reader's browser.",
                "docs/security/threat-model.md#b9-exports-and-copies-the-user-gives-away",
            ),
            (
                "EX2",
                "Threat: an evidence location, such as one that begins javascript:, becomes a link that runs script.",
                "docs/security/threat-model.md#b9-exports-and-copies-the-user-gives-away",
            ),
            (
                "EX5",
                "Threat: a case's text in an exported SVG adds markup or script.",
                "docs/security/threat-model.md#b9-exports-and-copies-the-user-gives-away",
            ),
            (
                "DE1",
                "Threat: a crate is vulnerable, unmaintained or substituted.",
                "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
            ),
            (
                "DE2",
                "Threat: an npm package is vulnerable or substituted.",
                "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
            ),
            (
                "DE3",
                "Threat: the catalogue changes under the review.",
                "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
            ),
            (
                "NB1",
                "Threat: the page reaches a vulnerability in the system's webview or in Tauri's native code.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "NB5",
                "Threat: the page has the desktop open an address of its choosing, or a program through a scheme.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "NB6",
                "Threat: the desktop's window is taken from the interface to a page that looks like the application.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "NB8",
                "Threat: a script in the page has the desktop change another program's settings, or start a program there.",
                "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
            ),
            (
                "BS3",
                "Threat: a shared browser profile keeps copies of a case after the user is done.",
                "docs/security/threat-model.md#b7-browser-storage",
            ),
            (
                "MC11",
                "Threat: an agent reads a file outside the allowed folders through the location a case cites.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC12",
                "Threat: a cited file too large wears af-mcp or the agent down.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC13",
                "Threat: a binary or crafted file attacks a parser, or reaches the agent as noise.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC14",
                "Threat: a case from someone else cites a sensitive file inside an allowed folder, for the agent to read.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC15",
                "Threat: a cited file's text, written to mislead, steers the agent.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "MC16",
                "Threat: a case names a path on another computer, which looking at it would connect to.",
                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
            ),
            (
                "LK6",
                "Threat: af-mcp talks to a stale record, a reused process id, or one of several applications.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK11",
                "Threat: an agent writes the user's files without their leave, or writes what the user did not accept.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "LK12",
                "Threat: an agent reads the files a case cites without the user's leave.",
                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
            ),
            (
                "DE4",
                "Threat: a GitHub Action changes under CI.",
                "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
            ),
            (
                "HO1",
                "Threat: a pull request or a workflow step reaches the host's token and deploys a page of its own.",
                "docs/security/threat-model.md#b8-the-hosting-and-its-deploy",
            ),
            (
                "HO2",
                "Threat: a build nobody approved reaches the released site.",
                "docs/security/threat-model.md#b8-the-hosting-and-its-deploy",
            ),
            (
                "GP21",
                "A gap of the threat model: harmful code in a library or tool may pass the checks.",
                "docs/security/threat-model.md#gaps",
            ),
            (
                "GP22",
                "A gap of the threat model: harmful code in an AI agent's own work may pass the tests and the agents' review (issue #1182).",
                "docs/security/threat-model.md#gaps",
            ),
            (
                "RL1",
                "Threat: a secret is committed, or a workflow's token can write.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL3",
                "Threat: a package installed is not the one built from the tag.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL4",
                "Threat: an update channel replaces the application.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL5",
                "Threat: a package claims other tools' files, or leaves the system's file associations changed.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL6",
                "Threat: the Claude Code plugin or the Claude Desktop bundle gives an agent more than af-mcp's tools, or hooks that run by themselves.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL7",
                "Threat: someone outside the project gets harmful code into it, by a pull request, or by an issue or comment that tells an agent to write it.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
            (
                "RL8",
                "Threat: an AI agent that works on the project puts harmful code in it, misled by something it reads or by mistake.",
                "docs/security/threat-model.md#b11-the-build-and-release-path",
            ),
        ],
    ),
    (
        "Decisions",
        &[
            (
                "DL5",
                "Decision: Agents (MCP) is off until the user turns it on. Off, nothing listens.",
                "docs/architecture/agents-on-the-desktop.md",
            ),
            (
                "DL6",
                "Decision: the user allows reading, for each client and each case.",
                "docs/architecture/agents-on-the-desktop.md",
            ),
            (
                "DL7",
                "Decision: the user allows filing, for each client, asked apart from reading.",
                "docs/architecture/agents-on-the-desktop.md",
            ),
            (
                "DL9",
                "Decision: a proposal is filed for the user to look at. No tool accepts, rejects or applies one.",
                "docs/architecture/agents-on-the-desktop.md",
            ),
            (
                "MF3",
                "Decision: the user names the allowed folders in the agent's setup, and a path is opened only when it is inside one after its links are followed.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "MF7",
                "Decision: the review report beside the case is the one file af-mcp writes.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "MF8",
                "Decision: what an agent files names its client, and is marked as an agent's.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "MF10",
                "Decision: a case's text is given as data, never in a description, an instruction or a refusal.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "MF12",
                "Decision: af-mcp's log holds tool names, codes and timings, never a case's text.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "MF13",
                "Decision: every answer names the case and its state. A finding or a mark made from another state is refused, and a proposal is made against the case as it is now, or refused.",
                "docs/architecture/agents-on-a-file.md",
            ),
            (
                "RA1",
                "Decision: the application reaches a model only through the user's own agent over MCP.",
                "docs/roadmap/review-and-agents.md",
            ),
            (
                "RA10",
                "Decision: only the user accepts what an agent proposes, and agents are off until the user turns them on.",
                "docs/roadmap/review-and-agents.md",
            ),
            (
                "SS1",
                "Proposed, not yet decided: no security training programme while the project has one maintainer.",
                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
            ),
            (
                "SD3",
                "Decision: the standards that 1.0 is measured against.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD6",
                "Decision: which findings are critical or high, and that the maintainer accepts one in writing.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD9",
                "Decision: issue #690, glib 0.18 on Linux, is accepted in the release statement after its reach is checked.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD13",
                "Decision: a log of security events, one line each, never with a case's text.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD15",
                "Decision: how the desktop application is configured, its content security policy among it.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD16",
                "Decision: the security headers the web application is served with.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD17",
                "Decision: a claim in the verification report names the test, and the run or report that holds it.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD18",
                "Decision: release artifacts are built in CI from a clean checkout of the tag, with attestations.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD19",
                "Decision: the software bill of materials of a release names DATUM as any other dependency.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD20",
                "Decision: the web application is in 1.0, with a daily build and a released build. The web link is in 1.0 only if its plan is decided by mid-January 2027.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD21",
                "Decision: this case is in the repository, and is developed as far as its evidence goes.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "SD22",
                "Decision: the time to fix a vulnerability in what ships. Critical 14 days, high 30, medium 90, low with the next release, and an unmaintained dependency 6 months.",
                "docs/roadmap/security-1-0.md#decisions",
            ),
            (
                "TM1",
                "Decision of 15 December 2026: a change reaches main only through a pull request, with its review threads resolved and the required checks passed.",
                "docs/security/threat-model.md#decisions-made-by-this-page",
            ),
            (
                "TM2",
                "Decision of 15 December 2026: a path comes from a native dialog, the command line, the open file, or the pattern library's folders by id, never from the page.",
                "docs/security/threat-model.md#decisions-made-by-this-page",
            ),
            (
                "TM3",
                "Decision of 14 December 2026: no first-party code is unsafe, and a switch made for the tests acts only in a build for the tests or for development, never in what ships.",
                "docs/security/threat-model.md#decisions-made-by-this-page",
            ),
            (
                "WL4",
                "Decision: where and when af-mcp listens for the page. Built, still marked proposed.",
                "docs/architecture/web-link.md",
            ),
            (
                "WL7",
                "Decision: a paired page answers an agent before the desktop application or a file does. Built, still marked proposed.",
                "docs/architecture/web-link.md",
            ),
            (
                "WL10",
                "Decision: how the user is told of the browser's own question. Built, still marked proposed.",
                "docs/architecture/web-link.md",
            ),
        ],
    ),
];

/// G1.1, the architecture.
fn architecture() -> Node {
    Goal(
        "G1.1",
        "The software architecture applies appropriate security principles.",
        vec![
            Context(
                "Appropriate principles: a core that does no input or output; no unsafe code; no connection beyond the user's computer by the desktop application or af-mcp, and by the web application only to its own origin and the web link; and a threat model that reads the architecture boundary by boundary.",
            ),
            Term("trust boundary"),
            Justification(
                "These principles hold for the whole architecture, so they are argued here. Those that act at one boundary are argued there: least privilege and the user's consent in Agents (G1.3), and what the page may do in User data (G1.2).",
            ),
            Strategy(
                "Argument over the principles the architecture is built on, each a rule the code keeps and a check holds, and over the threat model that reads the architecture boundary by boundary.",
                vec![
                    Goal(
                        "G1.1.1",
                        "The core does no input or output: the file system, the network, threads and the clock reach it only through its shells.",
                        vec![
                            Term("core"),
                            Term("shell"),
                            Context(
                                "Checked in two ways: the core's crates name no interface that does input or output, and they build for wasm32-unknown-unknown, where there is none to call.",
                            ),
                            Solution(
                                "Test result: the core builds for a platform that has no files and no network.",
                                ".github/workflows/ci.yml#rust",
                            ),
                            Solution(
                                "Test result: the parts of the program keep to the boundaries the architecture sets.",
                                "crates/xtask/tests/architecture.rs#the_crates_hold_their_boundaries",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.1.2",
                        "No first-party code is unsafe.",
                        vec![
                            Context(
                                "First-party code: every crate of this repository's workspace. A dependency's unsafe code is not meant; it is fuzzed where it reads untrusted input (G1.5.3).",
                            ),
                            Solution(
                                "Test result: the project's own Rust code has no unsafe code.",
                                "Cargo.toml#workspace.lints.rust",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.1.3",
                        "The desktop application and af-mcp make no network connection beyond the user's computer, and call no AI provider.",
                        vec![
                            Context(
                                "The web application loads its own files from its host, and connects to nothing else but the web link (G1.2.6.3).",
                            ),
                            Term("RA1"),
                            Context(
                                "Tauri, the framework of the desktop application, links an HTTP client of its own into af-desktop.",
                            ),
                            Context(
                                "Not counted as a connection of the application's: the operating system reaching a network share or drive that the user opens a case from, saves to, or allows as a folder.",
                            ),
                            Strategy(
                                "Argument over the five ways a connection could be made: by the page, through what the desktop shell gives it, by the project's own crates, by a dependency, by the system's webview itself, and by the operating system when a file is looked up on another computer.",
                                vec![
                                    Goal(
                                        "G1.1.3.1",
                                        "The page in the desktop application is given no plugin that reaches the network: its capabilities are core:default alone, with no remote URL.",
                                        vec![
                                            Context(
                                                "core:default is Tauri's own default set of permissions: app, event, image, menu, path, resources, tray, webview and window. It includes no plugin, such as Tauri's HTTP or WebSocket plugin. Source: Tauri's Core Permissions reference, https://v2.tauri.app/reference/acl/core-permissions/.",
                                            ),
                                            Solution(
                                                "Test result: the page in the desktop application is given only the basic permissions.",
                                                ".github/scripts/check_tauri_config.py#check_capability",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.1.3.2",
                                        "No crate of the project's makes an outbound connection.",
                                        vec![
                                            Solution(
                                                "Test result: the project's own Rust code opens no network connection.",
                                                "crates/xtask/tests/network.rs#no_crate_of_the_project_opens_a_connection",
                                            ),
                                            Solution(
                                                "Test result: no common Rust library for web requests is used, but for the ones Tauri brings.",
                                                "deny.toml#bans",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.1.3.3",
                                        "On Windows, the webview of a release build connects to nothing outside the computer in the first 90 seconds after the application is started and left alone.",
                                        vec![
                                            Context(
                                                "The release build tested shows a test page in place of the interface.",
                                            ),
                                            Context(
                                                "The webview itself is kept up to date by the system's own updater, which is not part of the application.",
                                            ),
                                            Solution(
                                                "Test result: on Windows, the desktop application's web view connected to nothing outside the computer.",
                                                "crates/af-desktop/packaging/network-check.mjs#read",
                                            ),
                                        ],
                                    ),
                                    Undeveloped(
                                        "G1.1.3.6",
                                        "On Windows, the webview connects to nothing outside the computer while the application is used, or left open for longer.",
                                        vec![],
                                    ),
                                    Undeveloped(
                                        "G1.1.3.4",
                                        "On macOS and Linux, the system's webview connects to nothing outside the computer.",
                                        vec![],
                                    ),
                                    Undeveloped(
                                        "G1.1.3.5",
                                        "No dependency of the desktop application or af-mcp connects beyond the user's computer.",
                                        vec![Context(
                                            "Tauri links the HTTP client reqwest for itself, and cargo-deny refuses it to any other crate. No check yet shows that Tauri's client makes no connection.",
                                        )],
                                    ),
                                    Undeveloped(
                                        "G1.1.3.7",
                                        "No case file, and no link on the disk, makes the desktop application or af-mcp contact another computer by looking up a file.",
                                        vec![
                                            Context(
                                                "Threat MC16. Not counted: a lookup on the same network share or drive that the case itself, or a folder the user allowed, is on.",
                                            ),
                                            Context(
                                                "Both programs could be made to do this until release 0.9.0 (advisory GHSA-8pc4-5vmj-c8c6). No check in CI fails when new code looks up a file without the checked function.",
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.1.4",
                        "The security architecture and its threats are documented.",
                        vec![
                            Context(
                                "Documented: the components, the data flows, the eleven trust boundaries, the threats at each by STRIDE, and the inventories that ASVS asks for.",
                            ),
                            Term("STRIDE"),
                            Solution(
                                "The security architecture and the threat model.",
                                "docs/security/threat-model.md#threats-by-boundary",
                            ),
                            Solution(
                                "The threat model's inventories of data, communication, cryptography, logs, inputs, authorization and resource-demanding functions.",
                                "docs/security/threat-model.md#the-inventories",
                            ),
                            Challenge(
                                "The threat model is the maintainer's own assessment, read once by a reviewer that had not seen the work, which was an agent; no independent person has assessed it.",
                                vec![Solution(
                                    "The threat model's statement of its authority, at its head.",
                                    "docs/security/threat-model.md#the-security-architecture-and-the-threat-model",
                                )],
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.1.5",
                        "Before the release, each trust boundary has been searched for threats that the threat model leaves out, and what was found is recorded.",
                        vec![
                            Context(
                                "Searched: a reviewer who has not read this argument tries to break its security goals in the code, and writes down what was tried. This does not show that no threat is left out.",
                            ),
                            Context(
                                "Four vulnerabilities published on 26 and 27 December 2026 came, one of them in part, in ways the threat model did not describe when they were found: files made to be slow, the largest number in a file, and a file lookup by the desktop application that reaches another computer.",
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
}

/// G1.2, the user's data: boundaries B1, B2, B7 and B9.
fn data() -> Node {
    Goal(
        "G1.2",
        "Engineering data is protected against unauthorized access, modification and loss.",
        vec![
            Assumption(
                "The user's account and computer are not compromised. A process running as the user can already read and write the user's files, and is out of scope of the security policy.",
            ),
            Assumption(
                "The browser and the system's webview enforce their own rules, such as the same-origin policy and a page's content security policy, and their vendors or the operating system keep them up to date.",
            ),
            Context(
                "Engineering data: case files, recovery copies, review reports, exports, and the copies a browser keeps.",
            ),
            Strategy(
                "Argument over the threats of access, modification and loss at each boundary of the threat model the user's data crosses: the user's files (B1), the page and the core (B2), the system's webview (B3), browser storage (B7) and exports (B9).",
                vec![
                    Context(
                        "By boundary: G1.2.13 is of a case file from someone else, against harm to the user's computer and files, and G1.2.18 is the same for a pattern or GSN Metamodel file; G1.2.17 is of a review report from someone else, against loss; G1.2.2 to G1.2.5 are of the user's files, against modification and loss, and in G1.2.5 access; G1.2.7 is of browser storage, against access; and G1.2.8 is of exports, against script that reaches their reader.",
                    ),
                    Context(
                        "Argued elsewhere: the boundaries an agent meets (B4 to B6), in Agents (G1.3); and threat NB1, a vulnerability in the webview or in Tauri, by A2 for the webview and by G1.6.1 for Tauri.",
                    ),
                    Goal(
                        "G1.2.13",
                        "Opening a malformed or hostile case file does not harm the user's computer or other files.",
                        vec![
                            Context(
                                "Malformed: the file is broken, or breaks the rules of the format of a case file. Hostile: made to do harm.",
                            ),
                            Context(
                                "Harm: the file runs code, reads or changes other files, starts a program, makes the computer contact another without the user asking, or makes the application or the computer unusable. A case file is read as data and never run.",
                            ),
                            Strategy(
                                "Argument over what such a file could try: to be read though it is malformed or past the limits, to use a memory fault in the reader, to hold a value that stops the application later, to have its text run as script, to have a program or another page opened, to have another computer contacted, and to freeze the application.",
                                vec![
                                    Goal(
                                        "G1.2.1",
                                        "A case file, a review report or a recovery copy that declares an entity, is over its cap or does not read strictly is refused.",
                                        vec![
                                            Term("review report"),
                                            Term("recovery copy"),
                                            Context(
                                                "Threats FL1, FL2 and FL6: a file that declares entities to read another file or to expand without end, one large or deep enough to exhaust memory, and a review report whose fields are taken for something else.",
                                            ),
                                            Context(
                                                "Over its cap: larger than the size a reader takes, or, for a case file, nested more than 256 levels deep or with more than a million nodes. The file's length is asked first, and it is never read past the cap.",
                                            ),
                                            Solution(
                                                "Test result: a case file that breaks off in the middle is refused.",
                                                "crates/af-api/tests/core.rs#a_refused_file_gives_its_code_template_arguments_and_location_and_no_diagram",
                                            ),
                                            Solution(
                                                "Test result: a case file that gives two elements the same identifier is refused.",
                                                "crates/af-api/tests/core.rs#a_refusal_carries_its_arguments",
                                            ),
                                            Solution(
                                                "Test result: a case file with too many levels is refused.",
                                                "crates/af-api/tests/core.rs#a_file_past_the_read_limits_is_refused",
                                            ),
                                            Solution(
                                                "Test result: a case file with more than a million parts is refused.",
                                                "crates/af-api/tests/core.rs#a_case_over_the_node_limit_is_refused",
                                            ),
                                            Solution(
                                                "Test result: a case file that defines its own text shortcuts is refused.",
                                                "crates/af-api/tests/core.rs#a_case_with_a_doctype_or_an_entity_is_refused",
                                            ),
                                            Solution(
                                                "Test result: a case file over the size limit is refused.",
                                                "crates/af-api/tests/core.rs#a_case_over_the_size_limit_is_refused_as_a_shell_refuses_it",
                                            ),
                                            Solution(
                                                "Test result: a file that grows past its limit while it is being read is refused.",
                                                "crates/af-files/src/lib.rs#a_file_that_grows_past_its_cap_after_its_length_was_read_is_refused",
                                            ),
                                            Solution(
                                                "Test result: the main code of the desktop application and the agent program reads whole files only up to a limit.",
                                                "crates/af-files/tests/whole_reads.rs#the_shells_read_no_file_whole_but_through_a_cap",
                                            ),
                                            Solution(
                                                "Test result: a review report with a mistake or an unknown part in its form is refused.",
                                                "crates/af-review/tests/reports.rs#rr3_each_refusal_fires_and_the_report_reads_without_it",
                                            ),
                                            Solution(
                                                "Test result: a recovery copy of an unknown version or format is refused.",
                                                "crates/af-api/src/recovery.rs#an_envelope_reads_back_and_a_later_version_or_another_format_does_not",
                                            ),
                                            Solution(
                                                "Test result: a recovery copy over its size limit is refused.",
                                                "crates/af-api/tests/recovery.rs#a_copy_over_its_cap_is_refused_and_one_at_it_read",
                                            ),
                                        ],
                                    ),
                                    Away("G1.1.2"),
                                    Goal(
                                        "G1.2.14",
                                        "Ten minutes of random input found no case file that crashes the reader or misuses memory.",
                                        vec![
                                            Context(
                                                "Libraries the reader uses may have unsafe code (threat NB3). G1.5.3 argues the same for every reader of untrusted input.",
                                            ),
                                            Solution(
                                                "Test result: ten minutes of random input made none of the five readers fail.",
                                                ".github/workflows/security.yml#fuzz",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.2.6",
                                        "No script reaches the page from a case's text, or from anywhere but the built interface.",
                                        vec![
                                            Term("PG1"),
                                            Strategy(
                                                "Argument over what could bring script into the page: the interface's own code, and the content security policy each shell gives the page.",
                                                vec![
                                                    Context(
                                                        "Not argued here: a harmful npm package. It would be part of the built interface, so the content security policy would let it run. G1.6.1 argues that packages are pinned and checked for known vulnerabilities; a harmful package not yet known as one remains a risk.",
                                                    ),
                                                    Goal(
                                                        "G1.2.6.1",
                                                        "The interface puts no HTML made from data into the page, and evaluates no text as script.",
                                                        vec![
                                                            Solution(
                                                                "Test result: the interface's code uses none of the browser functions that turn text into page content.",
                                                                "ui/eslint.config.js#no-restricted-properties",
                                                            ),
                                                            Solution(
                                                                "Test result: the interface's code uses none of the other ways to put text into the page as HTML.",
                                                                "ui/eslint.config.js#no-restricted-syntax",
                                                            ),
                                                            Solution(
                                                                "Test result: the interface's code uses none of the usual ways to run text as a program.",
                                                                "ui/eslint.config.js#no-new-func",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.2.6.2",
                                                        "The desktop application's page is held to a content security policy of default-src 'self', with no unsafe-eval and no remote source.",
                                                        vec![
                                                            Term("content security policy"),
                                                            Solution(
                                                                "Test result: the desktop application's page may load and run only what comes with the application.",
                                                                ".github/scripts/check_tauri_config.py#check_csp",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.2.6.3",
                                                        "The web application is served with a content security policy and security headers that let the page run no script from another origin, and connect to nothing but its own origin and the web link.",
                                                        vec![
                                                            Context(
                                                                "Decision SD16 names the headers. The hosting sends them from one file, deploy/web/_headers.",
                                                            ),
                                                            Solution(
                                                                "Test result: the web application's security settings allow no script or connection from elsewhere.",
                                                                "deploy/web/site.test.mjs#the-header-file-holds-sd16-and-nothing-off-the-origin",
                                                            ),
                                                            Solution(
                                                                "Test result: the web application works without breaking its own security settings.",
                                                                "ui/e2e/csp.spec.ts#opening-a-case-exporting-and-dialling-the-web-link-break-no-rule-of-the-csp",
                                                            ),
                                                            Solution(
                                                                "Test result: the check made after a deployment notices a wrong version or a missing setting.",
                                                                "deploy/web/site.test.mjs#the-deployed-site-is-checked-for-its-commit-and-every-header",
                                                            ),
                                                            Solution(
                                                                "Test result: the released web application is served at its own address with every security setting.",
                                                                ".github/workflows/web.yml#deploy-production",
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.2.9",
                                        "The page can have the desktop open only a web address the open case holds, or one of the product's own.",
                                        vec![
                                            Context(
                                                "Threat NB5: the page has the desktop open an address of its choosing, or a program through a scheme.",
                                            ),
                                            Solution(
                                                "Test result: the desktop application refuses to open a web address the case does not have.",
                                                "crates/af-desktop/tests/address.rs#an_address_the_case_does_not_hold_is_refused",
                                            ),
                                            Solution(
                                                "Test result: the desktop application refuses to open anything but a web address.",
                                                "crates/af-desktop/tests/address.rs#what_is_not_a_web_address_is_refused_before_the_case_is_read",
                                            ),
                                            Solution(
                                                "Test result: the desktop application's list of its own web addresses holds only two.",
                                                "crates/af-desktop/tests/address.rs#the_products_own_addresses_are_a_fixed_list_holding_the_licence_and_the_source",
                                            ),
                                            Solution(
                                                "Test result: a link from the application's list of changes opens only when it has one of the expected forms.",
                                                "crates/af-desktop/tests/address.rs#a_changelogs_link_opens_by_its_exact_shape_and_nothing_near_it_does",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.2.10",
                                        "The desktop's window goes to no page but the interface's own.",
                                        vec![
                                            Context(
                                                "Threat NB6: a link, a form or a script takes the window to a page that looks like the application. That the window is made with the guard the tests check is held by review, and was checked once in the running application.",
                                            ),
                                            Solution(
                                                "Test result: the desktop application's window refuses to show any other page.",
                                                "crates/af-window/src/guard.rs#the_page_may_not_go_anywhere_else",
                                            ),
                                        ],
                                    ),
                                    Undeveloped(
                                        "G1.2.15",
                                        "A case file within the limits does not freeze the application.",
                                        vec![Context(
                                            "How long a file just under the limits takes to open is not measured.",
                                        )],
                                    ),
                                    Away("G1.1.3.7"),
                                    Undeveloped(
                                        "G1.2.16",
                                        "No value in a case file that the reader accepts stops the application, when the file is opened or when the case is edited, saved or exported.",
                                        vec![Context(
                                            "Before release 0.8.0 an identifier with the largest number did (advisory GHSA-cg74-rv8p-pwgj). The random input of G1.2.14 is opened, drawn, checked for problems and written, but not edited or exported.",
                                        )],
                                    ),
                                ],
                            ),
                            Challenge(
                                "A valid case file can still mislead its reader, or link to a harmful website.",
                                vec![Solution(
                                    "The threat model's residual risk of the user's files.",
                                    "docs/security/threat-model.md#b1-the-users-files",
                                )],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.2",
                        "Reading and writing a case never silently changes its meaning.",
                        vec![
                            Term("FL3"),
                            Context(
                                "A save is read back and compared with the open document before it is given out.",
                            ),
                            Solution(
                                "Test result: every sample case that can be saved reads back the same.",
                                "crates/af-api/tests/save.rs#every_sample_written_reads_back_as_itself_before_and_after_edits",
                            ),
                            Solution(
                                "Test result: a save that would change the case is noticed.",
                                "crates/af-api/src/tests.rs#bytes_that_read_back_as_another_document_are_not_given_out",
                            ),
                            Solution(
                                "Test result: text that a case file cannot hold is refused when it is entered.",
                                "crates/af-api/tests/core.rs#a_text_a_file_cannot_hold_is_refused_and_the_case_still_saves",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.3",
                        "A save is written whole or not at all, and never over a file another program changed since it was read.",
                        vec![
                            Term("FL4"),
                            Context(
                                "On the desktop a save is written beside the file and renamed over it, and refused when the file on disk is no longer the one that was read. In the browser a save is a download, which replaces no file.",
                            ),
                            Solution(
                                "Test result: saving over a file replaces all of it and leaves nothing beside it.",
                                "crates/af-files/src/lib.rs#a_file_is_written_whole_and_nothing_is_left_beside_it",
                            ),
                            Solution(
                                "Test result: a file that another program changed is not overwritten by a save.",
                                "crates/af-desktop/src/tests/saving.rs#a_file_changed_on_disk_since_it_was_opened_is_not_overwritten",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.4",
                        "Work survives a crash, and a recovery copy of other content is never restored over the case unasked.",
                        vec![
                            Context(
                                "A case that has never been saved to a file has no recovery copy.",
                            ),
                            Term("recovery copy"),
                            Term("FL5"),
                            Context("Survives: the copy is about a second behind the user's work."),
                            Solution(
                                "Test result: restoring a recovery copy gives back exactly the unsaved work.",
                                "crates/af-api/tests/recovery.rs#a_copy_of_every_sample_edited_restores_to_the_document_copied",
                            ),
                            Solution(
                                "Test result: a recovery copy of an older file is never saved over the newer one unasked.",
                                "crates/af-desktop/src/tests/copies.rs#a_copy_of_other_content_is_flagged_and_save_asks_where",
                            ),
                            Solution(
                                "Test result: after a crash, the web application offers the unsaved work and Undo takes it back.",
                                "ui/e2e/recovery.spec.ts#a-copy-a-crash-left-is-offered-on-open-restore-makes-one-change-that-undo-takes-back",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.5",
                        "The page cannot have the desktop read or write a path of its choosing.",
                        vec![
                            Term("FL7"),
                            Term("TM2"),
                            Solution(
                                "Test result: no command the page can use asks for the place of a file, apart from listed exceptions.",
                                "crates/af-desktop/tests/commands.rs#no_command_takes_a_path_from_the_page",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.7",
                        "The project puts only its own builds on the web application's two addresses.",
                        vec![
                            Term("BS1"),
                            Context(
                                "The web application has two origins: daily.assurance-forge.com, live since 12 December 2026, serves the daily build, and app.assurance-forge.com, live since release 0.5.0, the released one (decision SD20). A browser keeps the storage of each origin apart from every other's (A2). A site served from the same address could read the copies.",
                            ),
                            Solution(
                                "Test result: the project's own files let only the approved steps put a new version on the web application's addresses.",
                                "crates/xtask/tests/web_hosting.rs#the_hosting_holds_the_decisions_of_5_and_8_december",
                            ),
                            Solution(
                                "Test result: the released web application is served at its own address with every security setting.",
                                ".github/workflows/web.yml#deploy-production",
                            ),
                            Challenge(
                                "That an origin serves only this build is checked at each deploy, not between deploys. Someone with access to the hosting account could put up another version.",
                                vec![Solution(
                                    "The threat model's row BS1, which says what is not checked.",
                                    "docs/security/threat-model.md#b7-browser-storage",
                                )],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.8",
                        "An export a user gives away runs no script from a case's text in its reader's browser.",
                        vec![
                            Context(
                                "Threats EX1, EX2 and EX5: a case's text ends the data block of an interactive page, a location becomes a link that runs script, or an SVG gains markup or script.",
                            ),
                            Solution(
                                "Test result: text in a case cannot become a script in an exported interactive page.",
                                "crates/af-export/tests/page.rs#a_cases_text_cannot_end_the_data_block_or_open_a_comment_in_it",
                            ),
                            Solution(
                                "Test result: text in a case cannot become a script in an exported picture.",
                                "crates/af-layout/src/svg.rs#text_and_attributes_are_escaped_and_characters_xml_forbids_left_out",
                            ),
                            Solution(
                                "Test result: in an exported page, an address that could run something is not a link.",
                                "ui/src/viewer/locations.test.ts#is-text-when-its-scheme-runs-or-embeds-something-or-is-not-one-of-the-three",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.11",
                        "The page cannot name a file for the desktop to change when it connects an AI tool.",
                        vec![
                            Context(
                                "Threat NB8: a script in the page has the desktop change another program's settings. What remains: such a script could connect or disconnect af-mcp without the user's confirmation; what an agent then reads is still asked.",
                            ),
                            Solution(
                                "Test result: no command the page can use asks for the place of a file, apart from listed exceptions.",
                                "crates/af-desktop/tests/commands.rs#no_command_takes_a_path_from_the_page",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.2.12",
                        "What the web application keeps of a case in the browser is limited, and the user is told how to remove it.",
                        vec![
                            Context(
                                "Threat BS3: someone else who uses the same browser profile finds copies of a case. What remains: they can open the copies still kept, and a recovery copy set aside because it could not be read is never deleted by the application.",
                            ),
                            Solution(
                                "Test result: the web application remembers ten recent files at most.",
                                "ui/src/core/webRecent.test.ts#keeps-the-latest-ten-and-names-the-rest-to-drop",
                            ),
                            Solution(
                                "Test result: the web application removes its recovery copy once the work is saved or given up.",
                                "ui/src/core/webRecovery.test.ts#removes-the-copy-of-changes-given-up-or-saved",
                            ),
                            Solution(
                                "The guide's section on removing what the application keeps.",
                                "docs/security/guide.md#removing-what-the-application-keeps",
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.2.17",
                        "No review report that the reader accepts causes later review work to be lost.",
                        vec![Context(
                            "Threat FL6. Before release 0.8.0 a report whose counters were at the largest number could (advisory GHSA-xfcc-2xjx-6hc9). A report with a number above 999,999,999 is now refused.",
                        )],
                    ),
                    Undeveloped(
                        "G1.2.18",
                        "A malformed or hostile pattern file or GSN Metamodel file does not harm the user's computer or other files.",
                        vec![Context(
                            "Malformed, hostile and harm are as for a case file (G1.2.13). A pattern file is read when it is only listed in the pattern library. Before release 0.8.0 a pattern file could hold the application for over a minute (advisory GHSA-6pgw-4gq8-798m).",
                        )],
                    ),
                ],
            ),
        ],
    )
}

/// G1.3, the agents' boundaries: B4, B5 and B6.
fn agents() -> Node {
    Goal(
        "G1.3",
        "An agent connected over MCP acts only within the access the user gave it.",
        vec![
            Away("A1"),
            Assumption(
                "The user's agent, and the model it reaches, are the user's own and outside Assurance Forge, which calls no AI provider and holds no key.",
            ),
            Term("agent"),
            Term("af-mcp"),
            Context(
                "Two limits: a case's text can still mislead the user's agent (Ch4), which the maintainer accepted in writing; and a process of the user's that holds the token and forges a granted client's name gets that client's grants (Ch5), which the security policy puts out of scope.",
            ),
            Strategy(
                "Argument over the threat model's boundaries an agent meets: af-mcp on stdio and the folders allowed to it (B4), af-link to the desktop (B5), and the web link to the page (B6).",
                vec![
                    Goal(
                        "G1.3.1",
                        "On a file, af-mcp opens a case only inside a folder the user allowed, and no symbolic link or junction leads it to read or write outside one.",
                        vec![
                            Context(
                                "A link that stays inside an allowed folder is followed. A hard link inside one, to a file outside, is read as a file of the folder.",
                            ),
                            Context(
                                "Threats MC1 and MC2: an agent reads outside the allowed folders, by a path or a link, or writes outside them through a link put in place after the check.",
                            ),
                            Term("MF3"),
                            Context(
                                "On a file: af-mcp reads the case from the disk, with no application open.",
                            ),
                            Solution(
                                "Test result: an agent cannot open a case outside the folders the user allowed.",
                                "crates/af-mcp/tests/stdio.rs#a_path_out_of_the_allowed_folders_is_refused",
                            ),
                            Solution(
                                "Test result: a review report is not written outside the allowed folders.",
                                "crates/af-mcp/tests/stdio.rs#a_report_is_not_written_through_a_folder_linked_out",
                            ),
                            Solution(
                                "Test result: saving to a name that is a link leaves the linked file alone.",
                                "crates/af-files/src/lib.rs#a_link_is_replaced_not_written_through",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.2",
                        "On a file, af-mcp never writes the case.",
                        vec![
                            Term("MC3"),
                            Term("MF7"),
                            Solution(
                                "Test result: when the agent program works on a file, nothing an agent calls changes the case.",
                                "crates/af-mcp/tests/stdio.rs#no_sequence_of_af_mcps_tools_on_a_file_changes_the_case",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.3",
                        "An agent's arguments are read strictly and bounded.",
                        vec![
                            Context(
                                "Threats MC6 and MC7: a wrong argument is taken as success, or a request without a bound wears the agent or af-mcp down.",
                            ),
                            Context(
                                "Strictly and bounded: an unknown or wrong argument is refused, not ignored, and a limit over its cap is refused, not cut down.",
                            ),
                            Solution(
                                "Test result: every tool an agent can call says exactly which inputs it takes.",
                                "crates/af-agent/tests/tools.rs#every_tool_takes_a_closed_object_and_answers_one",
                            ),
                            Solution(
                                "Test result: an agent that asks for more than the limit is refused.",
                                "crates/af-agent/tests/tools.rs#limits_over_their_caps_are_refused_not_cut_down",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.4",
                        "A case's text reaches an agent only in the fields that carry it.",
                        vec![
                            Context(
                                "Threats MC5 and MC10: a case's text written to mislead steers the agent through the server's own words, or af-mcp's log carries it.",
                            ),
                            Context(
                                "Decisions MF10 and MF12: no description, instruction or refusal carries a case's text, and nor does af-mcp's log.",
                            ),
                            Solution(
                                "Test result: text from a case reaches an agent only where case text is expected.",
                                "crates/af-mcp/tests/stdio.rs#a_cases_text_comes_back_only_in_the_fields_that_carry_it",
                            ),
                            Solution(
                                "Test result: an agent cannot write a false line into the log.",
                                "crates/af-mcp/tests/stdio.rs#a_tool_name_cannot_forge_a_line_of_the_log",
                            ),
                            Challenge(
                                "Assurance Forge cannot stop a case's text from misleading the user's agent, nor what the agent does with its other tools.",
                                vec![Solution(
                                    "The threat model's residual risk of the agent's boundary.",
                                    "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
                                )],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.5",
                        "Only a process of the user's that holds the token connects to the desktop application over af-link.",
                        vec![
                            Term("af-link"),
                            Context(
                                "Threats LK1, LK2 and LK10: another user's process, a remote one or one without the token connects, or another account reads the token.",
                            ),
                            Solution(
                                "Test result: a program without the right key cannot connect to the desktop application.",
                                "crates/af-link/tests/link.rs#a_wrong_token_or_another_instance_is_not_let_in",
                            ),
                            Solution(
                                "Test result: the whole key is compared, not a part of it.",
                                "crates/af-link/tests/link.rs#a_token_is_compared_whole",
                            ),
                            Solution(
                                "Test result: on Windows, no other user can reach the connection and its key.",
                                "crates/af-link/tests/link.rs#the_pipe_and_the_record_are_the_users_alone",
                            ),
                            Solution(
                                "Test result: on Windows, the connection for agents refuses other computers.",
                                "crates/af-link/tests/link.rs#a_remote_client_is_rejected",
                            ),
                            Solution(
                                "Test result: on Linux and macOS, only the user can reach the connection and its key.",
                                "crates/af-link/tests/link.rs#the_folder_the_record_and_the_socket_are_the_users_alone",
                            ),
                            Challenge(
                                "A client is named by its MCP clientInfo, which is not authenticated: a process of the user's that holds the token and forges a granted client's name gets that client's grants.",
                                vec![Solution(
                                    "The threat model's row LK3, which puts such a process out of scope under the security policy.",
                                    "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
                                )],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.6",
                        "In the application, an agent reads a case and files into its review only as the user grants.",
                        vec![
                            Term("grant"),
                            Context(
                                "Threats LK4 and LK5: an agent reads the case before the user lets it, or files or changes something without the user's leave.",
                            ),
                            Context(
                                "Decisions DL5 to DL7: Agents (MCP) is off until the user turns it on, reading and filing are asked apart, for each client, and turning it off ends what was granted for the session.",
                            ),
                            Solution(
                                "Test result: in the desktop application, an agent reads and files only what the user allows.",
                                "crates/af-desktop/tests/link.rs#an_agent_reads_and_files_only_as_the_user_lets_it",
                            ),
                            Solution(
                                "Test result: a permission to file findings is asked for separately and holds for one AI tool only.",
                                "crates/af-agent/tests/grants.rs#filing_is_asked_apart_and_always_is_kept_for_the_client",
                            ),
                            Solution(
                                "Test result: turning agents off stops listening for them and withdraws the permission to read.",
                                "crates/af-desktop/tests/link.rs#turned_off_the_link_stops_and_what_was_granted_goes",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.7",
                        "A connection that never greets, too many at once, or a line without end cannot wear the desktop application down over af-link, and a change is never sent twice.",
                        vec![
                            Term("af-link"),
                            Context(
                                "Threats LK7 and LK8: a change is made twice when the link drops, or the application is worn down by a connection that never greets, by many at once, or by a line without end.",
                            ),
                            Solution(
                                "Test result: a connection that says nothing is closed.",
                                "crates/af-link/tests/link.rs#a_connection_that_never_greets_is_closed_in_time_and_told",
                            ),
                            Solution(
                                "Test result: too many connections at once are refused.",
                                "crates/af-link/tests/link.rs#one_connection_more_than_the_limit_is_closed_unread_and_told",
                            ),
                            Solution(
                                "Test result: a message over the size limit closes the connection.",
                                "crates/af-link/tests/link.rs#a_line_of_the_limit_is_read_and_one_longer_closes_the_connection",
                            ),
                            Solution(
                                "Test result: a change is never sent twice when the connection breaks.",
                                "crates/af-mcp/tests/stdio.rs#a_read_is_tried_again_and_a_change_is_never_sent_twice",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.8",
                        "Over the web link, only a page of an allowed origin that proves the pairing code reaches af-mcp, and the grants hold there too.",
                        vec![
                            Term("web link"),
                            Term("pairing code"),
                            Context(
                                "Threats WB1 to WB8: among them another website's page, a program that claims an allowed origin or takes the port first, and a code that stays good.",
                            ),
                            Context(
                                "Decision SD20 puts the web link in 1.0 only if its plan is decided by mid-January 2027. Three choices of the plan are built and still marked proposed: where and when af-mcp listens (WL4), that a paired page answers first (WL7), and how the browser's own question is told (WL10).",
                            ),
                            Solution(
                                "Test result: another web site cannot connect to the agent program.",
                                "crates/af-mcp/tests/web.rs#only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in",
                            ),
                            Solution(
                                "Test result: a released agent program accepts only the project's two web addresses.",
                                "crates/af-mcp/src/web.rs#a_released_af_mcp_lets_in_only_the_deployed_sites",
                            ),
                            Solution(
                                "Test result: a wrong pairing code is refused, and five wrong tries end the code.",
                                "crates/af-mcp/tests/web.rs#a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped",
                            ),
                            Solution(
                                "Test result: a pairing code that is not used in time stops working.",
                                "crates/af-mcp/tests/web.rs#a_code_no_page_used_in_time_expires",
                            ),
                            Solution(
                                "Test result: the agent program listens for the web application only after pairing.",
                                "crates/af-mcp/tests/web.rs#nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused",
                            ),
                            Solution(
                                "Test result: in the web application, an agent reads and files only what the user allows.",
                                "crates/af-mcp/tests/web.rs#the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing",
                            ),
                            Solution(
                                "Test result: too many unfinished connections to the agent program are refused.",
                                "crates/af-mcp/tests/web.rs#four_handshakes_are_held_at_once_and_a_fifth_closed_unread",
                            ),
                            Challenge(
                                "The web link is not encrypted: it is ws://, not wss://, which ASVS 5.0 asks for in its requirements 4.4.1, 12.3.1 and 12.3.3. The maintainer accepted this in writing on 14 December 2026.",
                                vec![Solution(
                                    "The threat model's rows of the web link and its residual risk.",
                                    "docs/security/threat-model.md#b6-af-mcp-and-the-page-over-the-web-link",
                                )],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.9",
                        "af-mcp reads a file the case cites only inside the folders the user allowed.",
                        vec![
                            Context(
                                "Threats MC11 and MC16: the location a case cites leads out of the allowed folders, or to another computer.",
                            ),
                            Solution(
                                "Test result: an agent cannot read a cited file outside the allowed folders.",
                                "crates/af-mcp/tests/cited_file.rs#a_way_out_of_the_allowed_folders_is_refused",
                            ),
                            Solution(
                                "Test result: on Windows, a link to another computer is refused before it is followed.",
                                "crates/af-mcp/tests/cited_file.rs#a_link_to_another_computers_share_is_refused_before_it_is_followed",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.10",
                        "In the application, an agent reads the files a case cites only once the user allows it, asked apart from reading the case.",
                        vec![
                            Context(
                                "Threats LK12 and MC14: reading the case is taken as leave to read its files, or a case from someone else cites a sensitive file. On a file, without the application, the folders the user allowed are the consent.",
                            ),
                            Solution(
                                "Test result: a permission to read cited files is asked for separately and ends with the case.",
                                "crates/af-agent/tests/grants.rs#reading_cited_files_is_asked_apart_and_never_kept_beyond_the_case",
                            ),
                            Solution(
                                "Test result: in the desktop application, cited files are read only after the user allows it.",
                                "crates/af-mcp/tests/cited_file.rs#over_the_desktop_link_the_user_is_asked_once_and_af_mcp_reads_inside_its_folders",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.11",
                        "A cited file reaches an agent only as text, within a size limit, and marked as the case's content.",
                        vec![
                            Context(
                                "Threats MC12, MC13 and MC15: a cited file is too large, attacks a parser, or is written to mislead the agent. That the agent then treats the text as content is not claimed (Ch4).",
                            ),
                            Solution(
                                "Test result: a cited file that is missing, too large or not text is refused.",
                                "crates/af-mcp/tests/cited_file.rs#a_file_missing_too_large_or_not_text_is_refused",
                            ),
                            Solution(
                                "Test result: a cited text file reaches the agent as content of the case.",
                                "crates/af-mcp/tests/cited_file.rs#a_text_file_a_solution_or_a_context_cites_is_read_as_data",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.12",
                        "An agent saves a case only once the user allows it, and writes only what the user accepted.",
                        vec![
                            Context(
                                "Threat LK11: an agent writes the user's files without their leave, or what they did not accept. Only the desktop application lets an agent save.",
                            ),
                            Solution(
                                "Test result: a permission to save is asked for separately and ends with the case.",
                                "crates/af-agent/tests/grants.rs#saving_is_asked_apart_and_never_kept_beyond_the_case",
                            ),
                            Solution(
                                "Test result: an agent's save writes only what the user has accepted.",
                                "crates/af-desktop/tests/link.rs#an_agent_saves_what_the_user_accepted_once_they_allow_it",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.3.13",
                        "af-mcp connects only to an application that answers for its own record, and chooses none when several run.",
                        vec![
                            Context(
                                "Threat LK6: af-mcp talks to a stale record, a reused process id, or the wrong one of several applications.",
                            ),
                            Solution(
                                "Test result: the agent program connects only to an application that is really running.",
                                "crates/af-link/tests/link.rs#find_takes_the_one_that_answers_and_removes_records_that_do_not",
                            ),
                            Solution(
                                "Test result: when several applications run, the agent program does not choose one.",
                                "crates/af-link/tests/link.rs#several_applications_are_counted_and_none_chosen",
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
}

/// G1.4, human accountability.
fn accountability() -> Node {
    Goal(
        "G1.4",
        "AI-assisted engineering preserves human accountability, and its limitations are documented for the user.",
        vec![
            Term("proposal"),
            Context(
                "Limitations: what an agent's findings and proposals are, and are not, and what leaves the computer when an agent reads a case.",
            ),
            Strategy(
                "Argument over human accountability when an agent works on a case, and over the limitations documented for the user.",
                vec![
                    Goal(
                        "G1.4.7",
                        "A person stays accountable for the case when an agent works on it.",
                        vec![
                            Context(
                                "Accountable: a person decides every change to the case, and can tell afterwards what an agent filed from what a person did. Which person accepted a change is not claimed.",
                            ),
                            Context(
                                "Not claimed: that the person judges what they accept. Someone may accept an agent's proposal without reading it. The application shows what a proposal would change before it is accepted; the rest is a residual risk that lies with the user.",
                            ),
                            Strategy(
                                "Argument over who may accept, what changes the case, how an agent's work is told apart from a person's, and what is recorded.",
                                vec![
                                    Context(
                                        "The approval boundaries, each with its decision and tests, are indexed in docs/security/releases/1.0.md, under \"Permissions and approval boundaries\". Those on what an agent may read and file are argued in Agents (G1.3).",
                                    ),
                                    Goal(
                                        "G1.4.1",
                                        "No agent accepts, rejects or applies a proposal.",
                                        vec![
                                            Context(
                                                "Decisions RA10 and DL9: only the user accepts, no MCP tool does, and a proposal holds no Undo, Redo, Restore or Accept.",
                                            ),
                                            Solution(
                                                "Test result: no tool lets an agent accept, reject or apply a proposal.",
                                                "crates/af-agent/tests/tools.rs#the_tool_list_is_held",
                                            ),
                                            Solution(
                                                "Test result: a proposal cannot hold an action that belongs to the user.",
                                                "crates/af-review/tests/proposals.rs#pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.4.2",
                                        "A proposal changes the case only when the user accepts it.",
                                        vec![
                                            Context(
                                                "A proposal here is a person's, or one an agent filed. Previewed and closed, it leaves the case as it was. Whether it is a good one is the user's to judge: the application shows what it would change.",
                                            ),
                                            Solution(
                                                "Test result: a person's proposal changes the case only when it is accepted.",
                                                "ui/e2e/proposal-boundary.spec.ts#a-persons-proposal-previewed-and-closed-leaves-the-case-as-it-was-and-only-accept-applies-it",
                                            ),
                                            Solution(
                                                "Test result: an agent's proposal changes the case only when the user accepts it.",
                                                "ui/e2e/proposal-boundary.spec.ts#a-proposal-an-agent-filed-previewed-and-closed-leaves-the-case-as-it-was-and-only-accept-applies-it",
                                            ),
                                            Solution(
                                                "Test result: an agent that only tries out a proposal files nothing.",
                                                "crates/af-desktop/tests/link.rs#a_preview_is_a_read_and_files_nothing",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.4.3",
                                        "What an agent filed is told apart from what a person filed, and what it found in a case that has since changed is not filed as if it had not.",
                                        vec![
                                            Context(
                                                "A finding or a mark made from an earlier state is refused. A proposal is made against the case as it is now, or refused when a change since touched what it names.",
                                            ),
                                            Context(
                                                "Threats MC8 and MC9: an agent files against a case that has changed since it read it, or what it filed cannot be told from a person's.",
                                            ),
                                            Context(
                                                "Decisions MF8 and MF13: each filing names the agent's client, and carries the state of the case it was made from.",
                                            ),
                                            Solution(
                                                "Test result: a saved review says which AI tool filed a finding.",
                                                "crates/af-review/tests/reports.rs#mf8_a_findings_client_is_kept",
                                            ),
                                            Solution(
                                                "Test result: a finding is marked with the AI tool that filed it.",
                                                "crates/af-api/tests/agent.rs#a_finding_is_filed_from_its_packet_with_its_client_and_checked_against_it",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.4.4",
                                        "On the desktop, what agents were allowed and what they filed is recorded where the user can audit it, without a case's text.",
                                        vec![
                                            Context(
                                                "Not recorded: an agent's reads, of which the application shows the last 20 until it is closed. The log has a largest size, after which the oldest part goes. The web application keeps no log.",
                                            ),
                                            Term("LK9"),
                                            Context(
                                                "Recorded, by decision SD13: Agents (MCP) turned on or off, connections, grants and filings.",
                                            ),
                                            Solution(
                                                "Test result: turning agents on and off is written to the security log.",
                                                "crates/af-desktop/tests/link.rs#agents_turned_on_and_off_are_logged",
                                            ),
                                            Solution(
                                                "Test result: what an agent was allowed and what it filed is logged, without the case's text.",
                                                "crates/af-desktop/tests/link.rs#grants_and_filings_are_logged_without_the_cases_text",
                                            ),
                                            Solution(
                                                "Test result: the agent program logs each call and each refusal, and never its key.",
                                                "crates/af-mcp/tests/stdio.rs#af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token",
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.4.8",
                        "The limitations of an agent's work are documented for the user.",
                        vec![Strategy(
                            "Argument over the known limitations written down, and over what the user's guide says.",
                            vec![
                                Goal(
                                    "G1.4.5",
                                    "The AI risks and known limitations are documented.",
                                    vec![Solution(
                                        "The AI risks and known limitations, in the OWASP self-assessment.",
                                        "docs/security/owasp.md#ai-risks-and-known-limitations",
                                    )],
                                ),
                                Goal(
                                    "G1.4.6",
                                    "The user is told what an agent can and cannot do, and how to remove what the application keeps.",
                                    vec![
                                        Context(
                                            "Told in the installation, configuration and security guide.",
                                        ),
                                        Solution(
                                            "The guide's section on the grants an agent asks for.",
                                            "docs/security/guide.md#the-grants",
                                        ),
                                        Solution(
                                            "The guide's section on what an agent's review is, and is not.",
                                            "docs/security/guide.md#what-an-agents-review-is-and-is-not",
                                        ),
                                        Solution(
                                            "The guide's section on removing what the application keeps.",
                                            "docs/security/guide.md#removing-what-the-application-keeps",
                                        ),
                                        Challenge(
                                            "No one has yet followed the guide from download to removal on an account that never ran the application.",
                                            vec![Solution(
                                                "The plan's step for the guide, still open for this check.",
                                                "docs/roadmap/security-1-0.md#steps",
                                            )],
                                        ),
                                    ],
                                ),
                            ],
                        )],
                    ),
                ],
            ),
            Challenge(
                "Nothing evaluates how well an agent reviews or proposes. The evaluation suite issue #712 asks for comes after 1.0.",
                vec![Solution(
                    "The plan's list of what comes after 1.0.",
                    "docs/roadmap/security-1-0.md#after-10",
                )],
            ),
        ],
    )
}

/// G1.5, how the software is made.
fn development() -> Node {
    Goal(
        "G1.5",
        "The software has been developed and verified using appropriate secure development practices.",
        vec![
            Context(
                "Appropriate: every requirement of OWASP ASVS 5.0 Level 2 that applies is met or accepted in writing, and every practice of NIST SSDF 1.1 is met, or its gap is recorded and accepted in writing.",
            ),
            Context(
                "NIST SSDF 1.1 is met in part: 6 of its 19 practices are assessed as partly met, among them protecting the code (PS.1), reviewing the design (PW.2) and reviewing the code (PW.7). The assessment G1.5.1 cites names each gap.",
            ),
            Strategy(
                "Argument over the security requirements assessed, the checks on each change to main, the checks run on a schedule, and how the build that ships is hardened.",
                vec![
                    Term("TM1"),
                    Goal(
                        "G1.5.1",
                        "The applicable security requirements are identified and assessed.",
                        vec![
                            Context(
                                "The requirements: ASVS 5.0 Level 2, requirement by requirement, and NIST SSDF 1.1, by practice.",
                            ),
                            Solution(
                                "The ASVS 5.0 Level 2 assessment, one row for each of its 253 requirements.",
                                "docs/security/asvs-5-l2.md#the-count",
                            ),
                            Solution(
                                "The NIST SSDF 1.1 assessment by practice.",
                                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.2",
                        "Every change to the Rust and TypeScript code is analysed for security defects before it reaches main.",
                        vec![
                            Context(
                                "Analysed: CodeQL must have run to its end. A finding does not stop the change; a person decides on each finding.",
                            ),
                            Solution(
                                "Test result: the project's code was analysed for security mistakes.",
                                ".github/workflows/security.yml#codeql",
                            ),
                            Solution(
                                "The list of what is checked, and which checks the ruleset requires.",
                                "docs/security/owasp.md#what-is-checked-and-where",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.3",
                        "The readers of untrusted input are fuzzed under AddressSanitizer.",
                        vec![
                            Term("NB3"),
                            Context(
                                "The readers: of a case file, a review report, a recovery copy, af-mcp's arguments and af-link's lines.",
                            ),
                            Solution(
                                "Test result: ten minutes of random input made none of the five readers fail.",
                                ".github/workflows/security.yml#fuzz",
                            ),
                            Solution(
                                "Test result: the random-input tests are ready to run, and the known inputs pass.",
                                ".github/workflows/security.yml#fuzz-targets",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.4",
                        "A test-only switch acts only in the build for the tests, never in what ships.",
                        vec![
                            Term("PG5"),
                            Term("TM3"),
                            Solution(
                                "Test result: the built interface has none of the switches made for the tests.",
                                "ui/scripts/check-dist.mjs#switchesIn",
                            ),
                            Solution(
                                "Test result: the desktop application and the agent program ignore the settings made for the tests.",
                                "crates/af-link/tests/test_variables.rs#the_release_build_reads_no_test_variable",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.5",
                        "A release build of the desktop application cannot load the development server, has no devtools, and holds its page to a strict content security policy.",
                        vec![
                            Term("content security policy"),
                            Term("PG4"),
                            Context(
                                "Strict, by decision SD15: default-src 'self', with form-action, base-uri and frame-ancestors at 'none'.",
                            ),
                            Context(
                                "The running release build is checked on Windows alone; macOS and Linux are sent the same policy and built with the same features.",
                            ),
                            Solution(
                                "Test result: on Windows, a release build keeps its page locked down while it runs.",
                                ".github/workflows/ci.yml#desktop",
                            ),
                            Solution(
                                "Test result: a weaker policy for the desktop application's page would be noticed.",
                                ".github/scripts/test_check_tauri_config.py#test_a_policy_without_each_directive_at_none_is_refused",
                            ),
                            Solution(
                                "Test result: turning on developer tools in a release would be noticed.",
                                ".github/scripts/test_check_tauri_config.py#test_a_manifest_that_turns_devtools_on_is_refused",
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.5.6",
                        "Each practice of NIST SSDF 1.1 not met in full has its gap accepted in writing.",
                        vec![Context(
                            "The gaps are recorded in the assessment. Proposed but not yet accepted: no security training programme (SS1). Looking for the cause behind each security fault began on 25 December 2026, and is met in part until a release has followed it.",
                        )],
                    ),
                    Goal(
                        "G1.5.7",
                        "The known risks of AI and MCP applications are assessed for Assurance Forge.",
                        vec![
                            Context(
                                "The result for the OWASP MCP Top 10: 3 risks met, 2 met in part, 4 accepted in writing and 1 not applicable.",
                            ),
                            Solution(
                                "The assessment against the OWASP Top 10 for LLM Applications.",
                                "docs/security/owasp.md#owasp-top-10-for-llm-applications-2025",
                            ),
                            Solution(
                                "The assessment against the OWASP MCP Top 10.",
                                "docs/security/owasp.md#owasp-mcp-top-10-by-risk",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.8",
                        "The maturity of the project's security practices is assessed.",
                        vec![
                            Context(
                                "The result for OWASP SAMM 2, on its levels 0 to 3: level 1 in every practice that applies but Education and guidance, which is at 0.",
                            ),
                            Solution(
                                "The assessment against OWASP SAMM 2.",
                                "docs/security/owasp.md#samm-2-where-the-project-stands",
                            ),
                        ],
                    ),
                ],
            ),
            Challenge(
                "ASVS 5.0 Level 2 is not met in full: 0 requirements are not yet met and 0 partly, 11 are accepted in writing.",
                vec![Solution(
                    "Where the ASVS assessment's gaps go.",
                    "docs/security/asvs-5-l2.md#where-the-gaps-go",
                )],
            ),
            Challenge(
                "No independent security assessment or penetration test has been made; it comes after 1.0.",
                vec![Solution(
                    "The plan's list of what comes after 1.0.",
                    "docs/roadmap/security-1-0.md#after-10",
                )],
            ),
        ],
    )
}

/// G1.6, what the software is made of: boundaries B10 and B11.
fn supply_chain() -> Node {
    Goal(
        "G1.6",
        "Software dependencies and release artifacts are appropriately controlled.",
        vec![
            Strategy(
                "Argument over the threat model's boundaries of what the software is made of and how it ships: dependencies, DATUM and the catalogue (B10), the build and release path (B11), and the hosting of the web application (B8).",
                vec![
                    Goal(
                        "G1.6.8",
                        "Software dependencies are appropriately controlled.",
                        vec![
                            Context(
                                "Appropriately controlled, for a dependency: pinned to a version, checked for known vulnerabilities on every change, and listed in a software bill of materials.",
                            ),
                            Strategy(
                                "Argument over the dependencies of the software, the catalogue it carries, and the actions that build it.",
                                vec![
                                    Goal(
                                        "G1.6.1",
                                        "Every crate and npm package that Assurance Forge is built with is pinned in a lockfile and checked for known vulnerabilities on every change.",
                                        vec![
                                            Context(
                                                "Threats DE1 and DE2: a vulnerable, unmaintained or substituted crate or npm package.",
                                            ),
                                            Context(
                                                "A crate's licence and source are checked on every change too.",
                                            ),
                                            Solution(
                                                "Test result: no Rust library with a known vulnerability is used.",
                                                ".github/workflows/security.yml#cargo-deny",
                                            ),
                                            Solution(
                                                "Test result: every Rust library comes from the official library site.",
                                                "deny.toml#sources",
                                            ),
                                            Solution(
                                                "Test result: no library with an unexplained known vulnerability is used.",
                                                ".github/workflows/security.yml#osv-scanner",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.2",
                                        "A software bill of materials is made on every run of the Security workflow.",
                                        vec![
                                            Term("software bill of materials"),
                                            Solution(
                                                "Test result: a list of all the parts the software is made of was made.",
                                                ".github/workflows/security.yml#sbom",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.3",
                                        "The SCCG catalogue the review checks against is the one of its pinned version.",
                                        vec![
                                            Term("DE3"),
                                            Context(
                                                "It is built in from its release, and checked as the catalogue's contract requires.",
                                            ),
                                            Solution(
                                                "Test result: the review guidelines built into the application are the intended version.",
                                                "crates/af-sccg/tests/catalogue.rs#sg1_the_built_in_catalogue_is_the_pinned_release",
                                            ),
                                            Solution(
                                                "Test result: damaged review guidelines, or ones in an unknown format, are refused.",
                                                "crates/af-sccg/tests/catalogue.rs#sg2_each_check_refuses_what_it_is_for",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.10",
                                        "The GitHub Actions the workflows use are pinned to commits.",
                                        vec![
                                            Context(
                                                "Threat DE4: an action changes under CI. A test refuses an action that is not pinned; for a change to a workflow alone, its job is not one a merge waits for.",
                                            ),
                                            Solution(
                                                "Test result: every outside step in the project's automation is fixed to one exact version.",
                                                "crates/xtask/tests/workflows.rs#every_action_a_workflow_uses_is_pinned_to_a_commit",
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Goal(
                        "G1.6.9",
                        "Release artifacts are appropriately controlled.",
                        vec![
                            Context(
                                "Appropriately controlled, for a release artifact: built in CI from its tag so that a download can be checked against the build, holding no secret, and changing or adding nothing on the user's computer that it does not state.",
                            ),
                            Strategy(
                                "Argument over what a release artifact holds, how it is built, and how the web application is deployed.",
                                vec![
                                    Goal(
                                        "G1.6.4",
                                        "No secret is in the repository or its history.",
                                        vec![
                                            Term("RL1"),
                                            Solution(
                                                "Test result: no password or key was found in the project's files or their history.",
                                                ".github/workflows/security.yml#gitleaks",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.5",
                                        "The installers are set up so that the application does not update itself.",
                                        vec![
                                            Context(
                                                "Threat RL4: someone who takes over an automatic update could replace the application on every user's computer. Without one, a new version is installed only when the user chooses to.",
                                            ),
                                            Solution(
                                                "Test result: the installers have no update channel and claim only their own file type.",
                                                ".github/scripts/check_tauri_config.py#check_packages",
                                            ),
                                            Challenge(
                                                "Without automatic updates, a user who does not hear of a new release keeps running a version with known faults.",
                                                vec![Solution(
                                                    "The security guide on installing, which says that the application does not tell of a new release.",
                                                    "docs/security/guide.md#installing",
                                                )],
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.12",
                                        "The installers are set up to claim no file type but .sacm.",
                                        vec![
                                            Context(
                                                "Threat RL5, its first part: a package claims another tool's files.",
                                            ),
                                            Solution(
                                                "Test result: the installers have no update channel and claim only their own file type.",
                                                ".github/scripts/check_tauri_config.py#check_packages",
                                            ),
                                            Solution(
                                                "Test result: the Windows installer's steps for file types are set up for .sacm.",
                                                "crates/af-desktop/tests/packaging.rs#the_nsis_hooks_are_wired_and_name_the_sacm_association",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.13",
                                        "Removing the application on Windows leaves what opened .sacm files as it was before.",
                                        vec![
                                            Context(
                                                "Threat RL5, its second part: a package leaves another tool's file associations changed.",
                                            ),
                                            Context(
                                                "What opened .sacm files: the program set for .sacm in the user's own file type settings, held there as plain text. A choice made with Windows' \"Always use this app\" is kept elsewhere, and is not covered.",
                                            ),
                                            Solution(
                                                "Test result: installing and removing the application on Windows leaves what opened .sacm files as it was.",
                                                "crates/af-desktop/packaging/association-cycle.ps1#Assert-Left",
                                            ),
                                        ],
                                    ),
                                    Undeveloped(
                                        "G1.6.14",
                                        "Removing the application on macOS and Linux leaves what opened .sacm files as it was before.",
                                        vec![],
                                    ),
                                    Goal(
                                        "G1.6.6",
                                        "The plugin and the bundle give an agent no tools but af-mcp's.",
                                        vec![
                                            Context(
                                                "The plugin is af-mcp packed for Claude Code, with skills and a reviewing agent that use its tools. The bundle is af-mcp packed for Claude Desktop.",
                                            ),
                                            Term("RL6"),
                                            Solution(
                                                "Test result: the reviewing agent in the plugin may only read a case and file findings.",
                                                "crates/af-mcp/tests/distribution.rs#the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools",
                                            ),
                                            Solution(
                                                "Test result: a plugin that gives an agent more than the agent program's tools would be noticed.",
                                                "crates/xtask/src/distribution.rs#a_plugin_that_breaks_the_reference_or_its_rules_is_refused",
                                            ),
                                            Solution(
                                                "Test result: the bundle for Claude Desktop starts the agent program and offers only its tools.",
                                                "crates/af-mcp/tests/distribution.rs#the_bundles_manifest_launches_af_mcp_which_answers_initialize_and_tools_list",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.7",
                                        "Each release artifact is built in CI from its tag, and can be checked against what CI built.",
                                        vec![
                                            Term("software bill of materials"),
                                            Term("RL3"),
                                            Context(
                                                "Checked with: a SHA-256 checksum and GitHub's artifact attestation for each file, and a software bill of materials for each package and each file that holds af-mcp (decisions SD18 and SD19). In use since release 0.4.0-alpha.1. The web application is built and attested by a workflow of its own.",
                                            ),
                                            Solution(
                                                "Test result: each installer was built from exactly the released version of the files.",
                                                ".github/workflows/release.yml#build",
                                            ),
                                            Solution(
                                                "Test result: every file of the release has a checksum that was read back and fits.",
                                                ".github/workflows/release.yml#assemble",
                                            ),
                                            Solution(
                                                "Test result: every file of the release has a signed proof of where it was built.",
                                                ".github/workflows/release.yml#release",
                                            ),
                                            Solution(
                                                "Test result: a release with a missing file, or whose files and checksums do not match, is refused.",
                                                "ui/scripts/release.test.mjs#a-release-missing-a-file-or-with-a-file-sha256sums-does-not-hold-or-one-it-holds-not-there-is-refused",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.11",
                                        "In the workflows, only the deploy jobs are given the host's token, and the released site is deployed only from a published release.",
                                        vec![
                                            Context(
                                                "Threats HO1 and HO2: a pull request or a workflow step reaches the host's token, or a build nobody approved reaches the released site. The maintainer's approval and the branch and tag rules are settings in GitHub, which no test reads.",
                                            ),
                                            Solution(
                                                "Test result: the project's own files let only the approved steps put a new version on the web application's addresses.",
                                                "crates/xtask/tests/web_hosting.rs#the_hosting_holds_the_decisions_of_5_and_8_december",
                                            ),
                                        ],
                                    ),
                                    Goal(
                                        "G1.6.15",
                                        "Assurance Forge takes in no code written by people outside the project, except in the libraries and tools it uses.",
                                        vec![
                                            Term("RL7"),
                                            Context(
                                                "Outside the project: everyone but the maintainer, the AI agents the maintainer runs under the same GitHub account, and the project's own automation. Anyone can read the public code, copy it, and report a problem in words.",
                                            ),
                                            Context(
                                                "The rule is the maintainer's, of 26 December 2026. Libraries and tools are argued in the rest of G1.6. Five changes by another contributor were merged before it, in April 2026, for the earlier C++ application; seven lines of the project's front page are what is left of them.",
                                            ),
                                            Strategy(
                                                "Argument over the ways in: writing to the repository, a proposed change, an issue or comment that an agent reads, and a takeover of the maintainer's account.",
                                                vec![
                                                    Goal(
                                                        "G1.6.16",
                                                        "Only the maintainer's GitHub account and the project's automation can write to the repository.",
                                                        vec![
                                                            Context(
                                                                "Who can write is a setting in GitHub, which no test reads. The project's governance states it, and the page's history shows when it was changed.",
                                                            ),
                                                            Solution(
                                                                "The project's governance: who holds the repository, and how a change reaches the main version.",
                                                                "GOVERNANCE.md#roles",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.6.21",
                                                        "Only a contributor the maintainer has accepted can propose a change on GitHub, and code in a report from outside is not used.",
                                                        vec![
                                                            Context(
                                                                "Who can propose a change is a setting in GitHub, which no test reads. Nobody but the maintainer is accepted today. That code in a report is not used is a written rule, which the maintainer and the agents follow.",
                                                            ),
                                                            Solution(
                                                                "The project's governance: what comes from outside, and how a contributor is accepted.",
                                                                "GOVERNANCE.md#what-comes-from-outside",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.6.17",
                                                        "The check of a pull request from outside passes only for a version the maintainer has approved.",
                                                        vec![
                                                            Context(
                                                                "This is the second line, should the setting in GitHub be off. The check shows what is waiting and stops a mistake. A pull request can change the check for its own run, so what keeps the code out is that only the maintainer's account can merge it (G1.6.16).",
                                                            ),
                                                            Solution(
                                                                "Test result: a change suggested from outside the project does not pass by itself.",
                                                                ".github/scripts/test_outside.py#test_one_from_outside_fails",
                                                            ),
                                                            Solution(
                                                                "Test result: the maintainer's approval counts for the version it was given to, and for no other.",
                                                                ".github/scripts/test_outside.py#test_one_the_maintainer_approves_passes_at_that_commit_alone",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.6.18",
                                                        "The tool through which AI agents read issues and pull requests hides text written outside the project, except the text of an issue the maintainer has accepted.",
                                                        vec![
                                                            Context(
                                                                "The project's written rules tell agents to use this tool and no other. That an agent does so is not shown.",
                                                            ),
                                                            Solution(
                                                                "Test result: a problem report (GitHub issue) written by someone outside the project is hidden from AI agents until the maintainer has accepted it.",
                                                                ".github/scripts/test_outside.py#test_what_a_stranger_wrote_is_left_out_until_it_is_accepted",
                                                            ),
                                                            Solution(
                                                                "Test result: a problem report (GitHub issue) that is changed after the maintainer accepted it no longer counts as accepted, so it is hidden from AI agents again.",
                                                                ".github/scripts/test_outside.py#test_one_is_accepted_as_it_was_when_the_maintainer_labelled_it",
                                                            ),
                                                            Solution(
                                                                "Test result: a comment written by someone outside the project is hidden from AI agents.",
                                                                ".github/scripts/test_outside.py#test_a_strangers_comment_is_left_out",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.6.19",
                                                        "Signing in to the maintainer's GitHub account takes more than a password, and the maintainer's computer locks itself and has an encrypted system disk.",
                                                        vec![
                                                            Context(
                                                                "These are settings of the maintainer's account and computer, which no test reads. The evidence is the maintainer's own statement, with its date.",
                                                            ),
                                                            Solution(
                                                                "The maintainer's statement: what makes a takeover of the account unlikely.",
                                                                "docs/security/maintainer-account.md#what-makes-it-unlikely",
                                                            ),
                                                        ],
                                                    ),
                                                    Goal(
                                                        "G1.6.20",
                                                        "If the maintainer's GitHub account is taken over, there are written steps to shut the intruder out, find what was changed and undo it.",
                                                        vec![
                                                            Context(
                                                                "The steps have not been practised.",
                                                            ),
                                                            Solution(
                                                                "The maintainer's statement: what is done if the account is taken over.",
                                                                "docs/security/maintainer-account.md#what-is-done-if-it-happens",
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                            Challenge(
                                                "Someone who takes over the maintainer's GitHub account, for example with a computer stolen while it is unlocked, can add code until they are shut out: nobody else has to approve. The maintainer accepted this risk in writing for 1.0 on 25 December 2026.",
                                                vec![Solution(
                                                    "The maintainer's statement: what is still possible.",
                                                    "docs/security/maintainer-account.md#what-is-still-possible",
                                                )],
                                            ),
                                            Challenge(
                                                "An AI agent that breaks its rules can approve and merge a change, because it uses the maintainer's GitHub account.",
                                                vec![Solution(
                                                    "The threat model's row RL7, with its residual risk.",
                                                    "docs/security/threat-model.md#b11-the-build-and-release-path",
                                                )],
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
            Challenge(
                "A library or tool the project uses may hold harmful code that nobody has found yet, and pass the checks.",
                vec![Solution(
                    "The threat model's rows DE1, DE2 and DE4, with what is not checked.",
                    "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
                )],
            ),
            Challenge(
                "An AI agent may put harmful code in its own work, misled by something it reads or by mistake, and the tests and the other agents' review may not notice.",
                vec![Solution(
                    "The threat model's row RL8, with its residual risk.",
                    "docs/security/threat-model.md#b11-the-build-and-release-path",
                )],
            ),
            Challenge(
                "The interface's npm packages are updated by hand, and where they were built is verified only for DATUM's, the project's own design system.",
                vec![Solution(
                    "The threat model's row DE2.",
                    "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
                )],
            ),
            Challenge(
                "glib 0.18, which Tauri reaches through GTK 3 on Linux, has a known memory safety fault (issue #690). The maintainer accepted it in writing for 1.0 on 25 December 2026: nothing else in the Linux application calls the faulty function.",
                vec![Solution(
                    "The threat model's row NB4.",
                    "docs/security/threat-model.md#b3-the-system-webview-and-the-native-boundary",
                )],
            ),
            Challenge(
                "The release binaries are not signed; signing comes after 1.0.",
                vec![Solution(
                    "The plan's list of what comes after 1.0.",
                    "docs/roadmap/security-1-0.md#after-10",
                )],
            ),
        ],
    )
}

/// G1.7, what is left.
fn residual_risk() -> Node {
    Goal(
        "G1.7",
        "Known vulnerabilities, limitations and residual risks are documented and managed.",
        vec![
            Context(
                "Managed: each security issue is recorded, has a place in the plan or an issue, has a time to be fixed where it is a vulnerability, and is accepted in writing where it stays open.",
            ),
            Term("security issue"),
            Strategy(
                "Argument over how a security issue is recorded, placed and given a time to be fixed, and over what is accepted at the release.",
                vec![
                    Goal(
                        "G1.7.1",
                        "Each of the ten threats named in issue #712 is restated for the code, with its residual risk and its owner.",
                        vec![
                            Context(
                                "Issue #712 is the request for 1.0's security, trust and verification programme.",
                            ),
                            Solution(
                                "The threat model's table of #712's ten threats.",
                                "docs/security/threat-model.md#712s-ten-threats",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.7.2",
                        "Each gap found is recorded, with where it goes or why it stays.",
                        vec![
                            Context(
                                "The gaps are those the threat model lists, the requirements of ASVS 5.0 Level 2 and the practices of NIST SSDF 1.1 not met in full, and the risks of the OWASP MCP Top 10 met in part or accepted.",
                            ),
                            Solution(
                                "The threat model's gaps, each with where it goes.",
                                "docs/security/threat-model.md#gaps",
                            ),
                            Solution(
                                "Where the ASVS assessment's gaps go.",
                                "docs/security/asvs-5-l2.md#where-the-gaps-go",
                            ),
                            Solution(
                                "The NIST SSDF assessment's gaps, by practice.",
                                "docs/security/owasp.md#nist-ssdf-sp-800-218-by-practice",
                            ),
                            Solution(
                                "The OWASP MCP Top 10 assessment's gaps, by risk.",
                                "docs/security/owasp.md#owasp-mcp-top-10-by-risk",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.7.3",
                        "The time within which a vulnerability found in what ships is fixed is stated, by its severity.",
                        vec![
                            Term("SD22"),
                            Solution(
                                "The remediation time frames in the security policy.",
                                "SECURITY.md#remediation-time-frames",
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.7.4",
                        "At the release, each exception and security issue that remains is accepted in writing, and each vulnerability among them is within its time frame.",
                        vec![
                            Term("release checkpoint"),
                            Context(
                                "Decisions SD6 and SD9: the maintainer accepts in the release security statement.",
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
}

/// G1.8, this case.
fn this_case() -> Node {
    Goal(
        "G1.8",
        "The assurance case accurately reflects the tested software release and available evidence.",
        vec![
            Context(
                "The tested software release is 1.0. Until it is made, the case describes the main branch.",
            ),
            Strategy(
                "Argument over how this case is made and checked, and over what ties its evidence to the release.",
                vec![
                    Goal(
                        "G1.8.1",
                        "Every Solution of this case names an artifact that is in the repository: a file, a test's function, a workflow's job or a section of a page.",
                        vec![Solution(
                            "Test result: every piece of evidence in this case exists in the project.",
                            "crates/af-api/tests/security_case.rs#every_evidence_location_in_the_security_case_names_what_is_in_the_repository",
                        )],
                    ),
                    Goal(
                        "G1.8.2",
                        "This case is one the application writes, and the application finds no problem in it.",
                        vec![
                            Context(
                                "Found by the application: what it checks of the file, of GSN, of the glossary and of the evidence, and SCCG's pre-checks. An undeveloped claim and a challenge are no problem in its list.",
                            ),
                            Solution(
                                "Test result: Assurance Forge finds no problem in this case.",
                                "crates/af-api/tests/security_case.rs#the_security_case_opens_with_no_problem",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.8.3",
                        "This case is made by the core's own commands from its generator, and the file is what the generator makes now.",
                        vec![Solution(
                            "Test result: the file of this case is exactly what the project's generator makes.",
                            "crates/af-api/tests/security_case.rs#the_security_case_is_what_its_generator_makes",
                        )],
                    ),
                    Undeveloped(
                        "G1.8.4",
                        "Each piece of evidence is tied to the release commit, and to the CI run or nightly report that holds it.",
                        vec![
                            Term("release checkpoint"),
                            Term("SD17"),
                            Context(
                                "At the release checkpoint the case is made again with the release commit and date, which each Solution then cites as its artifact's version and date.",
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.8.5",
                        "This case has been reviewed by a person, and by an agent against SCCG, and accepted.",
                        vec![Context(
                            "The review is made before the release checkpoint, on the case as decision SD21 has it built.",
                        )],
                    ),
                    Undeveloped(
                        "G1.8.6",
                        "Each Solution of this case has been checked to show what its goal claims.",
                        vec![Context(
                            "The check needs a record of who made it and at which commit. The tests of this case show that each location exists, not that what is there supports the goal.",
                        )],
                    ),
                ],
            ),
        ],
    )
}

/// The case made from [`argument`], written by the checked write; with
/// `pin`, each Solution cites an artifact of the release's commit and date.
///
/// # Errors
///
/// What the core refused, and where.
pub fn make(pin: Option<Pin<'_>>) -> Result<String, String> {
    let baseline = baseline()?;
    if let Some(pin) = pin
        && (pin.commit, pin.date) != (baseline.commit.as_str(), baseline.date.as_str())
    {
        return Err(format!(
            "docs/assurance/baseline.json is of {} ({}), not of the release pinned: look at \
                 its evidence again and move it first (docs/security/releases/0.5.0.md)",
            baseline.commit, baseline.date
        ));
    }
    let links = links()?;
    let mut core = Core::without_fonts(Style::default(), "en");
    if let OpenResult::Refused(refusal) = core.new_case("Assurance Forge 1.0 security", "Security")
    {
        return Err(format!("new case refused: {}", refusal.code));
    }
    let root = core
        .outline()
        .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
        .ok_or("the new case has no G1")?;
    let top = core
        .packages()
        .into_iter()
        .find(|package| package.opens)
        .map(|package| package.id)
        .ok_or("the new case has no module")?;
    let mut made = Made {
        core,
        links,
        pin,
        baseline,
        counts: Counts::default(),
        modules: modules(),
        module: top.clone(),
        made: HashMap::new(),
        terms: HashMap::new(),
        strategies: HashSet::new(),
    };
    made.glossary()?;
    made.describe(&top, TOP)?;
    made.show(&top)?;
    let Goal(identifier, statement, under) = argument() else {
        return Err("the argument is not a Goal".to_owned());
    };
    made.texts(&root, identifier, statement)?;
    made.under(&root, identifier, under)?;
    if let Some(left) = made.modules.first() {
        return Err(format!("the module {} is cited by nothing", left.name));
    }
    if let Some(left) = made.baseline.evidence.first() {
        return Err(format!("the baseline's {}: no Solution", left.location));
    }
    match made.core.write() {
        WriteResult::Written { xmi, .. } => Ok(xmi),
        WriteResult::Refused { code } => Err(format!("not written: {code}")),
    }
}

/// Each Solution's `path#name`, in the order they are made.
pub fn locations() -> Vec<&'static str> {
    fn collect(node: &Node, found: &mut Vec<&'static str>) {
        match node {
            Goal(_, _, under)
            | Undeveloped(_, _, under)
            | Strategy(_, under)
            | Challenge(_, under) => {
                for node in under {
                    collect(node, found);
                }
            }
            Solution(_, location) => found.push(location),
            _ => {}
        }
    }
    let mut found = Vec::new();
    collect(&argument(), &mut found);
    for module in modules() {
        collect(&module.argument, &mut found);
    }
    found
}

/// How many of each node the case holds, as made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub goals: usize,
    pub undeveloped: usize,
    pub strategies: usize,
    pub solutions: usize,
    pub contexts: usize,
    pub away: usize,
    pub assumptions: usize,
    pub justifications: usize,
    pub challenges: usize,
}

/// The counts of [`argument`], G1 among the goals and each challenge, a
/// counter-claim, a goal of its own.
pub fn counts() -> Counts {
    fn count(node: &Node, counts: &mut Counts) {
        let under = match node {
            Goal(_, _, under) => {
                counts.goals += 1;
                under
            }
            Undeveloped(_, _, under) => {
                counts.goals += 1;
                counts.undeveloped += 1;
                under
            }
            Strategy(_, under) => {
                counts.strategies += 1;
                under
            }
            Challenge(_, under) => {
                counts.goals += 1;
                counts.challenges += 1;
                under
            }
            Solution(..) => {
                counts.solutions += 1;
                return;
            }
            Context(_) | Term(_) => {
                counts.contexts += 1;
                return;
            }
            Away(_) => {
                counts.away += 1;
                return;
            }
            Assumption(_) => {
                counts.assumptions += 1;
                return;
            }
            Justification(_) => {
                counts.justifications += 1;
                return;
            }
        };
        for node in under {
            count(node, counts);
        }
    }
    let mut counts = Counts::default();
    for module in modules() {
        count(&module.argument, &mut counts);
    }
    count(&argument(), &mut counts);
    counts
}

struct Made<'a> {
    core: Core,
    links: Links,
    pin: Option<Pin<'a>>,
    /// The baseline, its evidence those no Solution has been made for yet.
    baseline: Baseline,
    /// The numbers given so far, for the identifiers numbered in order.
    counts: Counts,
    /// The modules not made yet.
    modules: Vec<Module>,
    /// The module being made, its package's id.
    module: String,
    /// The Goals and Assumptions made so far, by identifier: the module and
    /// the kind of each, and its id.
    made: HashMap<String, (String, ElementKind, String)>,
    /// The glossary's terms, by name: their ids.
    terms: HashMap<&'static str, String>,
    /// The Strategies' identifiers given so far.
    strategies: HashSet<String>,
}

impl Made<'_> {
    /// Makes `under` under the node `parent`, whose identifier is
    /// `identifier`.
    fn under(&mut self, parent: &str, identifier: &str, under: Vec<Node>) -> Result<(), String> {
        for node in under {
            self.node(parent, identifier, node)?;
        }
        Ok(())
    }

    fn node(&mut self, parent: &str, parent_identifier: &str, node: Node) -> Result<(), String> {
        match node {
            Goal(identifier, statement, under) => {
                let id = self.add(parent, ElementKind::Goal)?;
                self.texts(&id, identifier, statement)?;
                self.keep(identifier, ElementKind::Goal, &id);
                self.under(&id, identifier, under)
            }
            Undeveloped(identifier, statement, under) => {
                if !under
                    .iter()
                    .all(|node| matches!(node, Context(_) | Term(_)))
                {
                    return Err(format!(
                        "{identifier} is undeveloped: only context is under it"
                    ));
                }
                let id = self.add(parent, ElementKind::Goal)?;
                self.texts(&id, identifier, statement)?;
                let revision = self.core.revision();
                applied(
                    &format!("{identifier} undeveloped"),
                    self.core.set_undeveloped(&id, true, revision),
                )?;
                self.keep(identifier, ElementKind::Goal, &id);
                self.under(&id, identifier, under)
            }
            Strategy(statement, under) => {
                // One Strategy to a Goal, numbered as its Goal is.
                let identifier = match parent_identifier.strip_prefix('G') {
                    Some(number) => format!("S{number}"),
                    None => return Err(format!("a Strategy under {parent_identifier}")),
                };
                if !self.strategies.insert(identifier.clone()) {
                    return Err(format!("a second Strategy {identifier}"));
                }
                let id = self.add(parent, ElementKind::Strategy)?;
                self.texts(&id, &identifier, statement)?;
                self.under(&id, parent_identifier, under)
            }
            Solution(statement, location) => {
                self.counts.solutions += 1;
                let identifier = format!("Sn{}", self.counts.solutions);
                let id = self.add(parent, ElementKind::Solution)?;
                self.texts(&id, &identifier, statement)?;
                // At the commit its artifact names, where it has one.
                let named = |it: &BaselineEvidence| it.location == location;
                let commit = if self.baseline.evidence.iter().any(named) {
                    &self.baseline.commit
                } else {
                    &self.links.commit
                };
                let address = self.links.address(commit, location)?;
                applied(
                    &format!("{identifier}'s location"),
                    self.core
                        .set_evidence_location(&id, None, EVIDENCE_PACKAGE, &address),
                )?;
                self.artifact(&id, &identifier, location)
            }
            Context(statement) => {
                self.counts.contexts += 1;
                let identifier = format!("C{}", self.counts.contexts);
                let id = self.add(parent, ElementKind::Context)?;
                self.texts(&id, &identifier, statement)
            }
            Term(term) => {
                self.counts.contexts += 1;
                let identifier = format!("C{}", self.counts.contexts);
                let of = self
                    .terms
                    .get(term)
                    .ok_or_else(|| format!("{identifier}: no term {term}"))?;
                let revision = self.core.revision();
                let id = added(
                    &format!("{identifier}, the term {term}"),
                    self.core.add_term_context(parent, of, revision),
                )?;
                // Its text is the term's: only the identifier is its own.
                match self.core.set_text(&id, TextField::Identifier, &identifier) {
                    EditResult::Applied { .. } | EditResult::Unchanged => Ok(()),
                    other => Err(format!("{identifier}: {other:?}")),
                }
            }
            Away(identifier) => self.away(parent, identifier),
            Assumption(statement) => {
                self.counts.assumptions += 1;
                let identifier = format!("A{}", self.counts.assumptions);
                let id = self.add(parent, ElementKind::Assumption)?;
                self.texts(&id, &identifier, statement)?;
                self.keep(&identifier, ElementKind::Assumption, &id);
                Ok(())
            }
            Justification(statement) => {
                self.counts.justifications += 1;
                let identifier = format!("J{}", self.counts.justifications);
                let id = self.add(parent, ElementKind::Justification)?;
                self.texts(&id, &identifier, statement)
            }
            Challenge(statement, under) => {
                self.counts.challenges += 1;
                let identifier = format!("Ch{}", self.counts.challenges);
                let revision = self.core.revision();
                let id = match self
                    .core
                    .challenge(parent, None, ElementKind::Goal, revision)
                {
                    EditResult::Applied {
                        element: Some(id), ..
                    } => id,
                    other => return Err(format!("{identifier} challenging {parent}: {other:?}")),
                };
                self.texts(&id, &identifier, statement)?;
                self.under(&id, &identifier, under)
            }
        }
    }

    /// Makes the glossary, before any node that shows a term of it.
    fn glossary(&mut self) -> Result<(), String> {
        let package = added(
            "the glossary",
            self.core.add_glossary(GLOSSARY_PACKAGE, Some("en")),
        )?;
        for (category, terms) in GLOSSARY {
            let category = added(
                category,
                self.core
                    .add_category(Some(&package), "", category, Some("en")),
            )?;
            for (term, definition, source) in *terms {
                let id = added(
                    &format!("the term {term}"),
                    self.core
                        .add_term(Some(&package), "", term, definition, "en", &[]),
                )?;
                match self.core.set_term_text(&id, TermField::Source, source) {
                    EditResult::Applied { .. } | EditResult::Unchanged => {}
                    other => return Err(format!("the term {term}'s source: {other:?}")),
                }
                applied(
                    &format!("the term {term}'s category"),
                    self.core
                        .set_term_categories(&id, std::slice::from_ref(&category)),
                )?;
                if self.terms.insert(term, id).is_some() {
                    return Err(format!("the term {term} is defined twice"));
                }
            }
        }
        Ok(())
    }

    /// Makes `module` beside the top one, and shows again the module that
    /// was shown.
    fn make_module(&mut self, module: Module) -> Result<(), String> {
        let Goal(identifier, statement, under) = module.argument else {
            return Err(format!("the module {}: not a Goal", module.name));
        };
        let package = added(module.name, self.core.add_module(None, module.name))?;
        self.describe(&package, module.description)?;
        let before = std::mem::replace(&mut self.module, package.clone());
        self.show(&package)?;
        let revision = self.core.revision();
        let id = added(identifier, self.core.add(None, ElementKind::Goal, revision))?;
        self.texts(&id, identifier, statement)?;
        self.keep(identifier, ElementKind::Goal, &id);
        self.under(&id, identifier, under)?;
        self.show(&before)?;
        self.module = before;
        Ok(())
    }

    /// Cites the node `identifier` of another module under `parent`, marking
    /// it public there. A module whose Goal it is is made first.
    fn away(&mut self, parent: &str, identifier: &str) -> Result<(), String> {
        let top = |module: &Module| matches!(module.argument, Goal(id, ..) if id == identifier);
        if let Some(at) = self.modules.iter().position(top) {
            let module = self.modules.remove(at);
            self.make_module(module)?;
        }
        let (module, kind, cited) = self
            .made
            .get(identifier)
            .cloned()
            .ok_or_else(|| format!("{identifier} is cited before it is made"))?;
        self.counts.away += 1;
        self.show(&module)?;
        let revision = self.core.revision();
        match self.core.set_public(&cited, true, None, revision) {
            EditResult::Applied { .. } | EditResult::Unchanged => {}
            other => return Err(format!("{identifier} public: {other:?}")),
        }
        let citing = self.module.clone();
        self.show(&citing)?;
        let revision = self.core.revision();
        applied(
            &format!("{identifier} cited under {parent}"),
            self.core
                .add_away(parent, kind, &cited, false, None, revision),
        )
    }

    /// Keeps the node `id` of the module being made, for an away node.
    fn keep(&mut self, identifier: &str, kind: ElementKind, id: &str) {
        self.made.insert(
            identifier.to_owned(),
            (self.module.clone(), kind, id.to_owned()),
        );
    }

    /// Shows the module `package`, which an edit is then made in.
    fn show(&mut self, package: &str) -> Result<(), String> {
        if self.core.show_package(Some(package)) {
            Ok(())
        } else {
            Err(format!("the module {package} is not shown"))
        }
    }

    fn describe(&mut self, package: &str, description: &str) -> Result<(), String> {
        applied(
            &format!("the description of {package}"),
            self.core
                .set_package_description(package, description, "en"),
        )
    }

    /// Gives the Solution `id` the artifact its evidence is: at the baseline,
    /// with what it covers, when the baseline names `location`; else at the
    /// pin, if there is one, which is the same release.
    fn artifact(&mut self, id: &str, identifier: &str, location: &str) -> Result<(), String> {
        let named = self
            .baseline
            .evidence
            .iter()
            .position(|evidence| evidence.location == location)
            .map(|at| self.baseline.evidence.remove(at));
        let (commit, date) = match (&named, self.pin) {
            (Some(_), _) => (self.baseline.commit.clone(), self.baseline.date.clone()),
            (None, Some(pin)) => (pin.commit.to_owned(), pin.date.to_owned()),
            (None, None) => return Ok(()),
        };
        for (field, text) in [
            (ArtifactField::Version, commit),
            (ArtifactField::Date, date),
        ] {
            applied(
                &format!("{identifier}'s artifact"),
                self.core
                    .set_evidence_artifact(id, None, EVIDENCE_PACKAGE, field, &text, None),
            )?;
        }
        let Some(named) = named else {
            return Ok(());
        };
        let artifact = self
            .core
            .evidence()
            .and_then(|evidence| evidence.rows.into_iter().find(|row| row.id == id))
            .and_then(|row| row.artifacts.into_iter().next())
            .ok_or_else(|| format!("{identifier} has no artifact"))?
            .artifact;
        for key in &named.covers {
            let version = self
                .baseline
                .inputs
                .iter()
                .find(|input| input.key == *key)
                .map(|input| input.version.clone())
                .ok_or_else(|| format!("the baseline has no input {key}"))?;
            applied(
                &format!("{identifier} covers {key}"),
                self.core
                    .set_covers(&artifact, key, Some(key), Some("en"), Some(&version)),
            )?;
        }
        Ok(())
    }

    /// Adds a node of `kind` under `parent` by the add menu's command; its id.
    fn add(&mut self, parent: &str, kind: ElementKind) -> Result<String, String> {
        let revision = self.core.revision();
        match self.core.add(Some(parent), kind, revision) {
            EditResult::Applied {
                element: Some(id), ..
            } => Ok(id),
            other => Err(format!("add {kind:?} under {parent}: {other:?}")),
        }
    }

    /// Sets the identifier and the statement of `id`.
    fn texts(&mut self, id: &str, identifier: &str, statement: &str) -> Result<(), String> {
        for (field, text) in [
            (TextField::Identifier, identifier),
            (TextField::Statement, statement),
        ] {
            match self.core.set_text(id, field, text) {
                EditResult::Applied { .. } | EditResult::Unchanged => {}
                other => return Err(format!("{field:?} of {identifier}: {other:?}")),
            }
        }
        Ok(())
    }
}

/// The element an edit added.
fn added(what: &str, result: EditResult) -> Result<String, String> {
    match result {
        EditResult::Applied {
            element: Some(id), ..
        } => Ok(id),
        other => Err(format!("{what}: {other:?}")),
    }
}

fn applied(what: &str, result: EditResult) -> Result<(), String> {
    match result {
        EditResult::Applied { .. } => Ok(()),
        other => Err(format!("{what}: {other:?}")),
    }
}
