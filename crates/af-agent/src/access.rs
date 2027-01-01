//! What each tool needs before it is answered, and where it is answered:
//! on a case file, over the desktop link, over the web link (MF3, DL3,
//! DL6, DL7, DL11, WL7). af-mcp's reference page
//! (`docs/reference/mcp.md`, made by `cargo xtask mcp-reference`) reads it,
//! and tests hold it to what the code does: af-api's `tests/access.rs` to
//! the application's side of both links (`af_api::agents::AgentSide`),
//! af-mcp's `tests/access.rs` to the file mode.
//!
//! It records; it decides nothing. What a call needs is decided where it
//! is answered. A change there to the modes, the case a tool needs, its
//! grant or the library that this does not follow fails those tests. The
//! codes particular to each tool ([`Access::particular`],
//! [`OwnForm::refusals`]) are recorded from reading the code: no test
//! makes each happen, and the page says so.

use crate::codes;

/// What the user must allow in the application before a tool is answered
/// over a link (DL6, DL7, DL14). On a case file nothing is asked: the
/// folders the user gave af-mcp (`--allow`) are what it may read (MF3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    /// Nothing: the tool reads no case.
    None,
    /// Reading the case open, per client and per case (DL6).
    Read,
    /// Reading, then filing findings, marks and proposals in its review,
    /// per client (DL7).
    File,
    /// As [`Grant::File`], but reading alone with `preview`, which files
    /// nothing (`propose`, DL9).
    FileUnlessPreview,
    /// Reading, then saving the case and its review, per client and per
    /// case, never kept past it (SG7 of the agent save plan).
    Save,
    /// Reading, then reading the files the case cites, per client and per
    /// case, never kept past it (#1025).
    CitedFiles,
}

/// Whether a tool is answered in a mode, or refused there with a code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Answered,
    Refused(&'static str),
}

/// What one tool needs, and where it is answered.
#[derive(Clone, Copy, Debug)]
pub struct Access {
    pub tool: &'static str,
    pub grant: Grant,
    /// It reads the user's pattern library, which the user shares only
    /// with reading, when they include it (TP15, #900): until they do,
    /// `patterns` lists none of it and `pattern` refuses a key of it
    /// (AF-MCP-026, in its `particular`).
    pub library: bool,
    /// It needs a case open: refused with AF-MCP-001 when none is.
    pub case: bool,
    /// With af-mcp on a case file and no application (step 1).
    pub file: Mode,
    /// Over the link to the desktop application (step 2) or to the web
    /// page (step 3): both are answered by `af_api::agents::AgentSide`
    /// (WL1), and af-mcp refuses the same tools before either (DL11, WL7).
    pub link: Mode,
    /// af-mcp answers it itself, in every mode: it is never sent over a
    /// link.
    pub own: bool,
    /// A form of the tool af-mcp answers itself, in every mode, with no
    /// grant and no case open, when given this argument.
    pub own_form: Option<OwnForm>,
    /// The codes particular to the tool that af-mcp or the application's
    /// side refuses it with, beside those the fields above give and those
    /// every tool can meet ([`Access::refusals`]). The core's own codes,
    /// which a refusal of the core passes on (MF9), are not listed.
    pub particular: &'static [&'static str],
}

/// A form of a tool af-mcp answers itself (MF3): `pattern` with `path`,
/// a pattern file of an allowed folder, which the application is allowed
/// none of.
#[derive(Clone, Copy, Debug)]
pub struct OwnForm {
    /// The argument that makes it this form.
    pub argument: &'static str,
    /// The codes it is refused with, beside AF-MCP-011.
    pub refusals: &'static [&'static str],
}

