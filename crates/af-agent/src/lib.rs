//! What an external agent may ask of Assurance Forge, and what it is
//! answered (milestone 5, step 1; "Agents over MCP on a file" in
//! `ARCHITECTURE.md`, MF1 to MF16).
//!
//! Each MCP tool is a request and an answer, as Rust types with JSON
//! schemas: the tool list ([`TOOLS`]) is built from them, so what af-mcp
//! offers and what the core answers cannot drift apart. `af-api` answers a
//! [`Request`] on its `Core` (`Core::answer`), so the desktop, the web page
//! and af-mcp on a file give the same answer to the same case. A refusal is
//! a code with its arguments, never a sentence (the core's rule); af-mcp
//! adds what each code means beside it, from [`meanings`] (MF15).
//!
//! Text read from a case is data: it is in fields of an answer, never in a
//! tool's description, a prompt or an instruction (MF10).

pub mod access;
pub mod conforms;
pub mod grants;
pub mod link;
pub mod meanings;

mod answers;
mod case;
pub mod change;
mod find;
mod patterns;
mod prompts;
mod requests;
mod review;
mod tools;

pub use answers::{
    Answer, Cases, Guidelines, Of, Opened, OutcomeAnswer, Paired, Refusal, SaveAnswer, SaveState,
    Saved, Status,
};
pub use case::{
    Acp, ArchitectureView, Argument, Away, CitedArtifact, CitedFile, CitedResource, Cites,
    ContractParticipant, ContractTable, Count, CoveredInput, CrossReference, Element, GoalMatch,
    HeldConsistent, Line, ModuleRelationship, Multiplicity, Names, NodeRef, NodeToken, Overview,
    Problem, Problems, TableElement, Tree, TreeRow,
};
pub use find::{FindAnswer, FindRequest, FindRow, FoundCount, FoundInstead, FoundNode, FoundText};
pub use meanings::{explain, explain_with, meaning, refusal_meaning};
pub use patterns::{
    FormAlternative, FormBall, FormChoice, FormParameter, PatternListed, PatternParameter,
    PatternRead, PatternSummary, PatternText, Patterns,
};
pub use prompts::{PROMPTS, Prompt, prompt};
pub use requests::{
    AmendFinding, AskedReview, AssessGuideline, AssessGuidelines, AssessRequest, CITED_PAGE_BYTES,
    CiteRequest, CitedFileRequest, CitedLocation, DEFAULT_CITED_LINES, DEFAULT_LIMIT, Doubt,
    ElementRequest, FileFinding, FoundProblem, GivenReview, GuidelinesRequest, InApplication,
    KnownTexts, MAX_CITED_LINES, MAX_DEPTH, MAX_FINDINGS_AT_ONCE, MAX_LIMIT, MAX_PACKET_NODES,
    MAX_REVIEWS, MAX_WAIT, MAX_WHOLE_GUIDELINES, MarkRequest, NoLongerAppliesRequest, NodeReview,
    Nothing, OpenCase, OutcomeRequest, PACKET_GUIDELINE_FIELDS, PacketRequest, PacketsRequest,
    PairRequest, PatternRequest, ProblemsRequest, ProposeRequest, ProposedCommand,
    REQUEST_NODES_LISTED, RecordReviews, Request, ReviewChangesRequest, ReviewRequest, TreeRequest,
    WhichRequest, WithdrawFinding, is_web_address,
};
pub use review::{
    Assessment, CannotJudge, DescriptionKept, Filed, Finding, Mark, NodePacket, Packet, Packets,
    Proposal, Proposed, Reason, Recorded, RecordedNode, Renamed, Requested, RequestedNode,
    Resolved, Review, ReviewChanges, ReviewRequested, SaidNoLonger, SharedData, Skipped,
    SkippedNode, Warning,
};
pub use schemars::Schema;
pub use tools::{
    Call, INSTRUCTIONS, RESOURCE_TEMPLATES, RESOURCES, REVIEW_ANOTHER_ROLE, REVIEW_EVIDENCE, TOOLS,
    Tool, WRITING, WRITING_FINDINGS, WRITING_NODES, call, cursor, limit, read_cursor, tool,
};

