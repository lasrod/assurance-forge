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
//! Each Solution's location names an artifact of this repository, by its
//! path from the repository's root and a part of it, `path#name`, so it
//! says where in the file the support is (SCCG EV.4): a test's function in
//! a Rust file, a function in a Python script, a job's id in a workflow, a
//! table in a TOML file, a heading's anchor in a Markdown page, or in a
//! script of the interface a test's title or a lint rule's name as its
//! anchor. The test checks that each one is there. At the release checkpoint (SR15) the case is made again with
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

use af_api::Core;
use af_api::contract::{
    ArtifactField, EditResult, ElementKind, OpenResult, TextField, WriteResult,
};
use af_layout::Style;
use serde::Deserialize;

/// The release the pilot's evidence was accepted at, and what each piece
/// covers (#1503).
#[derive(Deserialize)]
pub struct Baseline {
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
    Assumption(&'static str),
    Justification(&'static str),
    /// A counter-claim challenging the node it is under (GSN v3 §1:6), and
    /// what supports it: where the doubt is recorded.
    Challenge(&'static str, Vec<Node>),
}

use Node::{Assumption, Challenge, Context, Goal, Justification, Solution, Strategy, Undeveloped};

/// The argument. G1 and G1.1 to G1.8 are #712's (section 7); each is
/// developed as far as the evidence goes, and the rest is marked
/// undeveloped (SD21). What the threat model and the ASVS assessment list
/// as open is an undeveloped claim or a challenge, never a claim made as if
/// it were met.
#[allow(clippy::too_many_lines)]
pub fn argument() -> Node {
    Goal(
        "G1",
        "Assurance Forge 1.0 is sufficiently secure, reliable and trustworthy for its defined role as an AI-assisted assurance engineering tool, in the operating environment its documentation describes.",
        vec![
            Context(
                "Assurance Forge 1.0: the desktop application (af-desktop, with the interface and the core) on Windows, macOS and Linux; the web application, the interface with the core as WebAssembly (SD20); and af-mcp, the MCP server the user's agent launches.",
            ),
            Context(
                "Its role: a person builds and reviews safety cases on their own computer, as their own user. An agent the user set up reads a case, files findings and proposes changes over MCP; only a person accepts a change (RA1, DL9).",
            ),
            Context(
                "The assets, components, data flows and the eleven trust boundaries B1 to B11 of the threat model, and its data inventory with its three levels: case, secret and setting.",
            ),
            Context(
                "What G1 does not claim: that Assurance Forge is free of vulnerabilities, that an agent's findings or proposals are correct, or anything of the user's agent and the model it reaches.",
            ),
            Context(
                "Measured against OWASP ASVS 5.0 Level 2, the OWASP Top 10 for LLM Applications (2025), OWASP SAMM 2, NIST SSDF 1.1 and the OWASP MCP Top 10 (SD3).",
            ),
            Assumption(
                "The user's account and computer are not compromised: a process running as the user can already read and write the user's files, and is out of scope (SECURITY.md).",
            ),
            Assumption(
                "The user's agent, and the model it reaches, are the user's and outside Assurance Forge, which calls no AI provider and holds no key (RA1, RA11).",
            ),
            Assumption(
                "The browser and the system WebView enforce their own rules, such as the same-origin policy and the page's CSP, and are kept up to date by their vendors or the operating system.",
            ),
            Strategy(
                "Argument over the eight parts of the claim that #712 names: the architecture, the user's data, the agents' boundaries, human accountability, how the software is made, what it is made of, what is left, and this case itself.",
                vec![
                    Justification(
                        "Section 7 of #712 gives these eight sub-claims as the structure of Assurance Forge's security and trustworthiness argument, and SD21 decided that each is developed as far as the evidence goes.",
                    ),
                    architecture(),
                    data(),
                    agents(),
                    accountability(),
                    development(),
                    supply_chain(),
                    residual_risk(),
                    this_case(),
                ],
            ),
        ],
    )
}

/// G1.1, the architecture.
fn architecture() -> Node {
    Goal(
        "G1.1",
        "The software architecture applies appropriate security principles.",
        vec![Strategy(
            "Argument over the principles the architecture is built on, each a rule the code keeps and a check holds, and over the threat model that reads the architecture boundary by boundary.",
            vec![
                Goal(
                    "G1.1.1",
                    "The core does no I/O: everything down to af-api builds for wasm32-unknown-unknown, so the file system, the network, threads and the clock reach it only through its shells.",
                    vec![Solution(
                        "CI's Rust job, which builds the core's crates for wasm32-unknown-unknown on every change to the Rust code.",
                        ".github/workflows/ci.yml#rust",
                    )],
                ),
                Goal(
                    "G1.1.2",
                    "No first-party code is unsafe: every crate of the workspace forbids unsafe code.",
                    vec![Solution(
                        "The workspace's Rust lints, unsafe_code = \"forbid\", which every crate takes.",
                        "Cargo.toml#workspace.lints.rust",
                    )],
                ),
                Goal(
                    "G1.1.3",
                    "The application makes no network connection beyond the user's computer and calls no AI provider.",
                    vec![
                        Context(
                            "RA1: the application reaches a model only through the user's own agent over MCP. Tauri links an HTTP client of its own into af-desktop.",
                        ),
                        Strategy(
                            "Argument over the three ways a connection could be made: by the page, through what the desktop shell gives it, by the project's own crates, and by the system's webview itself.",
                            vec![
                                Goal(
                                    "G1.1.3.1",
                                    "The page in the desktop application is given no plugin that reaches the network: its capabilities are core:default alone, with no remote URL.",
                                    vec![Solution(
                                        "The Desktop configuration job's check of each capability the page is given.",
                                        ".github/scripts/check_tauri_config.py#check_capability",
                                    )],
                                ),
                                Goal(
                                    "G1.1.3.2",
                                    "No crate of the project's makes an outbound connection.",
                                    vec![
                                        Solution(
                                            "The test that no line of the crates' sources opens a connection, sends a datagram or looks a host up.",
                                            "crates/xtask/tests/network.rs#no_crate_of_the_project_opens_a_connection",
                                        ),
                                        Solution(
                                            "The Security workflow's refusal of an HTTP client among the dependencies, but for the one Tauri links.",
                                            "deny.toml#bans",
                                        ),
                                    ],
                                ),
                                Goal(
                                    "G1.1.3.3",
                                    "On Windows, the webview of a release build connects to nothing outside the computer.",
                                    vec![Solution(
                                        "The Desktop job's check of the running release build, which reads WebView2's own network log of 90 seconds (#1225).",
                                        ".github/workflows/ci.yml#desktop",
                                    )],
                                ),
                                Undeveloped(
                                    "G1.1.3.4",
                                    "On macOS and Linux, the system's webview connects to nothing outside the computer.",
                                    vec![],
                                ),
                            ],
                        ),
                    ],
                ),
                Goal(
                    "G1.1.4",
                    "The security architecture and its threats are documented: the components, the data flows, the eleven trust boundaries, the threats of each by STRIDE, and the inventories ASVS asks for.",
                    vec![
                        Solution(
                            "The security architecture and the threat model (SR3).",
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
            ],
        )],
    )
}

/// G1.2, the user's data: boundaries B1, B2, B7 and B9.
fn data() -> Node {
    Goal(
        "G1.2",
        "Engineering data is protected against unauthorized access, modification and loss.",
        vec![Strategy(
            "Argument over the threat model's boundaries the user's data crosses: the user's files (B1), the page and the core (B2), browser storage (B7) and exports (B9).",
            vec![
                Goal(
                    "G1.2.1",
                    "A case file, a review report or a recovery copy written to attack the reader is refused: no entity is declared or expanded, and no file is read past its cap (FL1, FL2, FL6).",
                    vec![
                        Solution(
                            "The test that a case with a DOCTYPE, an entity, an external entity or one that expands without end is refused.",
                            "crates/af-api/tests/core.rs#a_case_with_a_doctype_or_an_entity_is_refused",
                        ),
                        Solution(
                            "The test that a case over libSACM's size limit is refused as a shell refuses it.",
                            "crates/af-api/tests/core.rs#a_case_over_the_size_limit_is_refused_as_a_shell_refuses_it",
                        ),
                        Solution(
                            "The test that a file that grows past its cap after its length was read is refused.",
                            "crates/af-files/src/lib.rs#a_file_that_grows_past_its_cap_after_its_length_was_read_is_refused",
                        ),
                        Solution(
                            "The test that the shells read no file whole but through a cap.",
                            "crates/af-files/tests/whole_reads.rs#the_shells_read_no_file_whole_but_through_a_cap",
                        ),
                        Solution(
                            "The test that a review report is read strictly, each of its refusals firing.",
                            "crates/af-review/tests/reports.rs#rr3_each_refusal_fires_and_the_report_reads_without_it",
                        ),
                        Solution(
                            "The test that a recovery copy's envelope reads back, and one of another version or format does not.",
                            "crates/af-api/src/recovery.rs#an_envelope_reads_back_and_a_later_version_or_another_format_does_not",
                        ),
                        Solution(
                            "The test that a recovery copy over its cap is refused, and one at it read.",
                            "crates/af-api/tests/recovery.rs#a_copy_over_its_cap_is_refused_and_one_at_it_read",
                        ),
                    ],
                ),
                Goal(
                    "G1.2.2",
                    "Reading and writing a case never silently changes its meaning: a save is read back as the document before it is given out (FL3, S1).",
                    vec![
                        Solution(
                            "The test that every sample written reads back as itself, before and after edits.",
                            "crates/af-api/tests/save.rs#every_sample_written_reads_back_as_itself_before_and_after_edits",
                        ),
                        Solution(
                            "The test that bytes that read back as another document are not given out.",
                            "crates/af-api/src/tests.rs#bytes_that_read_back_as_another_document_are_not_given_out",
                        ),
                        Solution(
                            "The test that a text a file cannot hold is refused, and the case still saves.",
                            "crates/af-api/tests/core.rs#a_text_a_file_cannot_hold_is_refused_and_the_case_still_saves",
                        ),
                    ],
                ),
                Goal(
                    "G1.2.3",
                    "A save is written whole or not at all, and never over a file another program changed since it was read (FL4, S4, S5).",
                    vec![
                        Solution(
                            "The test that a file is written whole and nothing is left beside it.",
                            "crates/af-files/src/lib.rs#a_file_is_written_whole_and_nothing_is_left_beside_it",
                        ),
                        Solution(
                            "The test that a file changed on disk since it was opened is not overwritten.",
                            "crates/af-desktop/src/tests/saving.rs#a_file_changed_on_disk_since_it_was_opened_is_not_overwritten",
                        ),
                    ],
                ),
                Goal(
                    "G1.2.4",
                    "Work survives a crash: a recovery copy restores the document copied, and one of other content is flagged, never restored over the case unasked (FL5, R1 to R7).",
                    vec![
                        Solution(
                            "The test that a copy of every sample, edited, restores to the document copied.",
                            "crates/af-api/tests/recovery.rs#a_copy_of_every_sample_edited_restores_to_the_document_copied",
                        ),
                        Solution(
                            "The test that a copy of other content is flagged and Save asks where.",
                            "crates/af-desktop/src/tests/copies.rs#a_copy_of_other_content_is_flagged_and_save_asks_where",
                        ),
                        Solution(
                            "The browser test that a copy a crash left is offered on open, and that Restore makes one change Undo takes back.",
                            "ui/e2e/recovery.spec.ts#a-copy-a-crash-left-is-offered-on-open-restore-makes-one-change-that-undo-takes-back",
                        ),
                    ],
                ),
                Goal(
                    "G1.2.5",
                    "The page cannot have the desktop read or write a path of its choosing: no command takes a path from the page (FL7, TM2).",
                    vec![
                        Context(
                            "TM2 was proposed by the threat model and decided by the maintainer on 15 December 2026.",
                        ),
                        Solution(
                            "The test that reads every Tauri command and the types of its parameters, and refuses a path among them.",
                            "crates/af-desktop/tests/commands.rs#no_command_takes_a_path_from_the_page",
                        ),
                    ],
                ),
                Goal(
                    "G1.2.6",
                    "No script reaches the page from a case's text, or from anywhere but the built interface (PG1).",
                    vec![Strategy(
                        "Argument over what could bring script into the page: the interface's own code, and the content security policy each shell gives the page.",
                        vec![
                            Goal(
                                "G1.2.6.1",
                                "The interface puts no HTML made from data into the page, and evaluates no text as script.",
                                vec![
                                    Solution(
                                        "The interface's lint rule that refuses an HTML sink, such as innerHTML, in ui/src.",
                                        "ui/eslint.config.js#no-restricted-properties",
                                    ),
                                    Solution(
                                        "The interface's lint rule that refuses dangerouslySetInnerHTML, srcDoc and document.write in ui/src.",
                                        "ui/eslint.config.js#no-restricted-syntax",
                                    ),
                                    Solution(
                                        "The interface's lint rule that refuses new Function in ui/src, beside no-eval and no-implied-eval.",
                                        "ui/eslint.config.js#no-new-func",
                                    ),
                                ],
                            ),
                            Goal(
                                "G1.2.6.2",
                                "The desktop application's page is held to a CSP of default-src 'self', with no unsafe-eval and no remote source.",
                                vec![Solution(
                                    "The Desktop configuration job, which checks the desktop's CSP.",
                                    ".github/workflows/security.yml#tauri-config",
                                )],
                            ),
                            Undeveloped(
                                "G1.2.6.3",
                                "The web build sends a CSP and the security headers SD16 names (GP8, SR6).",
                                vec![],
                            ),
                        ],
                    )],
                ),
                Undeveloped(
                    "G1.2.7",
                    "The copies the web application keeps in the browser are read by no other site: the two hosting origins serve only this build (BS1, GP19, #906).",
                    vec![Context(
                        "The hosting is built (SD20, #562: two Workers on daily. and app., deployed only from the Web application workflow, held by crates/xtask/tests/web_hosting.rs) and not yet live; until it is, and the deployment is checked (SR15), the browser's same-origin policy is all that holds this.",
                    )],
                ),
                Goal(
                    "G1.2.8",
                    "An export a user gives away runs no script from a case's text in its reader's browser (EX1, EX5).",
                    vec![
                        Solution(
                            "The test that a case's text cannot end the interactive page's data block or open a comment in it.",
                            "crates/af-export/tests/page.rs#a_cases_text_cannot_end_the_data_block_or_open_a_comment_in_it",
                        ),
                        Solution(
                            "The test that an SVG export escapes every text and attribute.",
                            "crates/af-layout/src/svg.rs#text_and_attributes_are_escaped_and_characters_xml_forbids_left_out",
                        ),
                    ],
                ),
            ],
        )],
    )
}

/// G1.3, the agents' boundaries: B4, B5 and B6.
fn agents() -> Node {
    Goal(
        "G1.3",
        "MCP and AI integrations operate within defined security and authorization boundaries.",
        vec![Strategy(
            "Argument over the threat model's boundaries an agent meets: af-mcp on stdio and the folders allowed to it (B4), af-link to the desktop (B5), and the web link to the page (B6).",
            vec![
                Goal(
                    "G1.3.1",
                    "On a file, af-mcp opens a case only inside a folder the user allowed, and reads and writes nothing through a link (MC1, MC2, MF3).",
                    vec![
                        Solution(
                            "The test that a path out of the allowed folders is refused.",
                            "crates/af-mcp/tests/stdio.rs#a_path_out_of_the_allowed_folders_is_refused",
                        ),
                        Solution(
                            "The test that a review report is not written through a folder linked out.",
                            "crates/af-mcp/tests/stdio.rs#a_report_is_not_written_through_a_folder_linked_out",
                        ),
                        Solution(
                            "The test that a link is replaced, never written through.",
                            "crates/af-files/src/lib.rs#a_link_is_replaced_not_written_through",
                        ),
                    ],
                ),
                Goal(
                    "G1.3.2",
                    "On a file, af-mcp never writes the case: the review report beside it is the one file it writes (MC3, MF7).",
                    vec![Solution(
                        "The test that calls every tool in seeded sequences and compares each file in the folder after each call.",
                        "crates/af-mcp/tests/stdio.rs#no_sequence_of_af_mcps_tools_on_a_file_changes_the_case",
                    )],
                ),
                Goal(
                    "G1.3.3",
                    "An agent's arguments are read strictly and bounded: an unknown or wrong argument is refused, not ignored, and a limit over its cap is refused (MC6, MC7).",
                    vec![
                        Solution(
                            "The test that every tool takes a closed object and answers one.",
                            "crates/af-agent/tests/tools.rs#every_tool_takes_a_closed_object_and_answers_one",
                        ),
                        Solution(
                            "The test that limits over their caps are refused, not cut down.",
                            "crates/af-agent/tests/tools.rs#limits_over_their_caps_are_refused_not_cut_down",
                        ),
                    ],
                ),
                Goal(
                    "G1.3.4",
                    "A case's text reaches an agent only in the fields that carry it, never in a description, an instruction or a refusal, and never in af-mcp's log (MC5, MC10, MF10, MF12).",
                    vec![
                        Solution(
                            "The test that a case's text comes back only in the fields that carry it, on a file and over af-link, its log among them.",
                            "crates/af-mcp/tests/stdio.rs#a_cases_text_comes_back_only_in_the_fields_that_carry_it",
                        ),
                        Solution(
                            "The test that a tool's name cannot forge a line of af-mcp's log.",
                            "crates/af-mcp/tests/stdio.rs#a_tool_name_cannot_forge_a_line_of_the_log",
                        ),
                        Challenge(
                            "Assurance Forge cannot stop a case's text from misleading the user's agent, nor what the agent does with its other tools (DL6).",
                            vec![Solution(
                                "The threat model's residual risk of the agent's boundary.",
                                "docs/security/threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it",
                            )],
                        ),
                    ],
                ),
                Goal(
                    "G1.3.5",
                    "Only a process of the user's that holds the token connects to the desktop over af-link (LK1, LK2, LK10).",
                    vec![
                        Solution(
                            "The test that a wrong token or another instance is not let in.",
                            "crates/af-link/tests/link.rs#a_wrong_token_or_another_instance_is_not_let_in",
                        ),
                        Solution(
                            "The test that a token is compared whole.",
                            "crates/af-link/tests/link.rs#a_token_is_compared_whole",
                        ),
                        Solution(
                            "The Windows test that reads the pipe's and the instance record's access lists back.",
                            "crates/af-link/tests/link.rs#the_pipe_and_the_record_are_the_users_alone",
                        ),
                        Solution(
                            "The Windows test that a remote client is rejected.",
                            "crates/af-link/tests/link.rs#a_remote_client_is_rejected",
                        ),
                        Solution(
                            "The Linux and macOS test that the folder, the record and the socket are the user's alone.",
                            "crates/af-link/tests/link.rs#the_folder_the_record_and_the_socket_are_the_users_alone",
                        ),
                        Challenge(
                            "A client is named by its MCP clientInfo, which is not authenticated: a process of the user's that holds the token and forges a granted client's name gets that client's grants (LK3, SD10).",
                            vec![Solution(
                                "The threat model's row LK3, which puts such a process out of scope under SECURITY.md.",
                                "docs/security/threat-model.md#b5-af-mcp-and-the-desktop-over-af-link",
                            )],
                        ),
                    ],
                ),
                Goal(
                    "G1.3.6",
                    "In the application an agent reads a case and files into its review only as the user grants, per client and case, and what was granted goes when Agents (MCP) is turned off (LK4, LK5, DL5 to DL7).",
                    vec![
                        Solution(
                            "The test that an agent reads and files only as the user lets it.",
                            "crates/af-desktop/tests/link.rs#an_agent_reads_and_files_only_as_the_user_lets_it",
                        ),
                        Solution(
                            "The test that filing is asked apart from reading, and Always is kept for the client.",
                            "crates/af-agent/tests/grants.rs#filing_is_asked_apart_and_always_is_kept_for_the_client",
                        ),
                        Solution(
                            "The test that turned off, the link stops and what was granted goes.",
                            "crates/af-desktop/tests/link.rs#turned_off_the_link_stops_and_what_was_granted_goes",
                        ),
                    ],
                ),
                Goal(
                    "G1.3.7",
                    "A connection that never greets, too many at once, or a line without end cannot wear the desktop down, and a change is never sent twice (LK7, LK8).",
                    vec![
                        Solution(
                            "The test that a connection that never greets is closed in time and told.",
                            "crates/af-link/tests/link.rs#a_connection_that_never_greets_is_closed_in_time_and_told",
                        ),
                        Solution(
                            "The test that one connection more than the limit is closed unread and told.",
                            "crates/af-link/tests/link.rs#one_connection_more_than_the_limit_is_closed_unread_and_told",
                        ),
                        Solution(
                            "The test that a read is tried again and a change is never sent twice.",
                            "crates/af-mcp/tests/stdio.rs#a_read_is_tried_again_and_a_change_is_never_sent_twice",
                        ),
                    ],
                ),
                Goal(
                    "G1.3.8",
                    "Over the web link, only a page of an allowed origin that proves the pairing code reaches af-mcp, and the desktop's grants hold there too (WB1 to WB8).",
                    vec![
                        Context(
                            "The web link is in 1.0 only if its plan is decided by mid-January 2027 (SD20); WL3 and WL5 were decided on 14 December 2026, and WL4, WL7 and WL10 wait on the user.",
                        ),
                        Solution(
                            "The test that only an allowed origin, to the loopback host at the root, is let in.",
                            "crates/af-mcp/tests/web.rs#only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in",
                        ),
                        Solution(
                            "The test that a released af-mcp lets in only the deployed sites.",
                            "crates/af-mcp/src/web.rs#a_released_af_mcp_lets_in_only_the_deployed_sites",
                        ),
                        Solution(
                            "The test that a wrong code is refused, and after five wrong proofs the page dropped.",
                            "crates/af-mcp/tests/web.rs#a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped",
                        ),
                        Solution(
                            "The test that a code no page used in time expires.",
                            "crates/af-mcp/tests/web.rs#a_code_no_page_used_in_time_expires",
                        ),
                        Solution(
                            "The test that nothing listens before pair.",
                            "crates/af-mcp/tests/web.rs#nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused",
                        ),
                        Solution(
                            "The test that the page answers once the user lets the agent read and file, and applies nothing.",
                            "crates/af-mcp/tests/web.rs#the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing",
                        ),
                        Solution(
                            "The test that four handshakes are held at once and a fifth closed unread.",
                            "crates/af-mcp/tests/web.rs#four_handshakes_are_held_at_once_and_a_fifth_closed_unread",
                        ),
                        Challenge(
                            "The web link is ws://, not wss:// (ASVS V4.4.1, V12.3.3, GP13), accepted in writing by the maintainer on 14 December 2026.",
                            vec![Solution(
                                "The threat model's rows of the web link and its residual risk.",
                                "docs/security/threat-model.md#b6-af-mcp-and-the-page-over-the-web-link",
                            )],
                        ),
                    ],
                ),
            ],
        )],
    )
}

/// G1.4, human accountability.
fn accountability() -> Node {
    Goal(
        "G1.4",
        "AI-assisted engineering preserves human accountability and clearly communicates limitations.",
        vec![
            Strategy(
                "Argument over the approval boundaries indexed in the verification report's draft (A1 to A21), over what is recorded of an agent's work, and over what the user is told.",
                vec![
                    Goal(
                        "G1.4.1",
                        "No agent accepts, rejects or applies a proposal: no MCP tool does, and a proposal holds no Undo, Redo, Restore or Accept (A5, A6, DL9, RA10).",
                        vec![
                            Solution(
                                "The test that holds the tool list.",
                                "crates/af-agent/tests/tools.rs#the_tool_list_is_held",
                            ),
                            Solution(
                                "The test that a proposal does not hold Undo, Redo, Restore or Accept.",
                                "crates/af-review/tests/proposals.rs#pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.4.2",
                        "A proposal, a person's or one an agent filed, changes the case only when the user accepts it; previewed and closed, the case is as it was (A7, A8).",
                        vec![
                            Solution(
                                "The browser test that a person's proposal, previewed and closed, leaves the case as it was, and only Accept applies it.",
                                "ui/e2e/proposal-boundary.spec.ts#a-persons-proposal-previewed-and-closed-leaves-the-case-as-it-was-and-only-accept-applies-it",
                            ),
                            Solution(
                                "The browser test that a proposal an agent filed, previewed and closed, leaves the case as it was, and only Accept applies it.",
                                "ui/e2e/proposal-boundary.spec.ts#a-proposal-an-agent-filed-previewed-and-closed-leaves-the-case-as-it-was-and-only-accept-applies-it",
                            ),
                            Solution(
                                "The test that a preview is a read and files nothing.",
                                "crates/af-desktop/tests/link.rs#a_preview_is_a_read_and_files_nothing",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.4.3",
                        "What an agent filed is told apart from what a person filed, and a filing made from a case that has since changed is refused (MC8, MC9, MF8, MF13).",
                        vec![
                            Solution(
                                "The test that a finding's client is kept in the review report.",
                                "crates/af-review/tests/reports.rs#mf8_a_findings_client_is_kept",
                            ),
                            Solution(
                                "The test that a finding is filed from its packet with its client, and checked against it.",
                                "crates/af-api/tests/agent.rs#a_finding_is_filed_from_its_packet_with_its_client_and_checked_against_it",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.4.4",
                        "Turning Agents (MCP) on or off, connections, grants and filings are recorded where the user can audit them, without a case's text (A21, LK9, SD13).",
                        vec![
                            Solution(
                                "The test that Agents (MCP) turned on and off is logged.",
                                "crates/af-desktop/tests/link.rs#agents_turned_on_and_off_are_logged",
                            ),
                            Solution(
                                "The test that grants and filings are logged without the case's text.",
                                "crates/af-desktop/tests/link.rs#grants_and_filings_are_logged_without_the_cases_text",
                            ),
                            Solution(
                                "The test that af-mcp's log is JSON lines in the same form, naming each refusal and never the token.",
                                "crates/af-mcp/tests/stdio.rs#af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.4.5",
                        "The AI risks and known limitations are documented.",
                        vec![Solution(
                            "The AI risks and known limitations, in the OWASP self-assessment.",
                            "docs/security/owasp.md#ai-risks-and-known-limitations",
                        )],
                    ),
                    Undeveloped(
                        "G1.4.6",
                        "The installation, configuration and security guide tells the user what an agent can and cannot do, and how to remove what the application keeps (SR13).",
                        vec![],
                    ),
                ],
            ),
            Challenge(
                "Nothing evaluates how well an agent reviews or proposes: #712's AI evaluation suite comes after 1.0, and a person accepting a harmful proposal is a judgement the application only shows before it is made.",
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
            Strategy(
                "Argument over the security requirements assessed, and over the checks every change to main must pass, as the OWASP self-assessment lists them.",
                vec![
                    Context(
                        "TM1 (how a change reaches main and what CI may hold) was proposed by the threat model and decided by the maintainer on 15 December 2026.",
                    ),
                    Goal(
                        "G1.5.1",
                        "The applicable security requirements are identified and assessed: ASVS 5.0 Level 2 requirement by requirement, and NIST SSDF by practice.",
                        vec![
                            Solution(
                                "The ASVS 5.0 Level 2 assessment, one row for each of its 253 requirements (SR10).",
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
                        "Every change is analysed for security defects before it reaches main.",
                        vec![
                            Solution(
                                "The CodeQL job, security-extended, on Rust and TypeScript.",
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
                        "The readers of untrusted input are fuzzed under AddressSanitizer: a case file, a review report, a recovery copy, af-mcp's arguments and af-link's lines (NB3, SD12).",
                        vec![
                            Solution(
                                "The Fuzzing job, weekly and by hand, ten minutes a target.",
                                ".github/workflows/security.yml#fuzz",
                            ),
                            Solution(
                                "The Fuzz targets job, which builds the targets and runs each over its seeds on every change.",
                                ".github/workflows/security.yml#fuzz-targets",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.4",
                        "A test-only switch acts only in the build for the tests, never in what ships (PG5, TM3).",
                        vec![
                            Context("TM3 was accepted by the maintainer on 14 December 2026."),
                            Solution(
                                "The check that fails when the built interface names a test-only switch.",
                                "ui/scripts/check-dist.mjs#switchesIn",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.5.5",
                        "A release build of the desktop application cannot load the development server, has no devtools, and holds its page to a CSP with form-action, base-uri and frame-ancestors at 'none' (PG4, SD15).",
                        vec![
                            Context(
                                "The running release build is checked on Windows alone; macOS and Linux are sent the same policy and built with the same features.",
                            ),
                            Solution(
                                "The Desktop job, which checks that a release build without custom-protocol does not compile, and starts a release build whose page tries a form, a base address, a frame of itself and the devtools.",
                                ".github/workflows/ci.yml#desktop",
                            ),
                            Solution(
                                "The configuration check's test that a policy without each directive at 'none' is refused.",
                                ".github/scripts/test_check_tauri_config.py#test_a_policy_without_each_directive_at_none_is_refused",
                            ),
                            Solution(
                                "The configuration check's test that turning on Tauri's devtools feature is refused.",
                                ".github/scripts/test_check_tauri_config.py#test_a_manifest_that_turns_devtools_on_is_refused",
                            ),
                        ],
                    ),
                ],
            ),
            Challenge(
                "ASVS 5.0 Level 2 is not met in full: 0 requirements are not yet met and 1 partly, 10 are accepted in writing, and the gaps no step closes are #920.",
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
                "Argument over the threat model's boundaries of what the software is made of: dependencies, DATUM and the catalogue (B10), and the build and release path (B11).",
                vec![
                    Goal(
                        "G1.6.1",
                        "Every crate and npm package is pinned in a lockfile and checked for known vulnerabilities on every change, and every crate for its licence and its source too (DE1, DE2).",
                        vec![
                            Solution(
                                "The cargo-deny job, with its check that chrono is in no build (SD8).",
                                ".github/workflows/security.yml#cargo-deny",
                            ),
                            Solution(
                                "cargo-deny's configuration of where crates may come from: crates.io alone.",
                                "deny.toml#sources",
                            ),
                            Solution(
                                "The osv-scanner job, over both lockfiles.",
                                ".github/workflows/security.yml#osv-scanner",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.6.2",
                        "A software bill of materials is made on every run of the Security workflow.",
                        vec![Solution(
                            "The SBOM job (CycloneDX).",
                            ".github/workflows/security.yml#sbom",
                        )],
                    ),
                    Goal(
                        "G1.6.3",
                        "The SCCG catalogue the review checks against is built in from its pinned version, and checked as its contract requires (DE3).",
                        vec![
                            Solution(
                                "The test that the built-in catalogue is the SCCG release the submodule is pinned to.",
                                "crates/af-sccg/tests/catalogue.rs#sg1_the_built_in_catalogue_is_the_pinned_release",
                            ),
                            Solution(
                                "The test that each check refuses what it is for.",
                                "crates/af-sccg/tests/catalogue.rs#sg2_each_check_refuses_what_it_is_for",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.6.4",
                        "No secret is in the repository or its history (RL1).",
                        vec![Solution(
                            "The gitleaks job.",
                            ".github/workflows/security.yml#gitleaks",
                        )],
                    ),
                    Goal(
                        "G1.6.5",
                        "The packages carry no updater, and claim no other tool's files (RL4, RL5).",
                        vec![
                            Solution(
                                "The Desktop configuration job's check of the packages' configuration.",
                                ".github/workflows/security.yml#tauri-config",
                            ),
                            Solution(
                                "The test that the NSIS hooks are wired and name the .sacm association.",
                                "crates/af-desktop/tests/packaging.rs#the_nsis_hooks_are_wired_and_name_the_sacm_association",
                            ),
                        ],
                    ),
                    Goal(
                        "G1.6.6",
                        "The plugin and the bundle give an agent af-mcp's tools and nothing more (RL6, DI6).",
                        vec![
                            Solution(
                                "The test that the pass reviewer may call only af-mcp's reading and filing tools.",
                                "crates/af-mcp/tests/distribution.rs#the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools",
                            ),
                            Solution(
                                "The test that a plugin that breaks the reference or its rules is refused.",
                                "crates/xtask/src/distribution.rs#a_plugin_that_breaks_the_reference_or_its_rules_is_refused",
                            ),
                        ],
                    ),
                    Undeveloped(
                        "G1.6.7",
                        "Each release artifact is built in CI from a clean checkout of its tag, with GitHub's artifact attestation, SHA-256 checksums, its own SBOM and a licence report (GP10, SR12, SD18, SD19).",
                        vec![],
                    ),
                ],
            ),
            Challenge(
                "The interface's npm packages are updated by hand, their provenance is not verified in CI, and their licences are not checked in CI until SR12's licence report (DE2).",
                vec![Solution(
                    "The threat model's row DE2.",
                    "docs/security/threat-model.md#b10-dependencies-datum-and-the-catalogue",
                )],
            ),
            Challenge(
                "glib 0.18, which Tauri reaches through GTK 3 on Linux, is unsound (#690), and is not yet accepted in a release statement (NB4, GP14).",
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
        vec![Strategy(
            "Argument over how a finding is recorded, placed and given a time to be fixed, and over what is accepted at the release.",
            vec![
                Goal(
                    "G1.7.1",
                    "Each of #712's ten threats is restated for the code, with its residual risk and its owner.",
                    vec![Solution(
                        "The threat model's table of #712's ten threats.",
                        "docs/security/threat-model.md#712s-ten-threats",
                    )],
                ),
                Goal(
                    "G1.7.2",
                    "Each gap found is recorded and placed in a step of the plan or an issue.",
                    vec![
                        Solution(
                            "The threat model's gaps, GP1 to GP20, each with where it goes.",
                            "docs/security/threat-model.md#gaps",
                        ),
                        Solution(
                            "Where the ASVS assessment's gaps go.",
                            "docs/security/asvs-5-l2.md#where-the-gaps-go",
                        ),
                    ],
                ),
                Goal(
                    "G1.7.3",
                    "The time within which a vulnerability found in what ships is fixed is stated, by its severity (SD22).",
                    vec![Solution(
                        "The remediation time frames in the security policy.",
                        "SECURITY.md#remediation-time-frames",
                    )],
                ),
                Undeveloped(
                    "G1.7.4",
                    "At the release, every exception and open finding is read again, none is past its time frame, and each still open is accepted in writing in the release security statement (SR15, SD6, SD9).",
                    vec![],
                ),
            ],
        )],
    )
}

/// G1.8, this case.
fn this_case() -> Node {
    Goal(
        "G1.8",
        "The assurance case accurately reflects the tested software release and available evidence.",
        vec![Strategy(
            "Argument over how this case is made and checked, and over what ties its evidence to the release.",
            vec![
                Goal(
                    "G1.8.1",
                    "Every Solution of this case names an artifact that is in the repository: a file, a test's function, a workflow's job or a section of a page.",
                    vec![Solution(
                        "The test that every evidence location in this case names what is in the repository.",
                        "crates/af-api/tests/security_case.rs#every_evidence_location_in_the_security_case_names_what_is_in_the_repository",
                    )],
                ),
                Goal(
                    "G1.8.2",
                    "This case is one the application writes: it reads strictly and is written again unchanged, and its problem list holds nothing but SCCG's pre-check that its evidence is not fixed to a version (EV.8), which pinning it to the release removes.",
                    vec![Solution(
                        "The test that the security case opens with no problem but those it reports on purpose.",
                        "crates/af-api/tests/security_case.rs#the_security_case_opens_with_no_problem_but_those_it_reports_on_purpose",
                    )],
                ),
                Goal(
                    "G1.8.3",
                    "This case is made by the core's own commands from its generator, and the file is what the generator makes now.",
                    vec![Solution(
                        "The test that the security case is what its generator makes.",
                        "crates/af-api/tests/security_case.rs#the_security_case_is_what_its_generator_makes",
                    )],
                ),
                Undeveloped(
                    "G1.8.4",
                    "Each piece of evidence is tied to the release commit and the CI run or nightly report that holds it (SR15, SD17).",
                    vec![Context(
                        "At the release checkpoint the case is made again with the release commit and date, which each Solution then cites as its artifact's version and date.",
                    )],
                ),
                Undeveloped(
                    "G1.8.5",
                    "This case has been reviewed by a person, and with an agent against SCCG, and accepted (#712, section 7).",
                    vec![],
                ),
            ],
        )],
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
    let mut core = Core::without_fonts(Style::default(), "en");
    if let OpenResult::Refused(refusal) = core.new_case("Assurance Forge 1.0 security", "Security")
    {
        return Err(format!("new case refused: {}", refusal.code));
    }
    let root = core
        .outline()
        .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
        .ok_or("the new case has no G1")?;
    let mut made = Made {
        core,
        pin,
        baseline,
        counts: Counts::default(),
        strategies: std::collections::HashSet::new(),
    };
    let Goal(identifier, statement, under) = argument() else {
        return Err("the argument is not a Goal".to_owned());
    };
    made.texts(&root, identifier, statement)?;
    made.under(&root, identifier, under)?;
    if let Some(left) = made.baseline.evidence.first() {
        return Err(format!("the baseline's {}: no Solution", left.location));
    }
    match made.core.write() {
        WriteResult::Written { xmi, .. } => Ok(xmi),
        WriteResult::Refused { code } => Err(format!("not written: {code}")),
    }
}

/// How many of each node the case holds, as made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub goals: usize,
    pub undeveloped: usize,
    pub strategies: usize,
    pub solutions: usize,
    pub contexts: usize,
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
            Context(_) => {
                counts.contexts += 1;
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
    count(&argument(), &mut counts);
    counts
}

struct Made<'a> {
    core: Core,
    pin: Option<Pin<'a>>,
    /// The baseline, its evidence those no Solution has been made for yet.
    baseline: Baseline,
    /// The numbers given so far, for the identifiers numbered in order.
    counts: Counts,
    /// The Strategies' identifiers given so far.
    strategies: std::collections::HashSet<String>,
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
                self.under(&id, identifier, under)
            }
            Undeveloped(identifier, statement, under) => {
                if !under.iter().all(|node| matches!(node, Context(_))) {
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
                applied(
                    &format!("{identifier}'s location"),
                    self.core
                        .set_evidence_location(&id, None, EVIDENCE_PACKAGE, location),
                )?;
                self.artifact(&id, &identifier, location)
            }
            Context(statement) => {
                self.counts.contexts += 1;
                let identifier = format!("C{}", self.counts.contexts);
                let id = self.add(parent, ElementKind::Context)?;
                self.texts(&id, &identifier, statement)
            }
            Assumption(statement) => {
                self.counts.assumptions += 1;
                let identifier = format!("A{}", self.counts.assumptions);
                let id = self.add(parent, ElementKind::Assumption)?;
                self.texts(&id, &identifier, statement)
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

fn applied(what: &str, result: EditResult) -> Result<(), String> {
    match result {
        EditResult::Applied { .. } => Ok(()),
        other => Err(format!("{what}: {other:?}")),
    }
}
