//! What each code an agent can meet means, in English (MF15; found trying
//! af-mcp with Claude Code).
//!
//! The core sends codes, and the interface words them for a person in the
//! interface's language. An agent has no interface: a refusal of
//! `{"code":"AF-MCP-016","arguments":[]}` told it nothing it could act on.
//! So af-mcp, the shell an agent speaks to, adds a `meaning` beside each
//! code it sends ([`explain`], [`refusal_meaning`]). The code and its
//! arguments stay as they were, and the core still sends no sentence.
//!
//! A meaning is one plain English sentence or two: what the code says, and
//! where there is one, what to do about it. A problem's elements are named
//! by their place in its `elements`, as "the first element" and "the
//! second". English only: the agent words it for its user.

use serde_json::Value;

use crate::{Refusal, codes};

/// Each code an agent can meet, and what it means.
pub const MEANINGS: &[(&str, &str)] = &[
    // af-mcp's own (MF5 to MF13).
    (
        "AF-MCP-001",
        "No case is open: open one with open_case (cases lists them).",
    ),
    (
        "AF-MCP-002",
        "The path, resolved, is not inside a folder this server was allowed, or none was allowed; the user allows folders in the client's setup. Use a path that cases lists. When the path is a review report, the report beside the case would be outside those folders (the case was given by a link from outside, or its folder now leads outside), or is itself a link: open the case by the path cases lists, or ask the user to replace the link with a file. For cited_file, the file the location of the node (the first argument) and resource (the second, when one follows) names is outside those folders, links followed, or this server was allowed none: nothing was read; the user may add its folder to this server's allowed folders. Go on without it, and say plainly where it matters that you could not read it.",
    ),
    (
        "AF-MCP-003",
        "A file cannot be read, or is not one Assurance Forge opens: the SACM 2.3 case, or the review report beside it. The file's path is the first argument; the code of the reason, if there is one, follows it. Nothing the file says is given.",
    ),
    (
        "AF-MCP-004",
        "The application is asking the user whether this client may read the case open there; the ask's id is the argument. Call outcome with it until the user has answered, then call again.",
    ),
    (
        "AF-MCP-005",
        "The user did not allow it now, reading, filing or saving: it stays refused until the case is opened again in the application.",
    ),
    (
        "AF-MCP-006",
        "The case has changed, or another case or opening of it is open, since the state given (the first argument; the state now is the second): read again (for a finding, review_packet) and use the new state. For propose from an earlier state, the third argument says why it was not made against the case now: answerer (another application, or it started again), opening (another opening of the case) or history (the history no longer holds that state), so read again; or conflict (a change since touched the element whose id follows), command (the command whose place from 1 follows would now do what it did not: change or delete the element that follows, or, with none, create another number of elements or change nothing), refused (the command whose place from 1 follows is refused on the case now, by the rule whose code follows, if one), empty (it changes nothing on the case now) or after (the proposal it is built on, which follows, does not run on the case as it was then, as when one it was built on has been accepted since), so read what it names again and propose from the state now.",
    ),
    (
        "AF-MCP-007",
        "Several Assurance Forge applications are running with Agents (MCP) on, so none is chosen; how many is the argument. The user closes all but one, or turns Agents (MCP) off in the others.",
    ),
    (
        "AF-MCP-008",
        "Proposals need the Assurance Forge application open; on a case file they are refused.",
    ),
    (
        "AF-MCP-009",
        "The application is asking the user whether this client may file findings, marks and proposals; the ask's id is the argument. Call outcome with it until the user has answered, then file again.",
    ),
    (
        "AF-MCP-010",
        "The review report beside the case has changed since it was read, so it is not written over. Open the case again to read it (discard_review drops what is not saved) and file again.",
    ),
    (
        "AF-MCP-011",
        "An argument is unknown, of the wrong type, missing, over its cap or a value it does not take. Its name is the first argument; the second, where there is one, is the value given, or for a list how many were given.",
    ),
    (
        "AF-MCP-012",
        "The cursor is of another answer, case or opening: ask again without a cursor. With since as the argument, review_changes was given a place of another review, opening or answerer, or one it never gave: read review again and use its since.",
    ),
    (
        "AF-MCP-013",
        "The application decides which case is open: over the link, cases and open_case are refused. The case is the one open in the application; to save it and its review, call save, which the user allows there.",
    ),
    (
        "AF-MCP-014",
        "The link to the application closed during the call: a change may or may not have been made, and it is not sent again. Read the review again to see whether it was.",
    ),
    (
        "AF-MCP-016",
        "The review has findings or marks that are not saved: save_review first, or give discard_review: true to drop them.",
    ),
    (
        "AF-MCP-017",
        "Only the Assurance Forge application has a selection, the user's review requests and a change file they opened; on a case file there are none. Ask the user which nodes to review or what changed, or to turn on Agents (MCP) in the application. If the application is open and answers say waiting, save_review first: the next call goes to it.",
    ),
    (
        "AF-MCP-018",
        "The review request named (the first argument) is not the user's active one in Assurance Forge: they asked again since, and the active one is the second argument, or, with none, they withdrew it or opened or closed a case and there is no request. Nothing was answered or recorded: ask the user which to review before reviewing anything; where another agent gave you the request, stop and tell it.",
    ),
    (
        "AF-MCP-019",
        "af-mcp cannot listen for the web page: its port on 127.0.0.1, the argument, is taken, by another af-mcp (another client of the user's, or another session) or another program. Close the other client's session, or ask the user which agent should pair.",
    ),
    (
        "AF-MCP-020",
        "Said to the web page: af-mcp holds no pairing code, or the one it was given expired before a page used it, or was dropped after wrong proofs. Ask the user for the code the page shows now and call pair with it.",
    ),
    (
        "AF-MCP-021",
        "The pairing code af-mcp was given is not the one the web page shows: the page refused af-mcp, or af-mcp the page. Ask the user for the code the page shows now and call pair with it.",
    ),
    (
        "AF-MCP-022",
        "Said to a web page: another page is connected to af-mcp. One page at a time: the other must close, or turn Agents (MCP) off, first.",
    ),
    (
        "AF-MCP-023",
        "The finding (the argument) was filed in the review this session is doing, not an earlier review, so it is not cited or said no longer to apply: only a prior finding of the packet is. Correct your own finding with amend_finding, or withdraw it with withdraw_finding.",
    ),
    (
        "AF-MCP-024",
        "The user stopped this review in Assurance Forge: they cancelled the review request the first argument names, or asked again, the second argument being the new request. Stop now and file nothing more for it; tell the user what you filed. Review the new request only if the user asks you to, calling review_request first. The nodes of a cancelled request stay closed to you, a challenge asked for in the conversation too, until the user asks for a review or a challenge of them in Assurance Forge: tell them so.",
    ),
    (
        "AF-MCP-025",
        "No pattern of the application's library has this key (the argument): the library changed since patterns listed it, so list them again; or af-mcp is on a file, where there is no application and so no library.",
    ),
    (
        "AF-MCP-026",
        "The user has not shared their pattern library with you, so the pattern with this key (the argument) is not read and patterns lists no library. They share it only by ticking Include my pattern library when they allow you to read the case. Use the patterns in the case and the files patterns lists; if you need the library, ask the user, and do not try another key.",
    ),
    (
        "AF-MCP-027",
        "The id (the argument) is qualified as file#id: an element of another file the case cites, which is read-only here and is not reviewed in this case. Read the away element that cites it instead: element on its id gives what it cites, with the file.",
    ),
    (
        "AF-MCP-028",
        "The finding (the argument) is not one this session filed in the review under way: another client's or session's, an earlier review's, or one the user edited, confirmed or removed since. Only a finding this session filed is amended or withdrawn by it; to say an earlier one still applies, cite_finding it.",
    ),
    (
        "AF-MCP-031",
        "The case holds no text in the language asked (the first argument); the arguments after it are the languages it holds, its own first; with none after it, the case's texts name no language. The case open was not changed. Open it with one of those as language, or without language to read it in its own.",
    ),
    (
        "AF-MCP-032",
        "Saving is not allowed yet: the application is asking the user whether you may save the case and its review. The argument is the request; call outcome with it, and save again once it says allowed.",
    ),
    (
        "AF-MCP-033",
        "The case has no file Save writes (it was dropped in, is new, or holds a recovery copy restored over its file), so saving it would open the save dialog, which no agent answers. The case was not written; the review was, if it has a report to go to (save_state says). Ask the user to save the case with Save As….",
    ),
    (
        "AF-MCP-034",
        "The review has no report yet, and the file where it would go, <case>.review.json beside the case, is another file, which is not written over. The case was saved first if it had changes not saved; the review was not. Ask the user to save the review with Save Review.",
    ),
    (
        "AF-MCP-035",
        "A web browser cannot save for an agent: a save there is a download the user takes. Nothing was written. Ask the user to save with File, Save, which downloads the case; save_state says when it is done.",
    ),
    (
        "AF-MCP-036",
        "Reading the files the case cites is not allowed yet: the application is asking the user whether you may. The argument is the request; call outcome with it, and call cited_file again once it says allowed.",
    ),
    (
        "AF-MCP-037",
        "Assurance Forge in a web browser cannot reach the files on the user's computer, so it reads no cited file for you. Nothing was asked. Read the file with your own tools if you have them and the user allows it; otherwise say plainly that you could not read it.",
    ),
    (
        "AF-MCP-038",
        "The node, whose id is the argument, is not a Solution or a Context, so it cites no file to read.",
    ),
    (
        "AF-MCP-039",
        "The Solution or Context, whose id is the first argument, gives no location to read; or, when a second argument follows, the resource it names is not one the node cites with a location (AF-MCP-040 lists those, and element under evidence.resources for a Solution). There is no file to read: say so where it matters.",
    ),
    (
        "AF-MCP-040",
        "The node, the first argument, cites several resources with a location, whose ids follow: call cited_file again with resource naming the one to read.",
    ),
    (
        "AF-MCP-041",
        "The location of the node (the first argument) and resource (the second) is a web address, not a file on this computer: Assurance Forge does not fetch it. Read it with your own tools if you have them and the user allows it; otherwise say plainly that you could not read it.",
    ),
    (
        "AF-MCP-042",
        "No file is where the location of the node (the first argument) and resource (the second) names, inside the folders this server was allowed: the file is missing, the location is not a path (prose, or a document number), or, for a relative location, the case has no file to be read beside. Nothing was read: say plainly that the cited file could not be read.",
    ),
    (
        "AF-MCP-043",
        "The cited file is larger than Assurance Forge reads: the node is the first argument, the file's path the second, its size in bytes the third and the most read the fourth. Nothing was read. Read it with your own tools if you have them and the user allows it; otherwise say plainly that you could not read it.",
    ),
    (
        "AF-MCP-044",
        "Assurance Forge reads only UTF-8 text files, and the file the node (the first argument) cites, at the path that is the second argument, is in another format (such as PDF, Word, Excel or an image) or is a folder. Nothing was read. Read that path with your own client's tools if you have them and the user allows it; otherwise say plainly in what you file that you could not read it, and do not guess what it says.",
    ),
    (
        "AF-MCP-045",
        "The user did not allow reading the files the case cites now: cited_file stays refused until the case is opened again in the application. Only the cited files are refused: go on with the review or challenge without them, judge the evidence on what the case says, and say in what you file that the cited file could not be read. Do not ask again.",
    ),
    (
        "AF-MCP-046",
        "Assurance Forge failed on this call, a fault of its own, and wrote it to the log the user keeps: a change may or may not have been made, and every call after it is refused (AF-MCP-047). Do not call again: tell the user it failed, so that they can report it.",
    ),
    (
        "AF-MCP-047",
        "Assurance Forge failed earlier, a fault of its own, and refuses every call until it is started again, reads too, as what failed may have left the case half changed: this call did nothing, and what was not saved before may be lost. The argument says what stopped: application, the Assurance Forge application, or af-mcp, the server your client started. Do not call again, and do not rely on what you read just before the failure: tell the user Assurance Forge stopped and what, so that they can report it and start that again (af-mcp from your client).",
    ),
    (
        "AF-MCP-048",
        "You have filed as many findings on this case as the user lets an agent file before they are asked again (the second argument is the number filed), or those of this node would pass that number, counted for your client across its sessions, a new connection or af-mcp included: this finding, or nothing of this node, was not filed. The application is asking the user whether you may file another batch; the ask's id is the first argument. Wait for the answer with review_changes (it lists the ask among those answered) or outcome, or stop and tell the user what you filed so far. Allowed, file again. Refused, try the finding once more: AF-MCP-049 means the user answered Not now, and then file no more findings; if it is taken, the question was refused because the case was closed or opened again, which counts anew. What you filed stays in the review, and marking a pass as having found nothing is still taken.",
    ),
    (
        "AF-MCP-049",
        "The user did not let your client file more findings on this case: this finding was not filed, and your findings stay refused, in a new session or af-mcp too, until the case is closed or opened again. What you filed stays in the review. Marking a pass as having found nothing, citing an earlier finding and proposing are still taken. Do not ask again: tell the user which nodes and passes you did not file findings on.",
    ),
    (
        "AF-MCP-050",
        "The user has no change file open beside this case, so nothing says what changed. Ask them to open one in Assurance Forge, with Review, Open Change File, and call again. Do not guess what changed.",
    ),
    (
        "AF-MCP-051",
        "Only the Assurance Forge the user has open answers this tool, and none is reached, or this session holds a review of a file that is not saved yet: opening a file with open_case does not help. Save or finish the review of the file first, if there is one. Then ask the user to open the case in Assurance Forge, or, in a web browser, to give you a pairing code for pair, and call again.",
    ),
    (
        "AF-MCP-052",
        "This node's whole packet is too large for one answer, which some clients would cut or not show: nothing of it was sent. The first argument is its size in bytes, and the others are its passes. Call review_packet with pass once for each pass you review, and judge that pass from the packet you get: it holds all the node's data and the same reference to file from. With passes_only it says which guidelines each pass has.",
    ),
    (
        "AF-MCP-053",
        "These nodes hold nothing to judge, such as a goal with no text, so review_packets gives no packet of them and nothing is recorded on them; the argument is the data package missing and its state. Go on with the others, and tell the user which nodes could not be reviewed and why.",
    ),
    (
        "AF-MCP-054",
        "You gave more findings for this node in one record_reviews than the user lets an agent file at a time; the arguments are how many you gave and how many they let. Nothing of the node was recorded. File them one by one with file_finding, which asks the user where it must, then record the rest of the node with record_reviews and no findings.",
    ),
    (
        "AF-MCP-055",
        "The answer is larger than af-mcp sends in one, so nothing of it was sent; the arguments are its size and the limit, in bytes. Ask for less where the tool lets you: fewer rows with limit, less depth, one pass of a packet with pass, or one element by its id. For review_changes, take a new since from review with limit 1 and go on from it: it does not tell what was decided before, so read that with review, a few rows at a time. Where nothing makes it smaller, do not call again: tell the user what could not be read, as a very long text in the case is the usual cause.",
    ),
    (
        "AF-MCP-056",
        "The call was carried out, but its answer is larger than af-mcp sends in one, so it was not sent; the arguments are its size and the limit, in bytes. Do not make the call again: what it changed is changed. Read what is there now with status, review or case_overview, and tell the user that you did not see the whole answer.",
    ),
    // The review (milestone 4).
    (
        "AF-REVIEW-001",
        "The case has no node with this id; the id is the argument.",
    ),
    (
        "AF-REVIEW-002",
        "The node has no SCCG review profile, so it is not reviewed against the guidelines.",
    ),
    (
        "AF-REVIEW-003",
        "The SCCG catalogue publishes no guideline with this id; the id is the argument.",
    ),
    (
        "AF-REVIEW-004",
        "The guideline is retired; the guidelines that replace it follow it in the arguments. Cite one of those.",
    ),
    (
        "AF-REVIEW-005",
        "The guideline is not in the node's profile: cite one its review packet lists.",
    ),
    (
        "AF-REVIEW-006",
        "The guidelines given are of more than one pass: file one finding for each pass, citing only that pass's guidelines.",
    ),
    (
        "AF-REVIEW-007",
        "No guideline was given: a finding cites one.",
    ),
    ("AF-REVIEW-008", "The problem is blank: say what is wrong."),
    ("AF-REVIEW-009", "No finding has this id."),
    (
        "AF-REVIEW-060",
        "More than one guideline was given: a finding cites one, and two problems under one guideline are two findings. A finding saved citing several, from before SCCG 0.12, is kept as it is until it is changed, and a change cites one of them. The guidelines given follow.",
    ),
    (
        "AF-REVIEW-068",
        "This code is not one an assessment records: give no_finding, not_applicable or cannot_judge. A guideline with a problem is assessed finding by filing the finding with file_finding. The code given follows.",
    ),
    (
        "AF-REVIEW-069",
        "For cannot_judge give the supporting package and a non-blank reason. Other codes take neither. The guideline follows.",
    ),
    (
        "AF-REVIEW-070",
        "Give a supporting package from this review profile. The refused package follows.",
    ),
    (
        "AF-REVIEW-071",
        "The guideline has an open finding on the node, which is its assessment, finding: it is not assessed otherwise while the finding is open. The guideline and the finding's id follow.",
    ),
    (
        "AF-REVIEW-072",
        "The node has no assessment of this guideline. The node and the guideline follow.",
    ),
    (
        "AF-REVIEW-073",
        "The same guideline was given twice: assess each guideline once. The guideline follows.",
    ),
    ("AF-REVIEW-074", "No guideline was given to assess."),
    (
        "AF-REVIEW-075",
        "The proposal was accepted and its change is in the case, or is not known to have been undone: it is not opened again. Its id follows.",
    ),
    (
        "AF-REVIEW-076",
        "The finding has changed since it was shown to who decided on it: read it as it is now, then decide. Its id follows.",
    ),
    (
        "AF-REVIEW-077",
        "The proposal (the first argument) cites a file (the second) that had no name from the folder the case was saved to. It is stale, and is not made again: ask the user to reject it, and propose the change again, citing the file as the case names it now.",
    ),
    (
        "AF-REVIEW-078",
        "The finding was filed on its element as another kind of element, reviewed by another profile, so it is not said to still apply: it is given another guideline, or resolved. Its id follows.",
    ),
    (
        "AF-REVIEW-079",
        "No agent's word that the finding no longer applies stands: none was given, or its element has changed since. The finding needs work, and only the user resolves it. Its id follows.",
    ),
    (
        "AF-REVIEW-080",
        "A finding is resolved only with how it was resolved. Its id follows.",
    ),
    (
        "AF-REVIEW-081",
        "The finding was confirmed as no longer applying, on what it said: it is changed only once the user has opened it again. Its id follows.",
    ),
    (
        "AF-REVIEW-010",
        "Nothing is open to review, the SCCG catalogue is not there, or the packet could not be made.",
    ),
    ("AF-REVIEW-012", "No proposal has this id."),
    (
        "AF-REVIEW-013",
        "The proposal is stale: the case has changed since it was made.",
    ),
    (
        "AF-REVIEW-014",
        "Made again on the case as it is, one of the proposal's commands was refused, created a different number of elements, or names an element that the proposal it was built on makes no more, or that the user undid and whose id another element has now. For the last two, file it again.",
    ),
    (
        "AF-REVIEW-015",
        "The proposal has been accepted or rejected already.",
    ),
    ("AF-REVIEW-016", "A proposal is open already, or none is."),
    ("AF-REVIEW-017", "The proposal changes nothing."),
    (
        "AF-REVIEW-018",
        "Findings are not filed or changed while a proposal is open.",
    ),
    (
        "AF-REVIEW-020",
        "Not implemented: the case has no place that holds this package, so it is not built. It tells the review nothing about the case.",
    ),
    (
        "AF-REVIEW-021",
        "The node has no SCCG review profile, so it has no review packet. When an id follows the node's, the node is an away element: it repeats that element, of another module, which is developed and reviewed there; call review_packet on that id.",
    ),
    (
        "AF-REVIEW-022",
        "The pass has an open finding on this node, so it is not marked as having found nothing. Its id follows; when this session filed it in the review under way, element and review_packet leave it out, and review lists it.",
    ),
    ("AF-REVIEW-023", "There is no such mark."),
    (
        "AF-REVIEW-024",
        "The finding's node is not the packet's: file it, cite it, or say it no longer applies, from that node's own packet.",
    ),
    (
        "AF-REVIEW-025",
        "A guideline cited is not in the pass named; the guideline and the pass are the arguments. Cite only the guidelines that pass lists, or file the finding under the pass that lists the guideline.",
    ),
    (
        "AF-REVIEW-026",
        "The packet is of another version of the SCCG catalogue: read the node's packet again.",
    ),
    (
        "AF-REVIEW-027",
        "The node's profile has no such pass, or it has passes and none was named: name one of the passes its packet lists.",
    ),
    (
        "AF-REVIEW-028",
        "A command of the proposal was refused, so nothing was filed: its place in the list from 1 is the first argument, and the code of the rule that refused it, if any, the second; for AF-EDIT-068, the ids of the away elements that cite what the removal would delete follow; for AF-EDIT-015 refused for what a line holds, the relationship's id and what it holds (assumed, axiomatic, needsSupport, asCited, abstract, cited, described or reasoning) follow, and for reasoning the id of the element the relationship names as its reasoning, which the diagram does not show there; for AF-EDIT-127, the language asked, English and the case's second language follow.",
    ),
    (
        "AF-REVIEW-029",
        "A command names an element that is neither in the case nor given in an earlier command's created: its place from 1 and the id are the arguments. To name a new element, give the creating command a local name with as and name it $name, or copy the creating command's created from a preview.",
    ),
    (
        "AF-REVIEW-030",
        "The case changed since the proposal (the first argument) was made, and the change touched a node, line or element the proposal names or changes: that element's id is the second argument (read it with element). The proposal is stale and is not made again by itself; the user may make it again, or file another proposal on the case as it is now.",
    ),
    (
        "AF-REVIEW-031",
        "The case changed since the proposal (the first argument) was made, and one of its commands, by its place from 1 (the second argument), would now do what it did not: change or delete the element whose id follows (read it with element), or, with no element, create a different number of elements, change nothing, or set or remove a further description whose text changed in any language or whose identity at that place is uncertain. The proposal is stale. The user may make it again, but for a further description that is refused with this code too: file another proposal on the case as it is now.",
    ),
    (
        "AF-REVIEW-032",
        "The proposal (the first argument) is built on another not yet accepted (the second argument): it is accepted with that one, as a chain, or once that one is accepted.",
    ),
    (
        "AF-REVIEW-033",
        "The proposal (the first argument) is built on another (the second argument) that is rejected, removed or stale, so it is stale too. If that one is made again it may be made again with it; else file it again, built on none or on another open proposal. Once that one is removed, the proposal is built on none, and the user may make it again on the case as it is, unless it names what that one made (AF-REVIEW-014) or a further description by its place (AF-REVIEW-031): then file it again.",
    ),
    (
        "AF-REVIEW-034",
        "The proposal (the first argument) is built on another (the second argument) that the user edited since it was made, so it is stale: it may be made again on that one as it is now, or filed again; it must be filed again if it names what the user took out of that one (AF-REVIEW-014) or a further description by its place (AF-REVIEW-031).",
    ),
    (
        "AF-REVIEW-041",
        "The proposal (the argument) is a new pattern: it changes nothing in the case, so it is not shown on the case, accepted into it or built on (after); the user accepts it in the Review tab, which opens it as a new pattern. Or a new pattern was named where a proposal of commands is wanted.",
    ),
    (
        "AF-REVIEW-042",
        "Not a refusal: the proposal gives this relationship (relationship, a line by its id, to the node or line to) other premises, and it keeps its description, which was written for the premises it had. The description may still name a premise taken out, or leave out one added; the user is told so in the application. Say so when you report the proposal.",
    ),
    (
        "AF-REVIEW-043",
        "Why a proposal an agent filed is proposed is that agent's, given with propose: it is not changed in the application. The proposal is the argument.",
    ),
    (
        "AF-REVIEW-044",
        "The proposal is stale: a file the case cites, which it was made with (the second argument), is not read now with the same content. It changed, is not there, or has not been read again in this opening. The proposal is the first argument; it is current again once that file is read as it was, or once it is made again.",
    ),
    // The challenge round (docs/roadmap/challenge-round.md, CR3 to CR7).
    (
        "AF-REVIEW-045",
        "The node is one of the challenge request active (the argument): the user asked for a challenge, so a finding filed on it says which kind of doubt it is, rebutting (the claim may be false), undercutting (the reasoning may not follow) or undermining (the evidence may not show what is claimed). Nothing was filed; file it again with doubt set to its kind, as the challenge_node prompt says.",
    ),
    (
        "AF-REVIEW-046",
        "The challenge (the argument) is refuted only with a note that says why it does not hold. Only the user resolves findings, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-047",
        "The challenge is not recorded in the case: a counter goal cannot be made on its node. The code of the rule that refuses it is the first argument, the node the second. Only the user records challenges, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-048",
        "The node (the first argument) is not marked as challenged with nothing found: its review profile (the second argument) has no SU.1, the guideline a challenge applies: a counter goal is not challenged. Challenge claims, strategies, evidence, assumptions, justifications and contexts.",
    ),
    (
        "AF-REVIEW-049",
        "The node is not marked as challenged with nothing found: a challenge on it, the finding whose id is the argument, is open.",
    ),
    (
        "AF-REVIEW-050",
        "The finding (the argument) is resolved the other way: a challenge, which says its kind of doubt, ends fixed, refuted or recorded in the case, and a finding with none is resolved as before, nor made one or the other once resolved. Only the user resolves findings, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-051",
        "The challenge (the first argument) is recorded in the case already, as the counter goal whose id is the second argument, which is still there.",
    ),
    (
        "AF-REVIEW-052",
        "A command of the proposal (its place from 1 is the first argument) names a local name (the second argument, with its $) that no earlier command of the same proposal gave with as. Give the as on the command that creates the element, before the commands that name it, and check the spelling. Nothing was proposed.",
    ),
    (
        "AF-REVIEW-053",
        "Two commands of the proposal give the same local name with as (the second one's place from 1 is the first argument, and the name the second). Each name stands for one element: give each its own. Nothing was proposed.",
    ),
    (
        "AF-REVIEW-054",
        "The command of the proposal at the place given (the first argument) gives a local name (the second argument) with as, and creates nothing for it to stand for. Give as only on a command that creates an element, such as an add. Nothing was proposed.",
    ),
    (
        "AF-REVIEW-055",
        "The finding (the argument) is resolved: the user acted on it, and it is theirs now. It is not amended or withdrawn; file a new finding if a problem remains.",
    ),
    (
        "AF-REVIEW-056",
        "The finding (the argument) was withdrawn by the reviewer that filed it, as filed by mistake: it is not amended, withdrawn, cited, said no longer to apply, resolved or reopened. File a new finding if a problem remains.",
    ),
    (
        "AF-REVIEW-057",
        "The finding (the first argument) was resolved as the user accepted a proposal that answers it (the second argument): it is theirs now, and it is not amended or withdrawn. One they left open when they accepted can be.",
    ),
    (
        "AF-REVIEW-058",
        "Not a refusal: the finding was filed or amended as asked, and its text names a node identifier (the argument) that no node of the case has, though identifiers of its kind are there. Check it against the node's identifier (element gives it); if it is a slip, amend_finding the finding.",
    ),
    (
        "AF-REVIEW-059",
        "A finding (the argument) said no longer to apply needs a reason: say in reason why its problem is no longer there, from the node as the packet shows it. The user reads it to decide whether to resolve the finding.",
    ),
    (
        "AF-REVIEW-061",
        "The change held affects no such report (the argument), so there is nothing to decide of it. Only the user decides on a report a change affects, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-062",
        "A report (the argument) held still valid needs a reason. Only the user decides on a report a change affects, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-063",
        "There is no decision on this report (the argument) for the change held. Only the user decides on a report a change affects, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-064",
        "What the change affects of this report (the argument) is not what the question given asks, as the case or the change file moved meanwhile, so nothing was decided or suggested. Call change_impact again and judge it anew.",
    ),
    (
        "AF-REVIEW-065",
        "The user has decided on this report (the argument) for the change held: their decision stands, and change_impact gives it. Say what you found to the user instead.",
    ),
    (
        "AF-REVIEW-066",
        "A suggestion on a report (the argument) needs a reason: what the report examined, what changed, and why the one does or does not touch the other. The user judges the suggestion by it.",
    ),
    (
        "AF-REVIEW-067",
        "The suggestion on this report (the argument) that was read is not held any more: it was dismissed, or another took its place.",
    ),
    (
        "AF-REVIEW-035",
        "The review has no review request with this id; the id is the argument. Only the user asks, withdraws and dismisses review requests, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-036",
        "The review request (the argument) is no longer active: the user withdrew or dismissed it, or asked again. Only the user changes review requests, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-037",
        "A review request must name at least one node. Only the user asks for reviews, in Assurance Forge.",
    ),
    (
        "AF-REVIEW-038",
        "The finding (the argument) is resolved, so it is not cited as still applying, nor said no longer to apply: the user has decided on it. If its problem is back, file it as a new finding.",
    ),
    (
        "AF-REVIEW-039",
        "The finding (the first argument) is of another pass, the second argument, or of none when it is empty: cite it, or say it no longer applies, only from that pass, or without a pass, and file what this pass finds.",
    ),
    (
        "AF-REVIEW-040",
        "The id (the first argument) is an assurance claim point's description: text that argues for confidence in the relationships whose ids follow it, not a node, so the argument's outline has no row for it. Read it with element, and review it with review_packet as you do a node.",
    ),
    (
        "AF-REVIEW-101",
        "An open finding on the element; the finding's id, its problem and, if an agent filed it, the agent are the arguments.",
    ),
    (
        "AF-REVIEW-102",
        "An open finding on an element that has changed since the finding was filed, or whose catalogue has: check that it still holds.",
    ),
    // The review report beside the case (RR1 to RR7).
    (
        "AF-REPORT-001",
        "The file beside the case is not an Assurance Forge review report.",
    ),
    (
        "AF-REPORT-002",
        "The review report is of a version this server does not read.",
    ),
    (
        "AF-REPORT-003",
        "The review report is not valid JSON, or a field of it has the wrong type or is left out.",
    ),
    (
        "AF-REPORT-004",
        "The review report has a field this version does not know.",
    ),
    (
        "AF-REPORT-005",
        "The review report gives an id, or a mark of one pass, twice.",
    ),
    (
        "AF-REPORT-006",
        "The review report has a proposal command this version does not know.",
    ),
    (
        "AF-REPORT-007",
        "The review report has a finding or mark of a pass its node's profile does not have.",
    ),
    (
        "AF-REPORT-008",
        "A review report is not opened while a proposal is open.",
    ),
    (
        "AF-REPORT-009",
        "The review changed while it was being saved, so it is not marked saved: save again.",
    ),
    (
        "AF-REPORT-010",
        "The report written did not read back the same, so nothing was written.",
    ),
    (
        "AF-REPORT-012",
        "The review report beside the case is larger than a report is read (64 MiB), so it is not read; the case is not opened, so the report is never written over unread. Ask the user to move it aside.",
    ),
    (
        "AF-REPORT-015",
        "The desktop saved the case on the user's accept (Save when I accept a proposal) but not its review: another file is where its report goes beside the case. The user saves the review with File ▸ Save, which asks where.",
    ),
    (
        "AF-REPORT-016",
        "The review's report changed on disk since it was opened or saved in Assurance Forge, so it was not written over and the review is still not saved. The files the answer names were written; save_state says what is still not saved, the case too. Ask the user how to go on: they may save the review under another name or replace the report with Save Review As….",
    ),
    (
        "AF-REPORT-017",
        "The review's report could not be read, so whether another program changed it is not known: it was not written over and the review is still not saved. The files the answer names were written; save_state says what is still not saved, the case too. Another program may hold the file open, or the user may not be allowed to read it: save again later, or ask the user, who may replace it or choose another name with Save Review As….",
    ),
    (
        "AF-REPORT-018",
        "The file for the review's report is the case, or a case file it links to, so it was not written over and the review is still not saved. The files the answer names were written; save_state says what is still not saved. Ask the user to choose another name with Save Review As…. An export the user makes is refused so too.",
    ),
    (
        "AF-REPORT-020",
        "The review's report beside the case is behind a link to another computer, which Assurance Forge does not follow, so nothing was read or written there and the review is still not saved. The files the answer names were written; save_state says what is still not saved. Ask the user to choose where to save the review with Save Review As….",
    ),
    // A save an agent asks for (`save`, SG6 of the agent save plan) is
    // refused as the user's is.
    ("AF-SAVE-001", "Nothing is open, so nothing was saved."),
    (
        "AF-SAVE-002",
        "The case could not be written as SACM, so nothing was written. This is a fault in Assurance Forge: tell the user.",
    ),
    (
        "AF-SAVE-003",
        "What would be written does not read back as the case, so nothing was written. This is a fault in Assurance Forge: tell the user.",
    ),
    (
        "AF-SAVE-004",
        "The case's file changed on disk since it was opened or saved, so it was not written over. Ask the user how to go on: they may save it under another name or replace it with Save As….",
    ),
    ("AF-SAVE-005", "The system refused to write the file."),
    (
        "AF-SAVE-006",
        "The case changed while it was being saved, so it was not saved: save again. An export is refused so too once the case it was made of has changed.",
    ),
    // A save to another folder (modular-files plan SF8), in the desktop.
    (
        "AF-SAVE-008",
        "The case was not saved to another folder: a file it cites by a relative reference is not there from its folder now, or cannot be read, so the reference cannot be rewritten to name it from the new folder. Nothing was written.",
    ),
    (
        "AF-SAVE-009",
        "The case was not saved to another folder: a file it cites by a relative reference cannot be named by a relative reference from the new folder (another drive, or a reference Assurance Forge does not read as a path). Nothing was written.",
    ),
    (
        "AF-SAVE-010",
        "The case was not saved: the file chosen is one the case cites, and a linked file is never written.",
    ),
    (
        "AF-SAVE-011",
        "The case was not saved to another folder: that save rewrites the case's references to other files, which waits until no proposal is open.",
    ),
    (
        "AF-SAVE-012",
        "The case was not saved to another folder: a file it cites is also named by an interface's proxy or an expression, a reference no edit rewrites, so it would name another file from the new folder. Nothing was written.",
    ),
    (
        "AF-SAVE-016",
        "The case was not saved: the file chosen is a link to one in another folder, where the relative references the case cites other files by would name other files. Nothing was written: choose the file itself.",
    ),
    (
        "AF-SAVE-017",
        "The case was not saved to another folder: a file it cites by a relative reference is reached through a link to another computer, which Assurance Forge does not follow. Nothing was written. The user can replace the link with a copy of the file or folder, or save in the case's own folder.",
    ),
    // GSN Metamodel files, opened read-only (GSN Metamodel files plan, GF-1).
    (
        "AF-OPEN-005",
        "The case is a GSN Metamodel file (its elements typed with the GSN Metamodel's classes, such as gsn_:Goal): it is open read-only, drawn, checked and reviewed, and never changed or saved over.",
    ),
    (
        "AF-OPEN-006",
        "The file is a GSN Metamodel file, and one of its SupportedBy or InContextOf lines, whose ends all name elements, cannot be turned round to SACM's direction (as when it has two conclusions, where SACM's target is one): drawn as read it would say the premise supports the conclusion, so the file is not opened. In AF-MCP-003 the line's id and the reader's code of why follow this code.",
    ),
    (
        "AF-OPEN-008",
        "The file has more than 200,000 lines between its elements and assurance claim points on them (each source of each relationship is a line), more than Assurance Forge opens: drawing them would take minutes. Nothing is open. In AF-MCP-003 how many it has, and the most there may be, follow this code.",
    ),
    (
        "AF-OPEN-009",
        "The file's ids, or the text its diagram and lists would repeat, would take more than Assurance Forge opens: very long ids at each element or line, or a very long text at each element that cites or shares it. Nothing is open. In AF-MCP-003 how many bytes, and the most there may be, follow this code.",
    ),
    (
        "AF-EDIT-126",
        "The case is a GSN Metamodel file, open read-only: nothing is changed in it, and nothing is proposed to change it. File findings and marks instead.",
    ),
    (
        "AF-SAVE-013",
        "The case is a GSN Metamodel file, open read-only: it is never saved over.",
    ),
    (
        "AF-SAVE-015",
        "The case's file could not be read, so whether another program changed it is not known: it was not written over. Another program may hold it open, or the user may not be allowed to read it: save again later, or ask the user, who may replace it or choose another name with Save As….",
    ),
    // GSN well-formedness (milestone 1).
    (
        "AF-GSN-001",
        "Circular support: the elements support each other, or the one supports itself, so none of them is established.",
    ),
    (
        "AF-GSN-002",
        "The first element is supported by the second, but in GSN nothing goes under a Solution, Context, Assumption or Justification.",
    ),
    (
        "AF-GSN-003",
        "The first element has the second as its context, but in GSN nothing is joined to a Solution, Context, Assumption or Justification.",
    ),
    (
        "AF-GSN-004",
        "The first element is supported by the second, but in GSN a Context, Assumption or Justification is joined by InContextOf, not SupportedBy.",
    ),
    (
        "AF-GSN-005",
        "The first element has the second as its context, but in GSN only a Context, Assumption or Justification is context.",
    ),
    (
        "AF-GSN-006",
        "The first element, a Strategy, is supported by the second, but in GSN a Strategy is supported only by Goals.",
    ),
    (
        "AF-GSN-007",
        "The elements are premises or conclusions of a relationship, but in GSN a Strategy or choice is the reasoning between a Goal and its sub-goals.",
    ),
    (
        "AF-GSN-008",
        "The Strategy or choice supports nothing: a Strategy or choice needs a Goal under it.",
    ),
    (
        "AF-GSN-009",
        "The elements, of one module, share one GSN identifier: in GSN each element of a module has its own, and two modules may each use it.",
    ),
    (
        "AF-GSN-010",
        "The element is marked undeveloped but is supported: the mark or the support is out of date.",
    ),
    // The Pattern Extension (pattern plan PT12).
    (
        "AF-GSN-011",
        "The element is pattern notation in a case: it is uninstantiated, the line into it carries a multiplicity or optionality ball, or it is a choice. Information: by GSN v3 1:3.1.3 a pattern element is instantiated or removed before the argument is delivered. Not raised in a pattern file, which is no delivered argument.",
    ),
    (
        "AF-GSN-012",
        "The line from the first element to the second carries a multiplicity or optionality ball, but the second element is not uninstantiated: the element below a ball stands for a class of instances, which the uninstantiated mark says. Repaired in a pattern file by marking the element, and in a case by removing the ball.",
    ),
    (
        "AF-GSN-013",
        "The line from the first element to the second carries a hollow (optional) ball, and the second element records a label for it: in GSN only a solid ball takes a label. Repaired in a pattern file by setting the hollow ball again, and in a case by removing the label alone.",
    ),
    // The Modular Extension (modular plan M5).
    (
        "AF-GSN-014",
        "The first element is an away element with a line from it to the second, outside a contract module: in GSN an away element is developed in the module that holds the element it cites, never where it is repeated (GSN v3 1:4.3.2). A line from an away solution, context, assumption or justification is AF-GSN-002 or 003 instead. Repaired by removing the line.",
    ),
    (
        "AF-GSN-015",
        "The away element gives an identifier, name or statement of its own that differs from the element it cites: GSN repeats the cited element's exactly (GSN v3 Table 1:4-1). The diagram draws the cited element's; another tool may show the away element's own. The argument differs names which, among identifier, name and statement, separated by spaces. Repaired by clearing the away element's own text, which leaves the cited element's as the only one: propose clearAwayText naming the away element. What the diagram draws does not change.",
    ),
    (
        "AF-GSN-016",
        "The away element cites an element its module does not publish: the module has an interface, and with interfaces only what an interface publishes is cited (GSN v3 2:9.6.7), but no interface of it cites the element, so the diagram draws it without the public decorator; or a module inside it publishes the element and it does not promote it, so it is seen inside that module and not outside. The argument module is the identifier of the module that does not publish it; for a module of a linked file, file is that file's name as the case cites it. No repair is offered: the module's author either makes the element public (setPublic, with module for a module around the element's own; in its own file, for a module of a linked file) or the citing argument cites something the module publishes.",
    ),
    // Module and contract references (modular plan M8, MX17).
    (
        "AF-GSN-017",
        "The first element is a module or contract reference with a line from it to the second: in GSN nothing is joined under a reference, which stands for the whole argument of the module it names, developed there (GSN v3 Table 1:4-1, Table 1:4-2). Repaired by removing the line.",
    ),
    (
        "AF-GSN-018",
        "The first element has the second, a contract reference, as its context: in GSN a contract reference only supports a goal (GSN v3 Table 1:4-2, goal-to-contract_reference under SupportedBy). Repaired by removing the line.",
    ),
    (
        "AF-GSN-019",
        "The module reference names the module that holds it, or one that holds that module, or one whose own module references lead back to one of those: the goal it supports would be supported by an argument that contains the goal itself (GSN v3 1:4.3.7), which is circular. No repair is offered: which module was meant is the author's.",
    ),
    // To be supported by contract (modular plan M9, MX18).
    (
        "AF-GSN-020",
        "The goal is marked to be supported by contract, yet it is supported in its own module: a goal whose support is to come from another module by a contract must not be decomposed where it is (GSN v3 1:4.3.2). No repair is offered: the author either clears the mark (setSupportedByContract false) or removes the support.",
    ),
    // What a contract module may not hold (contracts plan K1, CA6, CA7).
    (
        "AF-GSN-021",
        "A module or contract reference is held in a contract module, where neither can be used (GSN v3 Table 1:4-1): a contract module relates the interfaces of modules through away elements. No repair is offered: whether the reference or its place is wrong is the author's to say.",
    ),
    (
        "AF-GSN-022",
        "A goal of a contract module is marked to be supported by contract, a decorator that cannot be used within a contract module (GSN v3 Table 1:4-1). No repair is offered.",
    ),
    (
        "AF-GSN-023",
        "An element of a contract module is public: an interface publishes it, yet a contract module has no interface of its own and cannot publish public elements (GSN v3 1:4.7.3). No repair is offered.",
    ),
    (
        "AF-GSN-024",
        "An away element of a contract module cites an element that no interface taking part in the contract publishes: a contract module's references can only be made to elements in the interfaces of the modules it relates (GSN v3 1:4.7.3). No repair is offered: the module's author publishes the element, or the contract cites another.",
    ),
    // Support between modules (contracts plan K4, CA12).
    (
        "AF-GSN-025",
        "Circular support across modules: the elements support each other, or the one supports itself, through away elements, module or contract references, or contracts, so none of them is established. Support is followed from an away element to the element it cites, from a reference to the goals it stands for, and from the goal a contract's top away goal cites into the contract. A module may support another and be supported by it only through separate branches (GSN v3 1:4.5.2, 2:9.4.2 step 1). A circle of SupportedBy lines alone is AF-GSN-001. No repair is offered.",
    ),
    (
        "AF-GSN-026",
        "The goal is cited by the top away goal of the contract module named, as the goal requiring support, yet it is supported in its own module: a goal supported by contract must not be decomposed in its host module (GSN v3 1:4.3.2, 2:9.4.3). A contract reference under it naming that contract is not counted, nor a top away goal with nothing under it in the contract. No repair is offered: the author removes the support, or the contract cites another goal.",
    ),
    // A defeat no challenge targets (challenges plan DF6, G7).
    (
        "AF-GSN-034",
        "The node, or the line (from the first element to the second, or, with one element, the challenge it makes of a line), is marked defeated, but no challenge targets it, nor an away element repeating it: defeat is the outcome of a valid challenge (GSN v3 1:6.3.7, 1:6.3.11). A file from another tool may say so. A warning; no repair is offered: the author challenges it, or clears the defeat (setDefeated) where the file records the declaration the defeat replaced (else AF-EDIT-119).",
    ),
    // A line part of its own confidence argument (#954).
    (
        "AF-GSN-035",
        "The line from the second element to the third is part of its own confidence argument: the first element, the Claim of an assurance claim point (ACP) on that line, holds the line's upper end in its argument, below it by SupportedBy, InContextOf or neutral lines, through the confidence argument of a line there in turn (a chain of ACPs), or through another module (an away element, or a module or contract reference). The confidence would then rest on what it is about. GSN v3 1:5 does not say whether confidence may be circular; the editor refuses to make it (AF-EDIT-034, AF-EDIT-122), and a file from another tool may hold it. A warning; no repair is offered: the author removes the ACP (removeAcp) or a line that closes the circle.",
    ),
    // An away element joined to nothing (#1324).
    (
        "AF-GSN-036",
        "The away element is joined to nothing: no line reaches it, no challenge joins it and no assurance claim point (ACP) names it as its confidence Claim, so it repeats an element of another module where nothing uses it, as removing the last line to it leaves it (outside a contract module, whose top away goal is joined to nothing by design). A warning: connect it under a goal or strategy of its module (connect, or connectChild from the parent), or remove it (remove), the repair offered.",
    ),
    // A counter goal with nothing under it (#1329).
    (
        "AF-GSN-037",
        "The counter goal (a Goal a challenge leaves) has no argument or evidence under it and is not marked undeveloped, and neither it nor every challenge it makes is defeated: a challenge is complete only once an argument supporting it is developed and evidenced (GSN v3 1:6.3.8). Information, not a defect; no repair is offered: the author develops the counter argument, or marks the goal undeveloped (setUndeveloped). A Goal no challenge leaves is a claim, for which the guideline pre-check check-evidence-trace (EV.1) says this.",
    ),
    // A pattern file's own checks (pattern templates plan, TP8; T3).
    (
        "AF-GSN-027",
        "The token named (a word in curly brackets, such as {command}) is used in the elements listed, in the name, statement or label of a node or in the description of a line, which is listed by its relationship, but no parameter of the pattern declares it. Repaired by declaring it: propose with declareParameter.",
    ),
    (
        "AF-GSN-028",
        "The element is a parameter of the pattern, an abstract term written as the token named, but no name, statement or label of the pattern, and no line's description, uses that token. Repaired by removing it: propose with removeTerm.",
    ),
    (
        "AF-GSN-029",
        "The element's texts use the tokens named, but it is not uninstantiated: a token is what an instance of an uninstantiated element replaces (GSN v3 Table 1:3-2), and a concrete element is copied as it is. Repaired by marking it: setUninstantiated.",
    ),
    (
        "AF-GSN-030",
        "The pattern's top, the elements listed that no support or context line reaches, is not exactly one Goal; Use pattern builds from one top Goal. None listed: the pattern has no element. No repair is offered.",
    ),
    (
        "AF-GSN-031",
        "The pattern has no identifier, or no version, as the argument topic names: a copy of the pattern in a case is told apart by both. Set with setPatternText (topic Identifier or Version).",
    ),
    (
        "AF-GSN-032",
        "Information: the pattern's description has no intent, applicability or consequences, as the argument topic names (GSN v3 1:3.4). Set with setPatternText.",
    ),
    (
        "AF-GSN-033",
        "The element is an instance of a pattern element (its abstractForm names an element of a pattern package of the case), and its texts still hold the tokens named, which that pattern declares as parameters: a parameter left unfilled (GSN v3 1:3.1.3); or it is a line to or from such an instance, by its relationship, whose description does. Replace each with its value: setText. No repair is offered.",
    ),
    // SCCG's pre-checks (PK4): candidates only, for a reviewer to judge.
    (
        "check-explicit-strategy",
        "The element is supported directly by a sub-claim, with no strategy saying how: a candidate finding under AR.2, for a reviewer to judge.",
    ),
    (
        "check-evidence-trace",
        "The element has no evidence below it and is not marked undeveloped or to be supported by contract: a candidate finding under EV.1, for a reviewer to judge.",
    ),
    (
        "check-evidence-citation-precision",
        "The evidence cites a whole artifact: no section, table, figure or test identifier, no fragment, and no path of a file other than a document (pdf, doc, docx, odt, rtf, md, txt, html, htm, ppt or pptx). A candidate finding under EV.4, for a reviewer to judge.",
    ),
    (
        "check-evidence-control-attributes",
        "The evidence gives no owner, version, status, date or location: a candidate finding under EV.7, for a reviewer to judge.",
    ),
    (
        "check-evidence-state-fixed",
        "The evidence cites content that may change, with no fixed version or date: a candidate finding under EV.8, for a reviewer to judge. With the arguments branch and location: the location is a repository's URL on that reference, read as a branch (not a commit, nor a tag with a version number), which moves with it; a tag or a commit in the URL fixes it.",
    ),
    (
        "check-evidence-restated",
        "The evidence's text restates its work product's content instead of naming and locating it: it holds at least two of three signals, two or more distinct requirement-style identifiers (ABC-12), a file path, and four or more numbers. A candidate finding under EV.10, for a reviewer to judge.",
    ),
    (
        "check-claim-requirement-phrasing",
        "The claim's text holds a word of obligation in English: shall, must, is required to or needs to. A quotation inside the text is not read, unless the text is nothing else or its marks do not pair. A candidate finding under CL.1, for a reviewer to judge: a claim may state a fact with one of them, and a claim without them may still be no proposition.",
    ),
    (
        "check-challenge-requirement-phrasing",
        "The counter goal's text holds a word of obligation in English: shall, must, is required to or needs to. A quotation inside the text is not read, unless the text is nothing else or its marks do not pair. A candidate finding under CL.1, for a reviewer to judge: a challenge may state a fact with one of them, and one without them may still be no proposition.",
    ),
    // The evidence register.
    (
        "AF-REG-001",
        "The evidence supports and challenges nothing.",
    ),
    (
        "AF-REG-002",
        "The evidence has no location: it cites no resource with a location, and no other document.",
    ),
    (
        "AF-REG-003",
        "Nothing in this file cites the resource; its name, where it has one, is the argument. Another file may still cite it by reference, which is not read from here: removeResource removes it, and such a file then names nothing. Reported only for a resource of a plain artifact package: not a citation, not in a package interface or binding, nor in a package one names; and not in a case that names an element by an href, which is never resolved: of another file, which may cite it back, or an XPointer into this file, which may cite it.",
    ),
    (
        "AF-REG-005",
        "Nothing in this file cites the artifact: no Solution of it cites it, and nothing else in it refers to it, as removing the last Solution that cited it leaves it; its name, where it has one, is the argument. Another file may still cite it by reference, which is not read from here: removeArtifact removes it, and such a file then names nothing. Reported only for an artifact of a plain artifact package: not a citation, not in a package interface or binding, nor in a package one names; and not in a case that names an element by an href, which is never resolved: of another file, which may cite it back, or an XPointer into this file, which may cite it.",
    ),
    // The uninstantiated mark refused (W54), as propose's refusal names it.
    (
        "AF-EDIT-050",
        "The element has an implementation constraint, which only an abstract (uninstantiated) element may have, so its uninstantiated mark is not cleared.",
    ),
    (
        "AF-EDIT-051",
        "Another element names this one as its abstract form, which must stay abstract, so its uninstantiated mark is not cleared.",
    ),
    (
        "AF-EDIT-052",
        "The element names an abstract form: it is an instance of a pattern element, which is concrete, so it is not marked uninstantiated.",
    ),
    // A ball of multiplicity or optionality, or its label, refused (W47,
    // W54 to W56), as propose's refusal names it.
    (
        "AF-EDIT-053",
        "A multiplicity or optionality ball goes only on a SupportedBy or InContextOf line: not on a challenge, nor on a line drawn neutral, such as a cited one.",
    ),
    (
        "AF-EDIT-054",
        "The element at the line's lower end is under several parents, so a ball on it could not say which line it decorates.",
    ),
    (
        "AF-EDIT-055",
        "The element carries a multiplicity or optionality ball, which decorates its one line, so it is not given another parent.",
    ),
    (
        "AF-EDIT-056",
        "The line into the element carries a multiplicity or optionality ball, which needs the element uninstantiated, so its uninstantiated mark is not cleared.",
    ),
    (
        "AF-EDIT-057",
        "Only a solid ball (many) has a label, and the line into the element carries none.",
    ),
    // An ACP added, linked or removed refused (W33 to W36), as propose's
    // refusal names it for its addAcp, linkAcp and removeAcp.
    (
        "AF-EDIT-027",
        "The line is one of several drawn for its relationship, as through a Strategy: a challenge, an ACP or a defeat goes on the relationship's first line only.",
    ),
    (
        "AF-EDIT-029",
        "GSN puts no ACP there: only on a SupportedBy or InContextOf line drawn as one, or on a Solution or a Context.",
    ),
    (
        "AF-EDIT-030",
        "An ACP on a Solution or a Context comes with SACM 2.4: SACM 2.3 cannot hold it. Put it on the line instead.",
    ),
    (
        "AF-EDIT-031",
        "The line carries no ACP the diagram draws for that Claim.",
    ),
    (
        "AF-EDIT-033",
        "The goal is already an assurance claim point (ACP) of the line, so it is not linked again.",
    ),
    (
        "AF-EDIT-034",
        "The line is part of the goal's own argument, directly or through the confidence argument of a line in it (a chain of ACPs), so that argument cannot be the line's confidence argument: linking it would make the confidence circular.",
    ),
    (
        "AF-EDIT-035",
        "An ACP links only to the top goal of an argument package: a Goal no SupportedBy, InContextOf or neutral line reaches, that challenges nothing, and that is not a citation.",
    ),
    // An add, move or connection refused where the editor refuses it, as
    // propose's refusal names it, for an away element (W61) too.
    (
        "AF-EDIT-001",
        "The node is a leaf in GSN (a Solution, Context, Assumption or Justification): nothing goes under it.",
    ),
    (
        "AF-EDIT-002",
        "The GSN type of the element or line is not known (it is drawn neutral), so nothing is added under it or changed by kind.",
    ),
    (
        "AF-EDIT-003",
        "In GSN a Strategy is supported only by Goals.",
    ),
    (
        "AF-EDIT-004",
        "The Strategy is not the reasoning of exactly one inference, so there is no single line for what goes under it.",
    ),
    (
        "AF-EDIT-005",
        "The file has no argument package to hold the element.",
    ),
    (
        "AF-EDIT-006",
        "Only a Goal is added at the top level, with no parent.",
    ),
    (
        "AF-EDIT-011",
        "The element named is not one the command acts on: the diagram draws no node or line by that id, or what it names is not of a kind the command takes there, such as a line named as a parent, or a node other than a Strategy for foldStrategy. Name a node (or line) of the kind the command describes, by the id element or argument_tree gives.",
    ),
    (
        "AF-EDIT-015",
        "Something in the file depends on the element or its line, such as an assurance claim point on the line or content the diagram does not show, so it is not changed. A removal, a move, a connection, an add under a strategy and a repair are also refused when a line they would take a premise out of, or add one to, is declared other than asserted (assumed, axiomatic, needsSupport, asCited), abstract or cited, or a move would carry a line's description to another conclusion: that is not carried to other premises unseen. A removal is refused too when a relationship it would delete is one the diagram does not draw, or names a reasoning the diagram does not show there, or also has a source, or its strategy, in another file: that would go unseen. A repair is refused too when no context line already there can keep the name of the support line it takes away: each has another name, or joins other elements as well. In a proposal, AF-REVIEW-028 then names the relationship and what it holds (assumed, axiomatic, needsSupport, asCited, abstract, cited, described or reasoning), and for reasoning the element it names; no command clears a reasoning, so tell the user which element and line it is. element gives a line's declaration. A declaration of assumed, axiomatic or needsSupport is cleared first with clearDeclaration on that relationship, if the user agrees the line no longer says it.",
    ),
    (
        "AF-EDIT-121",
        "The line's declaration is not cleared: it is declared asCited, or is a citation, so its declaration is that of the relationship it cites, in another module or case; clearing it here would assert what is only cited.",
    ),
    (
        "AF-EDIT-120",
        "The node is one of several premises (sources) of a relationship that is challenged, so it is not removed, moved out of it or repaired out of it: a challenge of \"A and B support C\" is not one of \"B supports C\". Remove or move the challenge first.",
    ),
    (
        "AF-EDIT-016",
        "The element is under more than one element, so there is no single line to move it by.",
    ),
    (
        "AF-EDIT-017",
        "The element is joined in a way a move does not carry: it challenges several things, shares its challenge with another element, is supported as well as challenging, or is not a Goal or a Solution and challenges; or its line is not plain support or context.",
    ),
    (
        "AF-EDIT-018",
        "The argument would go in a circle: an element cannot go under itself or what is below it, nor in support under what supports it through another module, by an away element (supported by what it cites) or a module or contract reference (by the goals it stands for). For a new away element or module reference, what it cites or stands for is above the place, or rests on it through another module. Where only support closes the circle, the same element is taken as context.",
    ),
    ("AF-EDIT-019", "The element is there already."),
    (
        "AF-EDIT-122",
        "The place is in the confidence argument of a line the element's own argument holds, through an assurance claim point (ACP) on that line, or a chain of them: under it, that line would be part of its own confidence argument, which would be circular. The same for an away element or a module reference added there, by what it cites or stands for. Remove the ACP first, if the line's confidence argument is to change.",
    ),
    (
        "AF-EDIT-123",
        "instantiate finds no pattern notation to instantiate: the branch below the Goal it hangs from holds no uninstantiated node, no multiplicity or optionality ball and no choice. Pattern notation in a case is instantiated from a node that holds it, or the Goal above it.",
    ),
    (
        "AF-EDIT-124",
        "instantiate finds no Goal to hang the pattern from: there is no concrete Goal above the pattern notation (one not uninstantiated, with no ball on the line into it, and no pattern notation above it), or a node between it and the notation has more than one parent, so which branch is meant is not known. Ask on the Goal above the pattern instead.",
    ),
    (
        "AF-EDIT-125",
        "instantiate would move a branch the rest of the case names: a node of it has a parent outside it (a second parent), an element outside it refers to one of its elements, a context sits on one of its lines (GSN draws none there), the confidence argument of an assurance claim point on one of its lines is named by another line too or shares its package with something else, or the Goal's own context is also a node of it. The assurance claim points of its lines otherwise move with it. Remove that line or reference first, or instantiate from a Goal whose branch is its own.",
    ),
    // A text written in a language that is neither of the case's two
    // (LG7 of the languages plan, #837).
    (
        "AF-EDIT-127",
        "The text is to be written in a language that is neither of the two the case's texts are written in: English, and the case's second language (case_overview's edit_languages; the language other than English its own texts hold, not those inside a pattern's copy nor the names of packages, else the one the user chose in Assurance Forge for this session, else the one the case is read in when that is not English). In a proposal, AF-REVIEW-028 then gives the language asked (empty when it is not shaped as a language tag), English as the case holds it, and the second language when it has one. A name may also be written in the language it has, or with an empty language when it has none. Write the text in one of those: a statement in a language it does not hold is added beside the others, never in place of one.",
    ),
    // The case's texts with no language tagged (W92, #1195).
    (
        "AF-EDIT-128",
        "tagUntagged was given a language that is not a well-formed BCP 47 language tag (a language of two to eight letters, then a script, region or variant if needed, such as en, de, ja-JP or zh-Hant), so no text was tagged. Give the language tag the user said the case's texts with no language are written in; never guess it from the text.",
    ),
    (
        "AF-EDIT-129",
        "tagUntagged was given a language that would be the case's third: its own texts, not those inside a pattern's copy, already hold a second language besides English, and the language given is neither English nor that one, so no text was tagged. A third language's texts are read only in the editor. Give English or the case's second language (case_overview's edit_languages), whichever the user says the texts with no language are in.",
    ),
    // A connection that does not say its line (W47, W96; #1324).
    (
        "AF-EDIT-049",
        "The element is joined to nothing and takes either line, support or context (an away goal, or a module reference), the parent allows both, and the command does not say which: give asContext, true for context and false for support. Where the parent allows only one, that one is drawn without it. A goal of another module connected with connectChild, cited by a new away goal, needs it too where the parent allows both. A move does not take asContext: give such an element its first parent with connectNode.",
    ),
    (
        "AF-EDIT-020",
        "The place is in another argument package, and no line is made between packages by a move, a connection or a challenge: to use an element of another module, add an away element citing it (addAway).",
    ),
    // A module added, renamed or removed, refused (W57 to W59), as
    // propose's refusal names it.
    (
        "AF-EDIT-058",
        "A module's name cannot be empty: it is the module identifier GSN draws.",
    ),
    (
        "AF-EDIT-059",
        "Another argument package or interface of the file has that name, or that id, so the name would not identify the module.",
    ),
    (
        "AF-EDIT-060",
        "The element is not an argument package of the file, or is one in a pattern's copy, which is no module of the case, so it is not added beside or inside, renamed or removed as a module, related by a contract module or named by a module reference.",
    ),
    // The case's own name (W93, #1235).
    (
        "AF-EDIT-130",
        "setCaseName names the case's own package, an AssuranceCasePackage at the top of the file, which case_overview gives with its id, and the element named is not one. A module's name is set with renameModule. An abstract package is a pattern's, and its name the pattern's: in a pattern file, one whose top packages are all abstract (case_overview says pattern), set it with setPatternText (topic Name); beside a case it is not changed.",
    ),
    (
        "AF-EDIT-131",
        "The case's name cannot be empty: it is what its exports are titled by.",
    ),
    // A glossary added or renamed (W110, W111, #1602).
    (
        "AF-TERM-007",
        "The element named is no glossary: a terminology package of the case, which case_overview lists among the packages with its id. A term or a category is added to one of those, and setGlossaryName renames one of those.",
    ),
    (
        "AF-TERM-013",
        "Another glossary of the case has that name, and a glossary is shown and chosen by its name. Give another name, or add the terms to the glossary that has it.",
    ),
    (
        "AF-TERM-014",
        "A glossary's name cannot be empty: it is shown and chosen by it.",
    ),
    // A statement's text moved to another language, or removed (#1307).
    (
        "AF-EDIT-134",
        "The node's statement holds no text in the language named, so there is none to move to another language or remove. A language is named by its tag as the file has it (en, de, fr), and English also names a text with no language that is read as English; an empty language names a text with no language. element gives the statement in the language read: ask the user which text they mean.",
    ),
    (
        "AF-EDIT-135",
        "The node's statement already holds a text in the language the text is to be moved to, and whenHeld is refuse: nothing is replaced unasked. Ask the user whether the two texts are in each other's language (whenHeld swap) or the one there is to go (whenHeld replace).",
    ),
    // A node's further descriptions added, edited or removed (#1364).
    (
        "AF-EDIT-136",
        "The node holds no further description at the place named. index counts the node's descriptions in the file's order: 1 is the second description, the first after the statement; the first, at 0, is the statement, set with setText. element lists the further descriptions in order: read it again, as a removal moves those after it up one place.",
    ),
    (
        "AF-EDIT-137",
        "The node has no description, so a description added would be its first, which is its statement: set the statement with setText, field Statement, then add a further description after it.",
    ),
    (
        "AF-EDIT-138",
        "The statement's last text is not cleared or removed while the node has further descriptions: its description would go, and the next would become the statement the diagram draws. Remove the further descriptions first, or write the statement's text instead. The same holds for the description of a module, a contract module or the case (setPackageDescription) where the file gives it more than one.",
    ),
    // A package's description set (W102, #1358).
    (
        "AF-EDIT-139",
        "setPackageDescription sets the description of a module (an argument package, a module of modules among them), a contract module or the case's own package, which case_overview gives with their ids, and the element named is none of these: an interface, a pattern's copy or what it holds, a node, or a package of a pattern file, whose description is the pattern's, set with setPatternText (topic Intent).",
    ),
    // A node made public in a module around its own (W107, #1361).
    (
        "AF-EDIT-144",
        "setPublic names a module that is neither the node's own nor a module of modules around it: an element is published by its own module, and promoted only by the modules that hold that one (GSN v3 1:4.6.5). Name one of those, or leave module out for its own.",
    ),
    // A node moved into another module (W105, #1359).
    (
        "AF-EDIT-140",
        "The module the node is to move into already has a node with the identifier of the node or of one that moves with it, and each module has its own namespace of identifiers (GSN v3 1:4.2.2). Renumber or rename one of them first (setText, field Identifier), or choose another module.",
    ),
    (
        "AF-EDIT-141",
        "The node, or one that would move with it (what is drawn under it only through it), is public: its module's interface cites it, and would then publish an element of another module. Clear its public mark first (setPublic false), where no away element cites it, then move it.",
    ),
    (
        "AF-EDIT-143",
        "A module or contract reference names a module, with no interface, whose top goals the move would change: the node would become one of the chosen module's top goals, or stop being one of its own module's. The reference would then stand for other goals than it does, which its evidence trace and review packets follow. Choose another module, or change the reference first.",
    ),
    (
        "AF-EDIT-142",
        "After the move an away element would cite an element of its own module: an away element of the module chosen cites the node or one that moves with it, or one that moves is an away element citing an element of that module. An away element repeats an element of another module only. Remove that away element first, or choose another module.",
    ),
    (
        "AF-EDIT-061",
        "The module holds elements, a link to an element of another file, or content Assurance Forge does not read, so it is not removed: only an empty module is.",
    ),
    (
        "AF-EDIT-062",
        "Something outside the module, or outside the pattern package (removePattern), refers to it or into it, so it is not removed.",
    ),
    (
        "AF-EDIT-063",
        "The module is the only element at the top of the file, and a file cannot be written with none, so it is not removed.",
    ),
    // An away element added, or what it repeats changed or removed,
    // refused (W60 to W63), as propose's refusal names it.
    (
        "AF-EDIT-064",
        "An away element repeats an element of another module: the element named is in the same argument package as the place the away element would go, or in none, or no other argument package holds an element of that kind.",
    ),
    (
        "AF-EDIT-065",
        "The element named is not one an away element of that kind repeats: an away goal cites a goal, an away solution a solution, an away context a context, an away assumption an assumption, an away justification a justification; not a strategy, counter goal, counter evidence, placeholder or neutral node, and not an away element or an interface's citation (cite the element itself). A strategy has no away kind.",
    ),
    (
        "AF-EDIT-066",
        "Nothing goes under an away element: it is developed in the module it cites, so no support or context is added, moved or connected under it. In a contract module an away goal takes an away goal in support and an away context, assumption or justification as context, and nothing else.",
    ),
    (
        "AF-EDIT-067",
        "An away element's identifier, name, statement, undeveloped mark, to-be-supported-by-contract mark and defeat are those of the element it cites, so they are changed there, not on the away element.",
    ),
    (
        "AF-EDIT-068",
        "Away elements in other modules cite the element, or an element its removal would delete, so it is not removed: remove those away elements first. A proposal's refusal names their ids after the code: each away element's own SACM id, which tells apart two that cite the same element and so show the same GSN identifier.",
    ),
    // Pattern notation added in a case (W65; pattern templates plan, TP20),
    // as propose's refusal names it.
    (
        "AF-EDIT-069",
        "Pattern notation is added only in a pattern file, one whose top packages are all abstract (case_overview says pattern): in a case the uninstantiated mark is not set, no multiplicity or optionality ball is put on a line, no ball is given a label, no choice is added (addChoice) and no choice is given a label. A case only removes them: the mark cleared, the ball set to none, an empty label, the choice removed (removeChoice).",
    ),
    // A choice added, labelled or removed (W83 to W85; pattern plan G5),
    // as propose's refusal names it.
    (
        "AF-EDIT-110",
        "A choice ranges over two alternatives or more: the Goal has fewer than two support lines for addChoice to take.",
    ),
    (
        "AF-EDIT-111",
        "A choice ranges over Goals: a support line of the Goal goes to a Solution or another node that is not a Goal, or is cited, so addChoice does not take it; and only a Goal is added under a choice, no Solution, context or other kind.",
    ),
    (
        "AF-EDIT-112",
        "A choice is not added under a Strategy, over a line into a Strategy, nor a Strategy under a choice: SACM would need a second inference with an element between the two, which the decided carrier does not give (pattern plan G5-Q2, decided on 13 December 2026 to stay refused). Write each alternative as a Goal, with its own Strategy below it where it has one.",
    ),
    (
        "AF-EDIT-116",
        "The element or line is defeated: its declaration says defeated, and a tag keeps the declaration it replaced. No command writes the declaration of a defeated element, sets or clears its undeveloped or to-be-supported-by-contract mark, develops it, or adds a source to a defeated relationship, takes one out or gives it another target: what was defeated is not changed while the defeat stands (challenges plan DF8). Clear the defeat first: setDefeated with defeated false.",
    ),
    (
        "AF-EDIT-117",
        "Only a goal (a counter goal too), an assumption or a justification, or a SupportedBy, InContextOf or challenge line, is marked defeated: SACM 2.3 holds defeat on a claim or an asserted relationship only, so a strategy, a solution, a context, a module, a contract or a reference to one cannot be declared defeated (GSN v3 Table 1:6-1 allows it; gap row 3). A strategy's inference is marked on the line into the strategy.",
    ),
    (
        "AF-EDIT-118",
        "Defeat is the outcome of a valid challenge (GSN v3 1:6.3.7, 1:6.3.11): only a node or line that a challenge targets is marked defeated (challenges plan DF6). Challenge it first.",
    ),
    (
        "AF-EDIT-119",
        "The defeat is not cleared: the element records no declaration the defeat replaced (the tag assuranceForge.gsn.declaration is missing, empty or says two things), as in a file from another tool, so which declaration to restore is not known.",
    ),
    (
        "AF-EDIT-114",
        "A choice takes only a new Goal under it, as one more alternative, and its label (setText of its statement); it is removed with removeChoice, not remove, and is not moved, connected, challenged, marked uninstantiated or given an identifier or a name; nothing is moved or connected under it.",
    ),
    // The public decorator set or cleared (W67; modular plan MX16), as
    // propose's refusal names it.
    (
        "AF-EDIT-070",
        "Only what an away element may repeat is made public: a goal, solution, context, assumption or justification that is not itself an away element, not a counter goal or counter evidence, and not a placeholder. A strategy, and anything else, is not published (GSN v3 Table 1:4-1).",
    ),
    (
        "AF-EDIT-071",
        "The element's module has several interfaces, so which one is to publish it cannot be told: the element is not made public here. Add its citation to the interface meant in another tool.",
    ),
    (
        "AF-EDIT-072",
        "Away elements in other modules cite the element through its module's interface, so its public mark is not cleared: remove those away elements first. A proposal's refusal names their ids after the code.",
    ),
    (
        "AF-EDIT-073",
        "The element's module, or a module around it that the citing argument is not in, has an interface that does not publish the element, so no away element cites it (GSN v3 2:9.6.7): make it public there first (setPublic, with module for a module around its own).",
    ),
    // A module reference added, and what is refused near one (W68, W69;
    // modular plan M8), as propose's refusal names it.
    (
        "AF-EDIT-074",
        "The element is a module or contract reference: nothing is added, moved or connected under it and it is not challenged, since it stands for the whole argument of the module it names (GSN v3 Table 1:4-2 lists no line from it).",
    ),
    (
        "AF-EDIT-075",
        "The element is a module or contract reference, whose identifier is the module's or contract's it names: rename that module instead (renameModule). Its name and statement are its own and can be set.",
    ),
    (
        "AF-EDIT-076",
        "A module reference names another module than the one it goes into, not one that holds that one, and not one whose module references lead back to either, whose argument would then support itself (GSN v3 1:4.3.7); or no module of the case can be named from there.",
    ),
    // The to-be-supported-by-contract mark (W70; modular plan M9, MX18), as
    // propose's refusal names it.
    (
        "AF-EDIT-077",
        "A goal to be supported by contract has no support in its own module (GSN v3 1:4.3.2): the mark is not set on a goal something supports, and nothing is added, moved or connected in support under a goal that has it. Clear the mark first (setSupportedByContract false) to develop the goal here.",
    ),
    (
        "AF-EDIT-078",
        "Only a goal is marked to be supported by contract (GSN v3 Table 1:4-1): not a strategy, solution, context, assumption, justification, module or contract reference or neutral node, and not a counter goal, whose support no contract can provide since no away goal repeats it.",
    ),
    (
        "AF-EDIT-079",
        "The element is in a contract module (an argument package binding), where the editor does not make this change: there it adds away elements and the lines between them (addAway), removes them, and connects an away element joined to nothing under an away goal (connect), but does not move a node, connect one of its own or one that has a line already, repair a join, renumber, fold a strategy, link an ACP, or set the undeveloped, uninstantiated or multiplicity marks.",
    ),
    // A contract module made and edited (W71 to W74; contracts plan K2), as
    // propose's refusal names it.
    (
        "AF-EDIT-080",
        "A contract module holds only away elements and the lines between them: SACM 2.3 cannot hold an element of its own in an argument package binding (its 11.5 constraint), so no goal, strategy, solution, context, assumption, justification, counter goal, counter evidence or ACP is added in one, and nothing is added under an element of its own that the file holds there. Add an away element (addAway) citing what a participant's interface publishes.",
    ),
    (
        "AF-EDIT-081",
        "A module or contract reference cannot be used within a contract module (GSN v3 Table 1:4-1).",
    ),
    (
        "AF-EDIT-082",
        "The public and to-be-supported-by-contract decorators are not set within a contract module, which has no interface of its own and publishes nothing (GSN v3 1:4.7.3, Table 1:4-1). A mark the file left there can be cleared.",
    ),
    (
        "AF-EDIT-083",
        "A contract module relates the interfaces of the modules it names (SACM 2.3 11.5): the module named has no interface. Make one of its elements public first (setPublic), which gives it one.",
    ),
    (
        "AF-EDIT-084",
        "A contract module relates two or more different modules (SACM 2.3 11.5, participantPackage[2..*]).",
    ),
    (
        "AF-EDIT-085",
        "An away element of a contract module cites only what the interface of one of the modules it relates publishes (GSN v3 1:4.7.3): the element is in no participant's interface, or not in that of the `module` named. Make it public in its module (setPublic), if that module takes part; or leave `module` out, or name another that publishes it.",
    ),
    // A module holding modules (MX21 a): a package holds either an
    // argument or modules, as propose's refusal names it.
    (
        "AF-EDIT-086",
        "The argument package holds modules, and SACM 2.3 lets a package that holds modules hold nothing else (11.4), so no node is added to it: add it in one of the modules it holds, or add a module inside it (addModuleInside) for the argument.",
    ),
    (
        "AF-EDIT-087",
        "The argument package holds an argument, and SACM 2.3 lets a package that holds modules hold nothing else (11.4), so no module is added inside it: add the module beside it (addModule), or inside an empty module or one that holds only modules.",
    ),
    // A delete refused because XMI metadata names what it deletes (#799).
    (
        "AF-EDIT-089",
        "XMI metadata in the file (an xmi:Add's addition, an xmi:Difference's container or an xmi:Replace's replacement) names an element the change would delete, or something it holds, or a value a text set would drop, and would then name nothing, so it is not made: the metadata is the file's, and is not changed.",
    ),
    // A pattern's description set in a case (W77, W78; pattern templates
    // plan, TP4, TP19).
    (
        "AF-EDIT-090",
        "A pattern's description is set only in a pattern file, one whose top packages are all abstract (case_overview says pattern): in a case no topic of it (setPatternText) is set, nor an element's participant text (setText with the field Participant).",
    ),
    // A parameter declared where it cannot be (W79; pattern templates plan,
    // TP5, TP6).
    (
        "AF-EDIT-091",
        "A parameter is declared only in a pattern file, one whose top packages are all abstract (case_overview says pattern): in a case, braces in a text are plain text.",
    ),
    (
        "AF-EDIT-092",
        "A parameter is one token in curly brackets, such as {command}, with no other text: angle brackets and empty braces are not tokens.",
    ),
    (
        "AF-EDIT-093",
        "A term of the file is already written as the token: a parameter declares it, or a concrete term has the same text and could not be told from it.",
    ),
    // A use of a pattern refused (W80, W81; pattern templates plan, T4),
    // or an edit inside the copy a use made.
    (
        "AF-EDIT-094",
        "The pattern text given (usePattern's pattern, or propose's new_pattern) is not a pattern file read strictly: not every package at its top is an abstract AssuranceCasePackage.",
    ),
    (
        "AF-EDIT-095",
        "The pattern has no identifier or no version (assuranceForge.pattern.identifier, assuranceForge.pattern.version on its root package), which tell its copy in a case apart; its author gives them.",
    ),
    (
        "AF-EDIT-096",
        "The case already holds a copy of a pattern with this identifier and version, and other content: the changed pattern needs a new version before it is used.",
    ),
    (
        "AF-EDIT-097",
        "A pattern is used only on a Goal with no support line below it, so that the use does not mix with support already there; use it on another Goal, or with goal null for a new top-level Goal.",
    ),
    (
        "AF-EDIT-098",
        "The pattern's top is not exactly one Goal, which a use builds from.",
    ),
    (
        "AF-EDIT-100",
        "The pattern holds what a use does not build: something other than Goals, Strategies, Solutions, Contexts, Assumptions, Justifications and choices joined by support and context lines under one top Goal, with the assurance claim points on those lines, such as an away element, a challenge, a second root, a ball the view does not draw, an expression or other reference in a node's texts, or a line into a ball's or an alternative's branch from outside it; or an assurance claim point whose confidence claim a line outside such a branch names too, or whose confidence argument has a package of its own that holds anything else (a module description among it); or a choice that is not between Goals below a Goal, has a Strategy above or below it, or whose label asks more alternatives than it has; or content Assurance Forge keeps without reading it that holds an id, or names an element the use gives another id (one the case has, or keeps for its review).",
    ),
    (
        "AF-EDIT-145",
        "A line of the pattern holds a text a use cannot build: a note, a tag or a description that names an element by reference, which would name the pattern's element from the case; or a description with a token that a solid ball's list below the line gives a value per instance, where the line, made once for all of them, keeps the token and no warning would say so. The token is kept with the warning AF-GSN-033, and not refused, where the pattern declares it and an end of the line that is always built, a choice aside, is uninstantiated in the pattern. In the pattern's file, write the reference as text, or take the token out of the line's description (setText on the line's relationship).",
    ),
    (
        "AF-EDIT-146",
        "The pattern has more than 200,000 lines between its elements or repeats more text than Assurance Forge opens, or would leave the case so. Nothing is changed.",
    ),
    (
        "AF-EDIT-101",
        "The answers given to usePattern are not those the pattern asks: each parameter asked once needs one non-empty value, each ball one answer by the id of the element it is on, and each solid ball's instance one non-empty value for each parameter that varies per instance; nothing the pattern does not ask. A ball inside a solid ball's branch is answered once per instance of it, `within` giving the index of that instance's row in the answer of each solid ball around it, outermost first (left out for a ball no solid ball holds), and only where each hollow ball around it is included. Each choice is answered in `choices`, by its element, with `chosen` the elements of the alternatives kept and `within` as for a ball; one inside an alternative's branch only where that alternative is chosen.",
    ),
    (
        "AF-EDIT-115",
        "A choice in usePattern's `choices` keeps a number of alternatives its label does not allow: exactly m for a label \"m of n\" (the pattern tool's `bound`), one at least for any other label or none. An alternative chosen but not built, its own ball answered as left out or with no instance, does not count.",
    ),
    (
        "AF-EDIT-102",
        "A pattern is used in a case, not in a pattern file.",
    ),
    (
        "AF-EDIT-103",
        "The element is inside a pattern package of the case, the copy of a pattern a use made, which no edit changes: edit the pattern's own file and use it again under a new version.",
    ),
    (
        "AF-EDIT-104",
        "The case has no root AssuranceCasePackage that is not abstract, to hold the pattern's copy.",
    ),
    (
        "AF-EDIT-105",
        "The Goal is already an instance of a pattern element (it has an abstractForm), and the pattern's top is uninstantiated: SACM holds one abstractForm, so use the pattern on another Goal or with goal null.",
    ),
    // A pattern package removed, refused (W82; pattern templates plan, T5).
    (
        "AF-EDIT-106",
        "A concrete element of the case is an instance of an element of the pattern package (its abstractForm names it), so the package is not removed: the instance would name nothing. A Goal standing for the pattern's uninstantiated top is not counted: the removal unlinks it. Remove the other instances first.",
    ),
    (
        "AF-EDIT-107",
        "The element is not a pattern package of the case, the copy of a pattern a use made, which is what removePattern removes.",
    ),
    (
        "AF-EDIT-109",
        "usePattern needs one pattern: either pattern, a pattern file's whole text, or copy, the SACM id of a pattern package the case holds (as the patterns tool lists it), never both; or the copy named is no pattern package of the case.",
    ),
    (
        "AF-EDIT-108",
        "The pattern package holds a link to an element of another file, or content Assurance Forge does not read, so it is not removed: that would be lost unseen.",
    ),
    // A command of the evidence refused (W45, W46, W52, W53, W101, W103),
    // as propose's refusal names it.
    (
        "AF-EVID-001",
        "The element is not a node drawn as a Solution, so it has no location, artifact name, version, date, owner or status; or it is an away solution, whose evidence is that of the solution it cites, given there.",
    ),
    (
        "AF-EVID-002",
        "The resource named is not one the Solution cites directly.",
    ),
    (
        "AF-EVID-003",
        "The location's value, or the artifact's name, owner or status, is a term's expression, so it is not changed as text.",
    ),
    (
        "AF-EVID-004",
        "The Solution cites several resources: name the one whose location is set.",
    ),
    (
        "AF-EVID-005",
        "Something in the case refers to the location, or to a value a clear would remove, or to the artifact's owner or status, so it is not cleared.",
    ),
    (
        "AF-EVID-006",
        "The element is not a resource (a SACM Resource), so it is not removed as one.",
    ),
    (
        "AF-EVID-007",
        "Something in the case refers to the resource, or to something it holds, so it is not removed: remove what refers to it first. Or XMI metadata in the file names one of them, which no command changes: the resource then stays.",
    ),
    (
        "AF-EVID-008",
        "The artifact named is not one the Solution cites directly, so its name, version, date, owner and status are not changed here.",
    ),
    (
        "AF-EVID-009",
        "The Solution cites several artifacts: name the one whose name, version, date, owner or status is set.",
    ),
    (
        "AF-EVID-010",
        "setEvidenceArtifact with field Name gives a name where there was none, a new Artifact's or one whose name holds no text, and names no language, or an empty one. Give language: the one the name is written in, English or the case's second language (case_overview's edit_languages); never guess it. A name that has text keeps its own language when none is given.",
    ),
    (
        "AF-EVID-011",
        "citeEvidence names what is no Artifact or Resource of the open file, or one a pattern's copy holds: name an Artifact or a Resource the case holds, by its SACM id, such as one element tells another Solution cites.",
    ),
    (
        "AF-EVID-012",
        "The Solution cites that Artifact or Resource already: nothing is cited twice.",
    ),
    (
        "AF-EVID-013",
        "The element is not an artifact (a SACM Artifact), so it is not removed as one.",
    ),
    (
        "AF-EVID-014",
        "Something in the case refers to the artifact, or to something it holds, so it is not removed: remove what refers to it first. Or XMI metadata in the file names one of them, which no command changes: the artifact then stays.",
    ),
    (
        "AF-EVID-015",
        "The artifact may take part in how modules link, or something this file does not read may cite it, so it is not removed: it is a citation; or it is held, at any depth, in a package interface or binding; or its package is one an interface or binding names, as it implements or joins it; or the case names an element by an href, which is never resolved: of another file, which may cite it back, or an XPointer into this file, which may cite it and is not evaluated. Only an artifact of a plain artifact package, in a case that names nothing by an href, is removed as one nothing cites.",
    ),
    (
        "AF-EVID-016",
        "The resource may take part in how modules link, or something this file does not read may cite it, so it is not removed: it is a citation; or it is held, at any depth, in a package interface or binding; or its package is one an interface or binding names; or the case names an element by an href, which is never resolved: of another file, which may cite it back, or an XPointer into this file, which may cite it.",
    ),
    (
        "AF-EVID-017",
        "stopCiting names an element the Solution does not cite directly, so there is no citation of it to stop: name an Artifact or a Resource from that Solution's evidence, by the id element gives.",
    ),
    (
        "AF-EVID-018",
        "stopCiting names what the Solution cites but is no Artifact or Resource of the open file, such as an Activity, Event, Participant or Technique, or an id that names nothing: only a citation of an Artifact or a Resource is stopped.",
    ),
    (
        "AF-EVID-019",
        "setCovers names what is no Artifact of the case, or the input itself: name the report, an Artifact a Solution cites, by the id element gives.",
    ),
    (
        "AF-EVID-020",
        "setCovers has no key: give the one a file of changes names the input by, such as brake-control-unit.",
    ),
    (
        "AF-EVID-021",
        "The case has no input with that key: give name, and the language it is written in, to add it; or use the key it has, as element gives it for a report that covers it.",
    ),
    (
        "AF-EVID-022",
        "The case has an input with that key already, under another name, which it keeps: leave name and language out to cover it, or use another key for another thing.",
    ),
    (
        "AF-EVID-023",
        "The file records what this report covers together with other reports, or refers to that record, so it is not changed for this report alone.",
    ),
    (
        "AF-EVID-024",
        "The case says another report covers this artifact, so its version is not given, changed or cleared: that would change what the other report examined. For evidence of a new version, cite a new artifact. When the Solution cites no other Artifact: stopCiting for this one, then setEvidenceArtifact with no artifact, which makes one; give its name, date, owner and status again. When it cites others, that would change one of them: stopCiting for each, setEvidenceArtifact for the new one, then citeEvidence for each of the others.",
    ),
    // The glossary.
    (
        "AF-GLOS-001",
        "Several terms of the glossary have this text, so where it is used it could mean any of them; the text is the argument.",
    ),
    (
        "AF-GLOS-002",
        "The term has no definition; its text is the argument.",
    ),
    (
        "AF-GLOS-003",
        "The element uses a word the glossary does not define; the word is the argument.",
    ),
    // The file's texts with no language (#1307).
    (
        "AF-LANG-001",
        "The case has texts with no language. They are read as English and nothing is wrong, but a case written in another language is read wrongly until they are tagged. The user tags them in Assurance Forge; or propose tagUntagged with the language the user says they are written in, never one guessed from the text.",
    ),
    // What the diagram does not draw (the mapping record's AF-VIEW codes).
    (
        "AF-VIEW-001",
        "The GSN type the file records for the element does not agree with what it is, so it is not used.",
    ),
    (
        "AF-VIEW-002",
        "The element's GSN type is unknown, so it is drawn neutral: it is defeated and the file records neither the declaration the defeat replaced nor a GSN type (drawn with the defeated cross), or it is declared as cited without being a citation.",
    ),
    (
        "AF-VIEW-003",
        "The element is neither plainly evidence nor plainly context: it is drawn neutral.",
    ),
    (
        "AF-VIEW-004",
        "The element is a citation that is not an away element: it cites an element of its own argument package, or it is a cited relationship. It is drawn neutral.",
    ),
    (
        "AF-VIEW-005",
        "The relationship is abstract (uninstantiated), which the diagram does not mark on its line; an abstract node is drawn with the uninstantiated mark and sends no code.",
    ),
    (
        "AF-VIEW-006",
        "The element is of a kind the diagram does not draw.",
    ),
    (
        "AF-VIEW-008",
        "The declaration of the relationship is not drawn.",
    ),
    (
        "AF-VIEW-009",
        "An end of the relationship cannot be placed in the diagram; the end, where one is named, is the argument.",
    ),
    (
        "AF-VIEW-010",
        "The relationship is between artifacts, which the diagram does not draw.",
    ),
    (
        "AF-VIEW-012",
        "The meta-claims of the element are not drawn.",
    ),
    ("AF-VIEW-013", "The structure of the Strategy is not drawn."),
    (
        "AF-VIEW-014",
        "The element holds the place a Strategy's first Goal will take, for SACM, and is not drawn.",
    ),
    (
        "AF-VIEW-015",
        "The element is the confidence Claim an assurance claim point shows; it is not drawn as a node.",
    ),
    (
        "AF-VIEW-016",
        "The element's multiplicity tag is not drawn as a ball: its value is not many or optional, or no SupportedBy or InContextOf line reaches the element.",
    ),
    (
        "AF-VIEW-017",
        "The element's multiplicity tag is not drawn as a ball: several SupportedBy or InContextOf lines reach the element, and the tag cannot say which one it decorates.",
    ),
    (
        "AF-VIEW-018",
        "The element's multiplicity label is not drawn: there is no solid ball on the line into it, or the label tag names no one implementation constraint of the element with text to show.",
    ),
    (
        "AF-VIEW-019",
        "The element is a citation that is no away element, so it is drawn neutral: it cites nothing, an element the diagram does not draw, an element of a kind no away element repeats (a reference citing a goal, an assumption or a justification, or a claim citing a solution or a context; counter goals and counter evidence), an ordinary away element of another module, or a chain of interface citations that returns, leaves the module it publishes or goes through more than 100 interfaces.",
    ),
    // A file the case cites by href, read beside it (modular-files plan SF2).
    (
        "AF-LINKED-001",
        "A file the case cites is not there: no file is at the path its reference names from the case's folder, so it was not read.",
    ),
    (
        "AF-LINKED-002",
        "A file the case cites is outside the folders this server was allowed, so it was not read. The user allows folders in the client's setup.",
    ),
    (
        "AF-LINKED-003",
        "A file the case cites could not be read: the system refused it, or it is larger than a case is read.",
    ),
    (
        "AF-LINKED-004",
        "The case cites a file by a reference that is not relative to its folder (an absolute path or a scheme such as https:), which is kept as it is and never read.",
    ),
    (
        "AF-LINKED-005",
        "The case open does not cite that file, or nothing is open, so nothing was read.",
    ),
    (
        "AF-LINKED-006",
        "The case has no folder (it was dropped or is new), so a file it cites cannot be found beside it; the user chooses the file instead.",
    ),
    (
        "AF-LINKED-007",
        "A file the case cites is not SACM 2.3 that a strict read accepts, so it was not read; the reader's code is its cause.",
    ),
    (
        "AF-LINKED-008",
        "The file the case cites is the case's own file, which is never read beside it as another file.",
    ),
    (
        "AF-LINKED-009",
        "With the other files the case cites, this one has more bytes, lines, ids or repeated text than Assurance Forge opens. It is not read; the case is open without it.",
    ),
    (
        "AF-VIEW-020",
        "The element cites an element of another file, which is not read here (the user has not chosen to read the file, its reference is not relative to the case's folder, or the reference is made by an interface citation of this file or from within a linked file), so it is drawn neutral.",
    ),
    (
        "AF-VIEW-021",
        "The element is a citation whose declaration is neither asCited nor the kind of the element it cites, so it is drawn neutral rather than as an away element.",
    ),
    (
        "AF-VIEW-022",
        "The element is a contract reference whose contract module (an argument package binding) is held in an interface, or in an assurance case package's binding, which the view does not draw, so it does not open. The reference itself is drawn.",
    ),
    (
        "AF-VIEW-023",
        "The element carries the to-be-supported-by-contract tag (assuranceForge.gsn.supportedByContract), but the tag is not drawn: the element is not a goal declared needsSupport, it is a counter goal, or the tag's value is not true. The tag is kept as the file has it.",
    ),
    (
        "AF-VIEW-024",
        "The element carries the role tag assuranceForge.gsn.role = Choice, but no choice is drawn: it is not an ArgumentReasoning that would be drawn as a Strategy, or another of its role tags says something else. It is drawn by the other rules, and the tag is kept as the file has it.",
    ),
    (
        "AF-VIEW-025",
        "The choice's lowerBound or upperBound tag is not what its label says: a label m of n (or m out of n) is upperBound = m, with no lowerBound or one of m too; any other label is no bound. The diamond is drawn with its label, and the tags are kept as the file has them.",
    ),
    (
        "AF-VIEW-026",
        "The element cites an element of a linked file that could not be read (not there, outside the folders allowed, unreadable or not SACM 2.3), so it is drawn neutral.",
    ),
    (
        "AF-VIEW-027",
        "The element cites an id the linked file it names does not hold, so it is drawn neutral.",
    ),
    (
        "AF-VIEW-028",
        "The element is a GSN Metamodel Context, which SACM 2.3 has no class for (the standards cannot decide between a Claim and an ArtifactReference), so it is kept as read and drawn neutral, with its text. A GSN Metamodel file is open read-only.",
    ),
    (
        "AF-VIEW-029",
        "The element is a GSN Metamodel Choice, which SACM 2.3 has no class for, so it is kept as read and drawn neutral, with its text, not as the choice Assurance Forge writes. A GSN Metamodel file is open read-only.",
    ),
    (
        "AF-VIEW-030",
        "The element is a GSN Metamodel AwayContext, whose SACM 2.3 class the published metamodels disagree on, so it is kept as read and drawn neutral, with its text. A GSN Metamodel file is open read-only.",
    ),
    (
        "AF-VIEW-031",
        "The element carries the undeveloped tag (assuranceForge.gsn.undeveloped), but the tag is not drawn: the element is not a strategy (a goal's undeveloped mark is its declaration, needsSupport), or the tag's value is not true. The tag is kept as the file has it.",
    ),
    // libSACM's, as the interface words them; the template says which form.
    (
        "SACM-ABS-001",
        "An element is abstract where SACM 2.3 does not allow it, or the other way round.",
    ),
    (
        "SACM-CITE-001",
        "An element cites another but is not marked as a citation.",
    ),
    (
        "SACM-CITE-002",
        "An assertion is declared as cited but does not cite an assertion.",
    ),
    (
        "SACM-EXPR-001",
        "A text has both an expression and a content, and SACM 2.3 says it has one or the other.",
    ),
    ("SACM-ID-001", "An id is used for more than one element."),
    ("SACM-ID-002", "An id is not a valid XML name."),
    ("SACM-ID-003", "Elements share a gid, which must be unique."),
    (
        "SACM-ID-004",
        "An id has white space around it, which is read and saved without it.",
    ),
    (
        "SACM-MULT-001",
        "An element has more or fewer of something than SACM 2.3 allows.",
    ),
    (
        "SACM-PKG-001",
        "A package holds an element SACM 2.3 does not allow in it.",
    ),
    (
        "SACM-PKG-002",
        "An interface is not inside the package it implements.",
    ),
    ("SACM-REF-001", "A reference names no element of the file."),
    (
        "SACM-REF-002",
        "A reference names an element of the wrong kind.",
    ),
    (
        "SACM-REF-003",
        "A reference names content the file keeps but this version does not read, so it is not checked.",
    ),
    (
        "SACM-SEC-001",
        "The file has a DOCTYPE, which is refused before anything is read.",
    ),
    (
        "SACM-SEC-002",
        "The file is larger or deeper than this version can hold.",
    ),
    (
        "SACM-SEC-003",
        "The file passes a limit of what this version reads: its size, depth, elements, namespaces, attributes, or what reading it reports.",
    ),
    (
        "SACM-SEC-004",
        "libSACM's check of the case stopped at its limit on what it lists, so the case has more findings than are listed: fix those listed and look again.",
    ),
    (
        "SACM-XMI-001",
        "The file does not start with a SACM 2.3 package.",
    ),
    ("SACM-XMI-002", "The file is not in the SACM 2.3 namespace."),
    (
        "SACM-XMI-003",
        "The file has content SACM 2.3 does not allow where it stands.",
    ),
    (
        "SACM-XMI-004",
        "An element has no id: it is given one, which a save writes.",
    ),
    (
        "SACM-XMI-005",
        "An element has no type where SACM needs one.",
    ),
    (
        "SACM-XMI-008",
        "The file is in the namespace of another SACM revision; this version reads SACM 2.3.",
    ),
    (
        "SACM-XMI-010",
        "An element is typed with xsi:type, which SACM 2.3's XMI does not allow; it is read as xmi:type.",
    ),
    (
        "SACM-XMI-011",
        "An XMI version attribute in the file is ignored: the XMI namespace says the version, and a save does not write it.",
    ),
    (
        "SACM-XMI-012",
        "The file uses a shape of the C++ application, which a strict read refuses.",
    ),
    (
        "SACM-XMI-013",
        "A name in the file is spelled as another form of the SACM specification spells it; it is read with the model's name, or kept as it was read.",
    ),
    (
        "SACM-XMI-015",
        "An XMI element is not in the XMI namespace.",
    ),
    (
        "SACM-XMI-017",
        "The file names reference targets by EMF fragment paths, which XMI does not define; each that names an element of the file is read as that element's id.",
    ),
    (
        "SACM-ENUM-001",
        "A property holds a value that is not one of its literals; it is kept as it was read, which a tolerant save writes back and a strict save refuses.",
    ),
    ("SACM-XML-001", "The file is not well-formed XML."),
    (
        "SACM-XML-002",
        "The file is in an encoding this version does not read; it reads UTF-8.",
    ),
];