/// The `AF-MCP-*` codes (MF5 to MF13; DL of step 2).
pub mod codes {
    /// No case is open.
    pub const NO_CASE: &str = "AF-MCP-001";
    /// The path is not inside a folder af-mcp was allowed, or none was; or
    /// the review report's folder is not, or the report is a link (MF3).
    pub const NOT_ALLOWED: &str = "AF-MCP-002";
    /// The file cannot be read, or is not a SACM file the core opens.
    pub const NOT_A_CASE: &str = "AF-MCP-003";
    /// The case has changed, or is another, since the `state` given; for
    /// `propose`, why it is not made against the case now ([`super::since`]).
    pub const STATE_CHANGED: &str = "AF-MCP-006";
    /// Proposals need the application: refused on a file.
    pub const NEEDS_APPLICATION: &str = "AF-MCP-008";
    /// The report beside the case changed since it was read.
    pub const REPORT_CHANGED: &str = "AF-MCP-010";
    /// An argument the tool does not take, of the wrong type, missing, over
    /// its cap, or a value it does not take.
    pub const ARGUMENT: &str = "AF-MCP-011";
    /// A cursor of another answer, case, opening or answerer; with `since`
    /// as its argument, a place `review_changes` was given of another
    /// review, opening or answerer (AU7).
    pub const CURSOR: &str = "AF-MCP-012";
    /// The review has findings or marks not saved: another case is not
    /// opened over them unless they are to be discarded.
    pub const REVIEW_NOT_SAVED: &str = "AF-MCP-016";
    /// Several applications are running with Agents (MCP) on: none is
    /// chosen (DL4).
    pub const SEVERAL: &str = "AF-MCP-007";
    /// On the link, the application decides which case is open (DL11):
    /// `cases` and `open_case` are refused. Saving is `save`, asked of the
    /// user (SG8 of the agent save plan).
    pub const APPLICATION_DECIDES: &str = "AF-MCP-013";
    /// The link closed during a call: a change may or may not have been
    /// made, and is not sent again (DL3).
    pub const LINK_CLOSED: &str = "AF-MCP-014";
    /// Asked in the application whether the client may read the case: the
    /// user has not answered yet; the ask's id is the argument (DL6).
    pub const ASKED_TO_READ: &str = "AF-MCP-004";
    /// The user did not allow it, reading or filing, until the case is
    /// opened again (DL6, DL7).
    pub const NOT_NOW: &str = "AF-MCP-005";
    /// Asked in the application whether the client may file: the user has
    /// not answered yet; the ask's id is the argument (DL7).
    pub const ASKED_TO_FILE: &str = "AF-MCP-009";
    /// Only the application has a selection and the user's review
    /// requests: on a file, `review_request` is refused (DL16).
    pub const ONLY_IN_APPLICATION: &str = "AF-MCP-017";
    /// The review request named is not the user's active one: they asked
    /// again since, withdrew it, or opened or closed a case. The arguments
    /// are the request named and the active one, if any (DL17).
    pub const NOT_THE_LATEST_REQUEST: &str = "AF-MCP-018";
    /// `pair`: the web link cannot listen, its port on 127.0.0.1 being
    /// taken, by another af-mcp or another program; the port is the
    /// argument (WL4).
    pub const WEB_PORT_TAKEN: &str = "AF-MCP-019";
    /// To a page: af-mcp holds no pairing code, or the one it was given
    /// expired before a page used it, or was dropped after wrong proofs
    /// (WL5). The user gives the agent the page's code again.
    pub const NOT_PAIRED: &str = "AF-MCP-020";
    /// To a page: its proof of the pairing code is wrong; or, said by the
    /// page, af-mcp's (WL5). The code the agent was given is not the
    /// page's.
    pub const CODE_MISMATCH: &str = "AF-MCP-021";
    /// To a page: another page is connected; one page at a time (WL6).
    pub const ANOTHER_PAGE: &str = "AF-MCP-022";
    /// `cite_finding`, `no_longer_applies`: the finding was filed in the
    /// review this session is doing, not an earlier review; only a prior
    /// finding is cited, or said no longer to apply (MF17, MF18, #832). Its
    /// id is the argument.
    pub const NOT_PRIOR: &str = "AF-MCP-023";
    /// `review_packet`, `file_finding`, `mark_nothing_found`,
    /// `cite_finding`, `no_longer_applies` and `propose`: the user stopped the review this is
    /// part of (RP6, RP8 of the review progress plan). They cancelled the
    /// review request the first argument names, and this call is on one of
    /// its nodes, until they ask again; or this session took that request
    /// with `review_request` and the user asked again since, the new
    /// request being the second argument, until the session takes it.
    pub const REVIEW_STOPPED: &str = "AF-MCP-024";
    /// `pattern`: no pattern of the application's library has the key
    /// given, which is the argument. The library changed since `patterns`
    /// listed it, or there is no application: on a file af-mcp has no
    /// library (TP15, #900).
    pub const LIBRARY_UNKNOWN: &str = "AF-MCP-025";
    /// `pattern`: the key given, which is the argument, names a pattern of
    /// the application's library, and the user has not shared their
    /// library with this client: they did not include it when they allowed
    /// reading, or stopped sharing it since (TP15, #900).
    pub const LIBRARY_NOT_SHARED: &str = "AF-MCP-026";
    /// `element`, `review_packet`: the id given, which is the argument, is
    /// qualified `file#id`, an element of a file the case cites by `href`
    /// (module files plan SF6). That file is read-only here, and not
    /// reviewed in this case: read the away element that cites it.
    pub const LINKED_ELEMENT: &str = "AF-MCP-027";
    /// `amend_finding`, `withdraw_finding`: the finding, whose id is the
    /// argument, is not one this session filed in the review it is doing
    /// (MF17; #997): another client's or session's, an earlier review's, or
    /// one a person edited, confirmed or removed since. Only a slip in what
    /// this session filed is corrected by it.
    pub const NOT_THIS_REVIEW: &str = "AF-MCP-028";
    // AF-MCP-029 and AF-MCP-030 refused a challenge by a setting that is gone
    // (CR17 of the challenge round): neither number is used again.
    /// `open_case` with a `language` the case holds no text in (#806): the
    /// language asked is the first argument, the case's languages follow.
    /// The case open stays as it was.
    pub const LANGUAGE_NOT_HELD: &str = "AF-MCP-031";
    /// Asked in the application whether the client may save the case and
    /// its review (SG7 of the agent save plan): the user has not answered
    /// yet; the ask's id is the argument.
    pub const ASKED_TO_SAVE: &str = "AF-MCP-032";
    /// `save`: the case has no file to save to (a dropped file, a new
    /// case), so saving it would open the save dialog (SG6): the user
    /// saves it first with Save As….
    pub const NO_FILE_TO_SAVE: &str = "AF-MCP-033";
    /// `save`: the review has no report yet, and `<case>.review.json`
    /// beside the case is another file (SG6): the user saves the review
    /// first with Save Review.
    pub const REPORT_PLACE_TAKEN: &str = "AF-MCP-034";
    /// `save` in the browser, which cannot save for an agent (question 4 of
    /// the agent save plan): the user saves with File ▸ Save, which
    /// downloads the case.
    pub const BROWSER_CANNOT_SAVE: &str = "AF-MCP-035";
    /// `cited_file`: asked in the application whether the client may read
    /// the files the case cites (#1025): the user has not answered yet; the
    /// ask's id is the argument.
    pub const ASKED_TO_READ_FILES: &str = "AF-MCP-036";
    /// `cited_file` in the browser, which cannot reach the user's files
    /// (#1025): asked of no one.
    pub const BROWSER_CANNOT_READ_FILES: &str = "AF-MCP-037";
    /// `cited_file`: the node, whose id is the argument, is not a Solution
    /// or a Context, so it cites no file.
    pub const CITES_NO_FILE: &str = "AF-MCP-038";
    /// `cited_file`: the Solution or Context, whose id is the argument, has
    /// no location, or not the resource named, which follows it.
    pub const NO_LOCATION: &str = "AF-MCP-039";
    /// `cited_file`: the node cites several resources with a location and
    /// none was named; the node and the resources' ids are the arguments.
    pub const SEVERAL_LOCATIONS: &str = "AF-MCP-040";
    /// `cited_file`: the location is a web address, not a file on this
    /// computer; the node and the resource are the arguments.
    pub const WEB_ADDRESS: &str = "AF-MCP-041";
    /// `cited_file`: no file is where the location says, inside an allowed
    /// folder; the node and the resource are the arguments.
    pub const CITED_MISSING: &str = "AF-MCP-042";
    /// `cited_file`: the file is larger than af-mcp reads
    /// ([`super::CITED_BYTES_MAX`]); the node, the file's path, its size and the
    /// cap are the arguments.
    pub const CITED_TOO_LARGE: &str = "AF-MCP-043";
    /// `cited_file`: the file is not in a format Assurance Forge reads
    /// (UTF-8 text), or is a folder; the node and the file's path are the
    /// arguments, for the agent to read it with its own tools if it has
    /// them and the user allows it.
    pub const FORMAT_NOT_READ: &str = "AF-MCP-044";
    /// The user did not allow reading the files the case cites, until the
    /// case is opened again (#1025): apart from AF-MCP-005, because it
    /// stops no review; the agent goes on without the file.
    pub const CITED_NOT_NOW: &str = "AF-MCP-045";
    /// The call failed in Assurance Forge, a fault of its own (a panic):
    /// refused, and written to the log the user keeps, af-desktop's
    /// security event log or af-mcp's standard error (ASVS V16.3.4, #920).
    /// A change may or may not have been made, and every call after it is
    /// refused with [`STOPPED`] (#1144).
    pub const FAILED: &str = "AF-MCP-046";
    /// Assurance Forge failed earlier, a fault of its own (a panic, in an
    /// agent's call or a command of the page) that may have left the open
    /// case or review half changed: from then on every call is refused,
    /// reads too, until it is started again, so that nothing acts on that
    /// state or reads it as if it were sound (#1144). The call did nothing.
    /// The argument is what stopped and is to be started again: one of
    /// [`super::stopped`].
    pub const STOPPED: &str = "AF-MCP-047";
    /// `file_finding`: the client, in all its sessions, has filed on the
    /// case open as many findings as the user lets an agent file before
    /// they are asked again (ASVS V2.4.1, #1151), a challenge's doubts among
    /// them; marks, citations and proposals are not counted. The
    /// application is asking the user whether it may file another batch of
    /// the same size; the ask's id and the number filed are the arguments.
    /// Nothing was filed. Answered Not now, the client's later findings are
    /// refused ([`FINDINGS_NOT_NOW`]), in a new session too, until the case
    /// is closed or opened again; what it filed is kept.
    pub const FINDINGS_BATCH: &str = "AF-MCP-048";
    /// `file_finding`: the user answered Not now when asked whether this
    /// client may file more findings (#1151): its findings are refused, in
    /// every session of it, until the case is closed or opened again; what it filed is kept, and its marks,
    /// citations and proposals are still taken. Apart from AF-MCP-005, as
    /// filing as such is still allowed.
    pub const FINDINGS_NOT_NOW: &str = "AF-MCP-049";
    /// `change_impact`, `suggest_decision`: the user has no change file open
    /// beside the case (WC11, #1489).
    pub const NO_CHANGE_FILE: &str = "AF-MCP-050";
    /// A tool only the application open answers (MF28), with none open, or
    /// while af-mcp holds a review of a file that is not saved.
    pub const ONLY_OPEN: &str = "AF-MCP-051";
    /// `review_packet` of a whole packet larger than
    /// [`super::PACKET_BYTES_MAX`], of a node whose profile has passes: the
    /// packet's size and then the passes to ask for one by one are the
    /// arguments (#1788).
    pub const PACKET_TOO_LARGE: &str = "AF-MCP-052";