impl Access {
    /// Every code af-mcp or the application's side can refuse the tool
    /// with, in order: those its fields give, those every tool can meet,
    /// and its own. Not the core's (MF9).
    pub fn refusals(&self) -> Vec<&'static str> {
        // Any call can fail on a fault of Assurance Forge's own, a panic,
        // refused and logged (V16.3.4, #920), and every call after it is
        // refused (#1144).
        let mut said = vec![codes::ARGUMENT, codes::FAILED, codes::STOPPED];
        // Any answer has a largest size; a tool that may change something
        // is told that it was done (MC7, MF30).
        let reads = crate::tool(self.tool).is_some_and(|tool| tool.read_only);
        said.push(if reads {
            codes::ANSWER_TOO_LARGE
        } else {
            codes::DONE_NOT_SENT
        });
        // Its preview reads.
        if matches!(self.grant, Grant::FileUnlessPreview) {
            said.push(codes::ANSWER_TOO_LARGE);
        }
        if self.case {
            said.push(codes::NO_CASE);
        }
        match self.grant {
            Grant::None => {}
            Grant::Read => said.extend([codes::ASKED_TO_READ, codes::NOT_NOW]),
            Grant::File | Grant::FileUnlessPreview => {
                said.extend([codes::ASKED_TO_READ, codes::ASKED_TO_FILE, codes::NOT_NOW])
            }
            Grant::Save => {
                said.extend([codes::ASKED_TO_READ, codes::ASKED_TO_SAVE, codes::NOT_NOW])
            }
            Grant::CitedFiles => said.extend([
                codes::ASKED_TO_READ,
                codes::ASKED_TO_READ_FILES,
                codes::NOT_NOW,
                codes::CITED_NOT_NOW,
            ]),
        }
        for mode in [self.file, self.link] {
            if let Mode::Refused(code) = mode {
                said.push(code);
            }
        }
        // Several applications: every call but `status` is refused, and
        // af-mcp's own are answered before one is looked for (DL4).
        if !self.own && self.tool != "status" {
            said.push(codes::SEVERAL);
        }
        // Sent over a link that may close during the call (DL3, WL8).
        if !self.own && self.link == Mode::Answered {
            said.push(codes::LINK_CLOSED);
        }
        said.extend(self.particular);
        if let Some(form) = self.own_form {
            said.extend(form.refusals);
        }
        said.sort_unstable();
        said.dedup();
        said
    }
}

/// The `AF-MCP-*` codes no tool is refused with: af-mcp and the web page
/// say them to each other as the page connects (WL5, WL6), and the page
/// tells its user.
pub const TO_THE_PAGE: &[&str] = &[codes::NOT_PAIRED, codes::CODE_MISMATCH, codes::ANOTHER_PAGE];

/// The codes only a tool a build of af-mcp has of its own is refused with
/// (MF28): none of [`ACCESS`] is.
pub const OF_A_BUILD: &[&str] = &[codes::ONLY_OPEN];

const ANSWERED: Mode = Mode::Answered;

/// af-mcp's refusal of a review report it cannot write beside the case,
/// the code a person's Save Review meets too.
const NOT_WRITABLE: &str = "AF-SAVE-005";

/// What `save` and `save_review` are refused with, beside their grant: on a
/// file, af-mcp's own refusals of a report it cannot write; over the link,
/// the browser's (AF-MCP-035) and the desktop's where File ▸ Save would ask
/// (AF-MCP-033, AF-MCP-034) or a file changed on disk (AF-SAVE-004,
/// AF-REPORT-016) or not read to tell (AF-SAVE-015, AF-REPORT-017), or a
/// report whose file the case links to (AF-REPORT-018) or that is behind a
/// link to another computer (AF-REPORT-020).
const SAVE_REFUSALS: &[&str] = &[
    codes::NOT_ALLOWED,
    codes::REPORT_CHANGED,
    NOT_WRITABLE,
    codes::NO_FILE_TO_SAVE,
    codes::REPORT_PLACE_TAKEN,
    codes::BROWSER_CANNOT_SAVE,
    // The desktop's save, as the user's (SG6): the case written wrong, the
    // file changed on disk or not read to tell, the case or the review
    // changed meanwhile, a
    // GSN Metamodel file open read-only, the report not read back.
    "AF-SAVE-002",
    "AF-SAVE-003",
    "AF-SAVE-004",
    "AF-SAVE-006",
    "AF-SAVE-013",
    "AF-SAVE-015",
    "AF-REPORT-009",
    "AF-REPORT-010",
    "AF-REPORT-016",
    "AF-REPORT-017",
    "AF-REPORT-018",
    "AF-REPORT-020",
];