/// What `code` means, in English, if an agent can meet it.
pub fn meaning(code: &str) -> Option<&'static str> {
    MEANINGS
        .iter()
        .find(|(known, _)| *known == code)
        .map(|(_, meaning)| *meaning)
}

/// The fields of a packet reference, each named as `packet.` and it when an
/// agent leaves it out (#1849).
pub const PACKET_REF_FIELDS: [&str; 5] = ["digest", "node", "sccg_version", "state", "history"];

/// What `packet` takes, said when what was given is not it.
const PACKET_REFERENCE: &str = " Where the tool takes packet, it is the text of packet_ref in the answer of review_packet, copied whole and unchanged: do not write it anew or leave a field out. If that is what you gave, or you no longer have it, ask review_packet again and give the new one.";

/// What a refusal means: its code's meaning, then the meaning of each of
/// its arguments that is itself a code, such as the core's reason after
/// AF-MCP-003's path. After a packet reference that is not as it was given,
/// what it is (#1849): an agent that wrote it anew, a field left out, sent
/// the same again and lost what it had found.
pub fn refusal_meaning(refusal: &Refusal) -> Option<String> {
    let mut said = meaning(&refusal.code)?.to_owned();
    if refusal.code == codes::ARGUMENT
        && let Some(argument) = refusal.arguments.first()
    {
        // The fields alone: another name is one the agent made up.
        let field = argument
            .strip_prefix("packet.")
            .filter(|field| PACKET_REF_FIELDS.contains(field));
        if let Some(field) = field {
            said.push_str(&format!(" The reference has no {field}."));
        }
        if field.is_some() || argument == "packet" {
            said.push_str(PACKET_REFERENCE);
        }
    }
    for argument in &refusal.arguments {
        if let Some(inner) = meaning(argument) {
            said.push_str(&format!(" {argument}: {inner}"));
        }
    }
    Some(said)
}