    /// `review_packets` skips a node whose own data package is missing,
    /// such as a goal with no text (#1924): nothing can be judged, and
    /// nothing is filed from its packet. The package and its state are the
    /// argument.
    pub const NOT_PERFORMED: &str = "AF-MCP-053";

    /// A node of `record_reviews` with more findings than the user lets an
    /// agent file at a time (#1924), which no answer of theirs would let in
    /// together: how many were given and how many are let are the arguments.
    pub const OVER_A_BATCH: &str = "AF-MCP-054";

    /// The answer of a call that only reads, a preview among them, or of a
    /// resource or a prompt,
    /// is larger than [`super::ANSWER_BYTES_MAX`]: nothing of it was sent,
    /// never a part. Its size and the limit, in bytes, are the arguments.
    pub const ANSWER_TOO_LARGE: &str = "AF-MCP-055";

    /// A tool that may change something did what it was asked, and its answer
    /// is larger than [`super::ANSWER_BYTES_MAX`], so it was not sent. Apart
    /// from [`ANSWER_TOO_LARGE`], as an agent told that a call was refused
    /// makes it again. Its size and the limit are the arguments.
    pub const DONE_NOT_SENT: &str = "AF-MCP-056";

    /// Whether `code` says that the application asked its user something
    /// and the answer is not given yet: the question's id is its argument.
    #[must_use]
    pub fn asks(code: &str) -> bool {
        matches!(
            code,
            ASKED_TO_READ | ASKED_TO_FILE | ASKED_TO_SAVE | ASKED_TO_READ_FILES | FINDINGS_BATCH
        )
    }
}