/// What `cited_file` is refused with, beside its grant (#1025): the
/// application's, of the node and its location (AF-MCP-038 to 041) and the
/// browser's (AF-MCP-037); af-mcp's, of the file it reads (AF-MCP-002,
/// 042 to 044).
const CITED_REFUSALS: &[&str] = &[
    codes::NOT_ALLOWED,
    codes::BROWSER_CANNOT_READ_FILES,
    codes::CITES_NO_FILE,
    codes::NO_LOCATION,
    codes::SEVERAL_LOCATIONS,
    codes::WEB_ADDRESS,
    codes::CITED_MISSING,
    codes::CITED_TOO_LARGE,
    codes::FORMAT_NOT_READ,
    codes::LINKED_ELEMENT,
];

/// Each tool of [`crate::TOOLS`], in its order.
pub const ACCESS: &[Access] = &[
    Access {
        tool: "status",
        grant: Grant::None,
        library: false,
        case: false,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[],
    },
    Access {
        tool: "cases",
        grant: Grant::None,
        library: false,
        case: false,
        file: ANSWERED,
        link: Mode::Refused(codes::APPLICATION_DECIDES),
        own: false,
        own_form: None,
        particular: &[codes::NOT_ALLOWED],
    },
    Access {
        tool: "open_case",
        grant: Grant::None,
        library: false,
        case: false,
        file: ANSWERED,
        link: Mode::Refused(codes::APPLICATION_DECIDES),
        own: false,
        own_form: None,
        particular: &[
            codes::NOT_ALLOWED,
            codes::NOT_A_CASE,
            codes::REVIEW_NOT_SAVED,
            codes::LANGUAGE_NOT_HELD,
        ],
    },
    Access {
        tool: "case_overview",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[],
    },
    Access {
        tool: "element",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::LINKED_ELEMENT],
    },
    // On a file nothing is asked: the folders the user gave af-mcp are the
    // consent (MF3, RA8), as for save_review.
    Access {
        tool: "cited_file",
        grant: Grant::CitedFiles,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: CITED_REFUSALS,
    },
    Access {
        tool: "argument_tree",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::CURSOR],
    },
    Access {
        tool: "find",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::CURSOR],
    },
    Access {
        tool: "problems",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::CURSOR],
    },
    // With no case open, af-mcp answers with the pattern files of its
    // folders alone.
    Access {
        tool: "patterns",
        grant: Grant::Read,
        library: true,
        case: false,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[],
    },
    // By `copy` or `library`; by `path`, af-mcp reads the file itself.
    Access {
        tool: "pattern",
        grant: Grant::Read,
        library: true,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: Some(OwnForm {
            argument: "path",
            refusals: &[
                codes::NOT_ALLOWED,
                codes::NOT_A_CASE,
                codes::ANSWER_TOO_LARGE,
            ],
        }),
        particular: &[codes::LIBRARY_UNKNOWN, codes::LIBRARY_NOT_SHARED],
    },
    Access {
        tool: "review",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::CURSOR],
    },
    Access {
        tool: "review_changes",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::CURSOR],
    },
    Access {
        tool: "review_request",
        grant: Grant::Read,
        library: false,
        case: true,
        file: Mode::Refused(codes::ONLY_IN_APPLICATION),
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::NOT_THE_LATEST_REQUEST],
    },
    Access {
        tool: "guidelines",
        grant: Grant::None,
        library: false,
        case: false,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[],
    },
    Access {
        tool: "review_packet",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::REVIEW_STOPPED,
            codes::LINKED_ELEMENT,
            codes::PACKET_TOO_LARGE,
        ],
    },
    Access {
        tool: "review_packets",
        grant: Grant::Read,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::REVIEW_STOPPED,
            // With `request` alone.
            codes::ONLY_IN_APPLICATION,
            codes::NOT_THE_LATEST_REQUEST,
            // Of one node, which the answer says it passes over.
            codes::LINKED_ELEMENT,
            codes::PACKET_TOO_LARGE,
            codes::NOT_PERFORMED,
        ],
    },
    Access {
        tool: "record_reviews",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::REVIEW_STOPPED,
            // With `request` alone.
            codes::ONLY_IN_APPLICATION,
            codes::NOT_THE_LATEST_REQUEST,
            // Of one node, which the answer says beside the others.
            codes::STATE_CHANGED,
            codes::FINDINGS_BATCH,
            codes::FINDINGS_NOT_NOW,
            codes::OVER_A_BATCH,
        ],
    },
    Access {
        tool: "file_finding",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::STATE_CHANGED,
            codes::REVIEW_STOPPED,
            // A batch of findings filed: the user is asked (#1151).
            codes::FINDINGS_BATCH,
            codes::FINDINGS_NOT_NOW,
        ],
    },
    Access {
        tool: "mark_nothing_found",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::STATE_CHANGED, codes::REVIEW_STOPPED],
    },
    Access {
        tool: "assess",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::STATE_CHANGED, codes::REVIEW_STOPPED],
    },
    Access {
        tool: "cite_finding",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::STATE_CHANGED,
            codes::NOT_PRIOR,
            codes::REVIEW_STOPPED,
        ],
    },
    Access {
        tool: "no_longer_applies",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[
            codes::STATE_CHANGED,
            codes::NOT_PRIOR,
            codes::REVIEW_STOPPED,
        ],
    },
    Access {
        tool: "amend_finding",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::NOT_THIS_REVIEW, codes::REVIEW_STOPPED],
    },
    Access {
        tool: "withdraw_finding",
        grant: Grant::File,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::NOT_THIS_REVIEW, codes::REVIEW_STOPPED],
    },
    // Of the change file the user has open, which only the application holds.
    Access {
        tool: "change_impact",
        grant: Grant::Read,
        library: false,
        case: true,
        file: Mode::Refused(codes::ONLY_IN_APPLICATION),
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::NO_CHANGE_FILE, codes::CURSOR],
    },
    Access {
        tool: "suggest_decision",
        grant: Grant::File,
        library: false,
        case: true,
        file: Mode::Refused(codes::ONLY_IN_APPLICATION),
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::NO_CHANGE_FILE, codes::REVIEW_STOPPED],
    },
    // On a file the folders allowed are the consent (RA8); over the link it
    // is `save` of the review alone, under save's grant (SG8).
    Access {
        tool: "save_review",
        grant: Grant::Save,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: SAVE_REFUSALS,
    },
    // Written by the desktop; refused by the web page (SG6, question 4).
    Access {
        tool: "save",
        grant: Grant::Save,
        library: false,
        case: true,
        file: ANSWERED,
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: SAVE_REFUSALS,
    },
    Access {
        tool: "pair",
        grant: Grant::None,
        library: false,
        case: false,
        file: ANSWERED,
        link: ANSWERED,
        own: true,
        own_form: None,
        particular: &[codes::WEB_PORT_TAKEN],
    },
    // Nothing is asked on a file, so no ask has an outcome there.
    Access {
        tool: "outcome",
        grant: Grant::None,
        library: false,
        case: false,
        file: Mode::Refused(codes::ARGUMENT),
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[],
    },
    Access {
        tool: "propose",
        grant: Grant::FileUnlessPreview,
        library: false,
        case: true,
        file: Mode::Refused(codes::NEEDS_APPLICATION),
        link: ANSWERED,
        own: false,
        own_form: None,
        particular: &[codes::STATE_CHANGED, codes::REVIEW_STOPPED],
    },
];

/// What the tool `name` needs, and where it is answered.
pub fn access(name: &str) -> Option<&'static Access> {
    ACCESS.iter().find(|access| access.tool == name)
}