/// Adds a `meaning` beside each `code` in `answer` that has one: a
/// problem's, or a package's reason in a packet. A case's own text is in
/// strings, never in an object with a `code`, so none of it is touched.
pub fn explain(answer: &mut Value) {
    explain_with(answer, &|_| None);
}

/// As [`explain`], with the English pattern of a problem's libSACM
/// `template` (such as `SACM-MULT-001/too-many`) after its code's meaning:
/// libSACM's codes are general, and the template says which form it is.
/// Its placeholders are the problem's arguments, by name. `template` gives
/// the pattern of a template id, from libSACM's catalogue.
pub fn explain_with(answer: &mut Value, template: &dyn Fn(&str) -> Option<String>) {
    match answer {
        Value::Object(object) => {
            let code = object.get("code").and_then(Value::as_str).and_then(meaning);
            let pattern = object
                .get("template")
                .and_then(Value::as_str)
                .and_then(template);
            let said = match (code, pattern) {
                (Some(code), Some(pattern)) => {
                    Some(format!("{code} In libSACM's words: {pattern}"))
                }
                (Some(code), None) => Some(code.to_owned()),
                (None, Some(pattern)) => Some(pattern),
                (None, None) => None,
            };
            if let Some(said) = said {
                object
                    .entry("meaning")
                    .or_insert_with(|| Value::String(said));
            }
            for value in object.values_mut() {
                explain_with(value, template);
            }
        }
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| explain_with(value, template)),
        _ => {}
    }
}