/// What stopped, AF-MCP-047's argument (#1144): the part the user starts
/// again.
pub mod stopped {
    /// The application: the desktop's core, or the page's in a web browser,
    /// which a reload starts again (#1154).
    pub const APPLICATION: &str = "application";
    /// af-mcp, the server the agent's client started: its state.
    pub const AF_MCP: &str = "af-mcp";
}

/// The largest whole packet `review_packet` answers with, about 16,000
/// tokens: Claude Code would not show one of 102 KB, and other clients show
/// less. A larger one of a profile with passes is refused (AF-MCP-052), to
/// be read a pass at a time; a pass, or a packet of a profile without
/// passes, is sent whatever its size, as nothing smaller can be asked for.
pub const PACKET_BYTES_MAX: usize = 64_000;

/// The largest file `cited_file` reads (#1025): 1 MiB of text, a long
/// report, which is about 250,000 tokens, more than an agent's context
/// holds well; a larger file is refused (AF-MCP-043), never cut.
pub const CITED_BYTES_MAX: u64 = 1024 * 1024;

/// The largest answer af-mcp sends an agent (MC7): 1 MiB, the message as it
/// is written, in which a tool's answer is twice, as text and as structured
/// content. A larger one is not sent (AF-MCP-055, or AF-MCP-056 of a call
/// that may have changed something), and never cut.
pub const ANSWER_BYTES_MAX: usize = 1024 * 1024;

/// How the application saves (#1045, option 4): what `saved_by` says.
pub mod saves {
    /// The case and the review are written to files on this computer: the
    /// desktop application, and af-mcp on a file.
    pub const FILE: &str = "file";
    /// The browser hands each save over as a download (S7, RR7): it lands
    /// in the browser's downloads, and the page cannot tell whether it was
    /// kept.
    pub const DOWNLOAD: &str = "download";
}

/// The modes an answer names (DL3).
pub mod modes {
    /// af-mcp on a case file, with no application open (step 1).
    pub const FILE: &str = "file";
    /// The Assurance Forge application open, over the link (step 2).
    pub const APPLICATION: &str = "application";
}

/// Why a `propose` from an earlier `state` is not made against the case
/// now (AU6): the third argument of AF-MCP-006, after the state given and
/// the state now, followed by what it names.
pub mod since {
    /// Another answerer: another application, or this one started again.
    pub const ANSWERER: &str = "answerer";
    /// An earlier opening of the case, or another case.
    pub const OPENING: &str = "opening";
    /// A state the history no longer holds: more changes since than undo
    /// keeps, or undone and replaced by another change.
    pub const HISTORY: &str = "history";
    /// A change since touched what the commands name or change: the
    /// element's id follows, and its identifier when it is a node.
    pub const CONFLICT: &str = "conflict";
    /// A command would now do what it did not: its place from 1 follows,
    /// then the element it would now change or delete, if one, with its
    /// identifier when it is a node.
    pub const COMMAND: &str = "command";
    /// A command is refused on the case now: its place from 1 follows, and
    /// the code of the rule that refused it, if one.
    pub const REFUSED: &str = "refused";
    /// On the case now, the commands change nothing.
    pub const EMPTY: &str = "empty";
    /// The proposal it is built on does not run on the case as it was
    /// then, as when one it was built on has been accepted since: its id
    /// follows.
    pub const AFTER: &str = "after";
}

// ===== Requests =====

/// The scopes of a review request (DL16).
pub mod scopes {
    /// The element the user chose, alone.
    pub const ELEMENT: &str = "element";
    /// The element and everything under it, as the Argument Navigator
    /// nests them.
    pub const BRANCH: &str = "branch";
    /// Every node of the case.
    pub const CASE: &str = "case";
}

// ===== Answers =====

// ===== The tools =====
