// Generated from crates/af-api/src/contract.rs and contract/ by its tests; do not edit.
// To regenerate: AF_UPDATE_BINDINGS=1 cargo test -p af-api --test bindings

export type OpenResult = { "result": "opened", revision: number, 
/**
 * Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
 * Metamodel file (GF-1, GM4), whose edits and Save are refused.
 * Null for a file that can be edited.
 */
readOnly: string | null, nodes: number, edges: number, 
/**
 * The view's codes and the elements it did not place.
 */
viewCodes: number, 
/**
 * What the file says of itself when it is a pattern, every root an
 * abstract `AssuranceCasePackage` (TP2, R24): it opens in the
 * pattern editor (TP19). Null for a case. Boxed: its description
 * makes it much larger than a refusal.
 */
pattern: PatternFile | null, } | { "result": "refused" } & Refusal;

export type LinkedFile = { 
/**
 * The `href`'s document part as written, such as `steering.sacm`: a URI
 * relative to the case's folder.
 */
document: string, 
/**
 * How many citations of the case name it.
 */
citations: number, state: LinkedState, 
/**
 * When it is `failed`, why: an `AF-LINKED-*` code.
 */
code: string | null, 
/**
 * For [`LINKED_NOT_SACM`], the reader's code (`SACM-*`).
 */
cause: string | null, 
/**
 * Where the desktop reads it: the path the document part names from
 * the case's folder, which the user sees before choosing to read it.
 * Only the desktop fills it, for a case with a folder.
 */
path: string | null, 
/**
 * Read, and its bytes differ from those the review report opened or
 * the recovery copy restored recorded (module files plan SF6).
 */
changed: boolean, };

export type LinkedState = "unread" | "read" | "failed";

export type LinkResult = { "result": "read", document: string, elements: number, } | { "result": "refused", code: string, cause: string | null, };

export type OpenPhase = "AF-OPEN-001" | "AF-OPEN-002" | "AF-OPEN-003";

export type PatternFile = { name: string | null, identifier: string | null, version: string | null, alias: string | null, intent: string | null, motivation: string | null, participants: string | null, collaboration: string | null, applicability: string | null, consequences: string | null, implementation: string | null, examples: string | null, knownUses: string | null, relatedPatterns: string | null, 
/**
 * The `lang` of the pattern's name (LG6); null when it has none.
 */
nameLanguage: string | null, 
/**
 * Each topic held in languages, in GSN's order, with its values in
 * each (LG2): the intent and the topics held as tagged values, those
 * the file holds. The name, the identifier and the version are not
 * among them.
 */
topicTexts: Array<PatternTopicTexts>, 
/**
 * Its parameters (T3; TP5, R34): each token its texts use, in the
 * order first used, declared or not, then each parameter no text uses.
 */
parameters: Array<PatternParameter>, };

export type PatternParameter = { 
/**
 * The token, braces and all, such as `{command}`.
 */
token: string, 
/**
 * The SACM id of the abstract term that declares it, which the
 * glossary's commands edit (W41, W43); null when none does
 * (AF-GSN-027): `Core::declare_parameter` declares it (W79).
 */
term: string | null, 
/**
 * What it means: the term's definition in the interface language; null
 * when it has none, or is not declared.
 */
definition: string | null, 
/**
 * The definition in each language (LG2); empty when none.
 */
definitionTexts: LangText, 
/**
 * The SACM ids of the nodes whose names, statements or labels use it,
 * of the ACPs' descriptions (R17) and, by their relationships, of the
 * lines whose descriptions do, in the diagram's order; empty for a parameter no text uses
 * (AF-GSN-028).
 */
nodes: Array<string>, 
/**
 * Why what its row offers cannot be made: declaring one not declared
 * (`AF-EDIT-093`), removing one no text uses (`AF-TERM-009`,
 * `AF-TERM-012`). Null when it can, and for one declared and used,
 * which offers neither.
 */
refusal: string | null, };

export type PatternTopic = "name" | "identifier" | "version" | "alias" | "intent" | "motivation" | "participants" | "collaboration" | "applicability" | "consequences" | "implementation" | "examples" | "knownUses" | "relatedPatterns";

export type PatternForm = { name: string | null, identifier: string, version: string, intent: string | null, applicability: string | null, consequences: string | null, 
/**
 * The `lang` of the name, the intent, the applicability and the
 * consequences, which the dialog's text takes (WCAG 3.1.2, #1190).
 * Null for one in no language.
 */
nameLanguage: string | null, intentLanguage: string | null, applicabilityLanguage: string | null, consequencesLanguage: string | null, 
/**
 * The SACM id, in the pattern, of its top Goal.
 */
top: string, 
/**
 * The top Goal's statement, its tokens as written.
 */
topStatement: string | null, 
/**
 * The `lang` of its statement (#1190).
 */
topStatementLanguage: string | null, 
/**
 * The parameters asked once: those no solid ball holds every use of.
 */
parameters: Array<FormParameter>, 
/**
 * The balls, in the pattern's order from its top.
 */
balls: Array<FormBall>, 
/**
 * The choices, in the pattern's order from its top (T9).
 */
choices: Array<FormChoice>, };

export type FormParameter = { token: string, definition: string | null, 
/**
 * The `lang` of its definition (#1190). Null for one in no language.
 */
definitionLanguage: string | null, };

export type FormBall = { 
/**
 * The SACM id, in the pattern, of the element the ball is on.
 */
element: string, 
/**
 * Its GSN identifier in the pattern.
 */
identifier: string, kind: MultiplicityKind, 
/**
 * The element's statement, its tokens as written.
 */
statement: string | null, 
/**
 * The `lang` of its statement (#1190). Null for one in no language.
 */
statementLanguage: string | null, 
/**
 * A solid ball's label: what the count of its instances is to
 * satisfy, which the user reads and the tool does not check.
 */
label: string | null, 
/**
 * The `lang` of its label (#1190). Null for one in no language.
 */
labelLanguage: string | null, 
/**
 * For a solid ball, the parameters that vary per instance, its list's
 * columns; empty for a hollow ball.
 */
parameters: Array<FormParameter>, 
/**
 * The element of the innermost other ball whose branch holds this one
 * (T7), or of the choice one of whose alternatives' branches holds it,
 * `alternative` naming that alternative (T9): it is asked once per
 * instance of each solid ball around it, and only where each hollow
 * ball around it is included and each alternative around it chosen.
 * Null for a ball nothing holds.
 */
within: string | null, 
/**
 * When `within` is a choice: the SACM id of the alternative whose
 * branch holds it.
 */
alternative: string | null, 
/**
 * A ball on the line into a choice (G5-Q1): the GSN identifier of the
 * Goal above the choice, which names it as it names the choice; the
 * ball's `identifier` is then empty and its `statement` the choice's
 * label. Null for a ball on any other line.
 */
choice: string | null, };

export type FormChoice = { 
/**
 * The SACM id, in the pattern, of the choice.
 */
element: string, 
/**
 * The GSN identifier of the Goal above it, which names it.
 */
goal: string, 
/**
 * Its label, as written.
 */
label: string | null, 
/**
 * The `lang` of its label (#1190). Null for one in no language.
 */
labelLanguage: string | null, 
/**
 * How many alternatives to choose: `m` of a label "m of n"; null for
 * any other label or none, one at least.
 */
bound: number | null, 
/**
 * Its alternatives, in the pattern's order.
 */
alternatives: Array<FormAlternative>, 
/**
 * As a ball's `within` and `alternative`.
 */
within: string | null, alternative: string | null, };

export type FormAlternative = { 
/**
 * The SACM id, in the pattern, of the Goal.
 */
element: string, 
/**
 * Its GSN identifier in the pattern.
 */
identifier: string, 
/**
 * Its statement, its tokens as written.
 */
statement: string | null, 
/**
 * The `lang` of its statement (#1190). Null for one in no language.
 */
statementLanguage: string | null, };

export type PatternFormResult = { "kind": "form", form: PatternForm, } | { "kind": "refused", code: string, 
/**
 * With `AF-EDIT-145`, the line of the pattern it is refused for, by
 * the nodes it joins, as "G1 – S1, G2".
 */
line?: string, };

export type InstantiateFormResult = { "kind": "form", 
/**
 * The SACM id of the Goal the branch hangs from: the dialog's Goal.
 */
goal: string, form: PatternForm, } | { "kind": "refused", code: string, 
/**
 * As `PatternFormResult`'s.
 */
line?: string, };

export type PatternSummary = { name: string | null, identifier: string | null, version: string | null, 
/**
 * What it is for, when it can be used and what it leaves open, each in
 * the interface language, as a statement is.
 */
intent: string | null, applicability: string | null, consequences: string | null, 
/**
 * The `lang` of each, which the Patterns panel's text takes (WCAG
 * 3.1.2, #1190). Null for one in no language.
 */
nameLanguage: string | null, intentLanguage: string | null, applicabilityLanguage: string | null, consequencesLanguage: string | null, 
/**
 * Its problem list as it would be opened, with no review.
 */
problems: Array<Problem>, counts: DiagnosticCounts, 
/**
 * Why Use pattern… refuses it: `AF-EDIT-095` to `AF-EDIT-100`, or
 * `AF-EDIT-145`; null
 * when it can be used.
 */
unusable: string | null, 
/**
 * A digest of its content as a copy compares it (TP14), ids aside:
 * `sha256:` and the hex of its SHA-256.
 */
content: string, };

export type PatternSummaryResult = { "kind": "summary", summary: PatternSummary, } | { "kind": "refused", code: string, };

export type LibraryPattern = { 
/**
 * `shipped` (with the application), `picked` (the browser's files),
 * or `folder1`, `folder2`… (the desktop's folders, in the order the
 * Patterns tab lists them).
 */
source: string, 
/**
 * The file's name, with no folder.
 */
name: string, 
/**
 * The file's whole text, as the page read it.
 */
text: string, };

export type PatternPreview = { "kind": "preview", diagram: Diagram, 
/**
 * The SACM ids of the nodes the use adds.
 */
added: Array<string>, 
/**
 * The SACM ids of the relationships of the lines the use adds,
 * marked as a proposal's are (PP4).
 */
addedLines: Array<string>, 
/**
 * The SACM id of the Goal whose statement the use changes, when it
 * takes the pattern's (TP10).
 */
changed: Array<string>, } | { "kind": "refused", code: string, };

export type PatternUseAsk = { 
/**
 * The SACM id of the Goal the use is made on; null for a new
 * top-level Goal in the package shown.
 */
goal: string | null, 
/**
 * The value of each parameter asked once.
 */
values: Array<PatternValue>, 
/**
 * The answer for each ball, by the element it is on.
 */
balls: Array<PatternBall>, 
/**
 * The answer for each choice (T9); empty for a pattern with none.
 */
choices: Array<PatternChoice>, 
/**
 * Whether the Goal takes the pattern's top statement, its tokens
 * replaced; it keeps its own otherwise.
 */
takeStatement: boolean, 
/**
 * Instantiate… (pattern templates plan, T10; TP17): the pattern is the
 * branch drawn under `goal` in the case, as `Core::instantiate_form`
 * read it, which the use moves into a pattern package of its own and
 * uses there. The pattern's text is then empty, and `takeStatement`
 * is not read: the Goal keeps its statement.
 */
instantiate: boolean, };

export type PatternValue = { token: string, value: string, };

export type PatternBall = { "ball": "many", element: string, within: Array<number>, instances: Array<Array<PatternValue>>, } | { "ball": "optional", element: string, within: Array<number>, included: boolean, };

export type PatternChoice = { element: string, within: Array<number>, chosen: Array<string>, };

export type OpenedFile = { name: string, result: OpenResult, };

export type Guidelines = { sccgVersion: string, schemaVersion: string, 
/**
 * The attribution (SG9): the catalogue's title, copyright and licence.
 */
title: string, copyright: string, licence: GuidelineLicence, categories: Array<GuidelineCategory>, 
/**
 * The published guidelines, in the catalogue's order.
 */
guidelines: Array<Guideline>, 
/**
 * The guidelines no longer published, each with what replaced it.
 */
retired: Array<RetiredGuideline>, 
/**
 * The review profiles, each with the element role it is for.
 */
profiles: Array<GuidelineProfile>, 
/**
 * The deterministic pre-checks, each with what its result means (SG6).
 */
prechecks: Array<GuidelinePrecheck>, 
/**
 * The data packages of a review packet, by which a guideline that could
 * not be judged names what stopped it.
 */
packages: Array<GuidelinePackage>, };

export type ElementSccg = { role: string, profile: string | null, };

export type GuidelineLicence = { id: string, name: string, url: string, };

export type GuidelineCategory = { 
/**
 * Such as `CL`.
 */
id: string, title: string, };

export type Guideline = { 
/**
 * Such as `CL.1`.
 */
id: string, category: string, title: string, statement: string, shortRule: string, rationale: string, reviewPrompts: Array<string>, examples: GuidelineExamples, references: Array<GuidelineReference>, 
/**
 * The shape of each repair it suggests, offered, never applied.
 */
repairs: Array<GuidelineRepair>, 
/**
 * The guidelines it is told apart from, and how.
 */
distinguishFrom: Array<GuidelineDistinction>, 
/**
 * The element roles whose profiles hold it.
 */
roles: Array<string>, };

export type GuidelineExamples = { bad: string, good: string, problem: string, };

export type GuidelineReference = { 
/**
 * The source's id, and its name as the catalogue gives it.
 */
source: string, name: string, clauses: Array<string>, };

export type GuidelineRepair = { 
/**
 * Such as `add_element` or `reword_element`.
 */
action: string, statement: string, elementRole: string | null, attachTo: string | null, };

export type GuidelineDistinction = { id: string, note: string, };

export type RetiredGuideline = { id: string, title: string, replacedBy: Array<string>, retiredIn: string, note: string, };

export type GuidelineProfile = { id: string, displayName: string, description: string, 
/**
 * The SCCG element roles it is for, such as `claim`.
 */
roles: Array<string>, guidelineIds: Array<string>, passes: Array<GuidelinePass>, };

export type GuidelinePass = { id: string, displayName: string, question: string, guidelineIds: Array<string>, };

export type GuidelinePrecheck = { id: string, displayName: string, guidelineIds: Array<string>, interpretation: string, };

export type GuidelinePackage = { id: string, displayName: string, };

export type DiagnosticCounts = { errors: number, warnings: number, infos: number, };

export type Refusal = { 
/**
 * Such as `SACM-XML-001`.
 */
code: string, 
/**
 * Such as `SACM-XML-001/malformed`.
 */
template: string, arguments: Array<MessageArgument>, 
/**
 * 1-based, where the refusal points.
 */
line: number | null, column: number | null, };

export type MessageArgument = { name: string, value: ArgumentValue, 
/**
 * For a text that quotes a case's text, its `lang`, which the words
 * give it (WCAG 3.1.2, #1190): null for a text with no language, which
 * is read and marked as English (#1307); `""` for a term's text, which
 * is in no language (LG7). Absent for the interface's words, an
 * identifier or a count.
 */
language?: string | null, };

export type ArgumentValue = { "type": "text", "value": string } | { "type": "count", "value": number };

export type DiagramAt = { 
/**
 * The document's revision.
 */
revision: number, 
/**
 * Which layout of it: it changes when the language or the text sizes
 * do, or another package is shown, which change the diagram but not the
 * document.
 */
layout: number, 
/**
 * The SACM id of the argument package the diagram is of, or null for
 * the whole case.
 */
package: string | null, 
/**
 * The diagram is the architecture view (contracts plan CA9) of
 * `package`, a module that holds modules, or of the whole case when
 * `package` is null; not an argument view. Nothing is edited in it
 * (CA13).
 */
architecture: boolean, diagram: Diagram, };

export type ElementDetails = { 
/**
 * The SACM id.
 */
id: string, kind: NodeKind, undeveloped: boolean, 
/**
 * Why the undeveloped mark cannot be changed to what it is not
 * (`AF-EDIT-021`: not a Goal; `AF-EDIT-022`: the Goal is supported;
 * `AF-EDIT-067`: an away goal, which shows the cited goal's mark), or
 * null when it can.
 */
undevelopedRefusal: string | null, 
/**
 * The uninstantiated decorator: the element is abstract (R13).
 */
uninstantiated: boolean, 
/**
 * Why the uninstantiated mark cannot be changed to what it is not
 * (`AF-EDIT-002`: a neutral node; `AF-EDIT-050`, `AF-EDIT-051`:
 * clearing it would leave an implementation constraint, or the
 * abstract form of another element, on a concrete element;
 * `AF-EDIT-052`: the element is an instance of a pattern element), or
 * null when it can (W54).
 */
uninstantiatedRefusal: string | null, 
/**
 * The ball on the line into it (R18), or null: what its line's menu
 * sets (W55).
 */
multiplicity: MultiplicityKind | null, 
/**
 * A solid ball's label as drawn, in the interface language, or null:
 * what `MultiplicityLabel` sets (W56).
 */
multiplicityLabel: string | null, 
/**
 * Why a label cannot be given here, or null when it can (W56):
 * `AF-EDIT-069` in a case, which only removes one (W65; pattern
 * templates plan, TP20), `AF-EDIT-057` with no solid ball.
 */
multiplicityLabelRefusal: string | null, 
/**
 * Why no choice can be added below it over its support lines, or null
 * when one can (W83; pattern plan G5): `AF-EDIT-069` in a case,
 * `AF-EDIT-110` with fewer than two, `AF-EDIT-111` over a line that
 * is not support by inference to a Goal, `AF-EDIT-112` with a Strategy
 * on the line (G5-Q2), `AF-EDIT-114` for a choice, `AF-EDIT-021` for
 * a node that is not a Goal.
 */
choiceRefusal: string | null, 
/**
 * For a choice (R37): why it cannot be removed, or null when it can
 * (W85). Null for any other node.
 */
choiceRemovalRefusal: string | null, 
/**
 * For a choice: the `upperBound` its label says, "m of n" being m
 * (W84; PT10 b), or null for a label that says none. Null for any
 * other node.
 */
choiceBound: number | null, 
/**
 * For a choice: why its label cannot be given, or null when it can:
 * `AF-EDIT-069` in a case, which only removes one (W65). Null for any
 * other node.
 */
choiceLabelRefusal: string | null, 
/**
 * Its participant text in a pattern (GSN v3 §1:3.4.6; R33), in the
 * interface language, or null: what `Participant` sets (W78).
 */
participant: string | null, 
/**
 * What it is an instance of (pattern templates plan, T5; R36): the
 * pattern package whose element its `abstractForm` names (W81); null
 * for any element that is no instance of one.
 */
instance: ElementInstance | null, 
/**
 * Why its participant text cannot be set, or null when it can (W78):
 * `AF-EDIT-090` in a case, which is not a pattern file; `AF-EDIT-011`
 * for an ACP's description, which is no node; `AF-EDIT-114` for a
 * choice, which takes its label alone (W84).
 */
participantRefusal: string | null, 
/**
 * Why nothing of it is edited: `AF-EDIT-103`, a node of a pattern's
 * copy in the case (TP14), shown read only, whose every other refusal
 * is that code too and which is not reviewed (`sccg` null). Null for
 * any other node. An edit sent for it anyway is refused as naming no
 * node of the case (`AF-EDIT-011`): the case's view does not draw it.
 */
editRefusal: string | null, 
/**
 * A `SupportedBy` line leaves the node: with `undeveloped`, the mark
 * is out of date.
 */
supported: boolean, identifier: string, 
/**
 * Its own name: null for a term context that has none, which is drawn
 * with its term's (T4).
 */
name: string | null, 
/**
 * Its own statement: null for a term context that has none, which is
 * drawn with its term's definition (T4).
 */
statement: string | null, 
/**
 * The `lang` of its name, or of the cited element's for an away
 * element: the language the name's choice starts on (LG6). Null when
 * it has none, or no name.
 */
nameLanguage: string | null, 
/**
 * Its statement in each language it is held in (LG2), or the cited
 * element's for an away element: a choice's label too. Empty for a term
 * context with none of its own (`term` has the definition's).
 */
statementTexts: LangText, 
/**
 * Its further descriptions, those after the first (#1364), in the
 * file's order, each in every language it holds (LG2): the first of
 * them is the description at place 1 of `setDescriptionText`. Shown in
 * Element Properties, never drawn (T3). An away element's are the
 * cited element's (W62). Empty when it has none.
 */
furtherDescriptions: Array<LangText>, 
/**
 * What names each of `further_descriptions`, in the same order,
 * whatever its place: the description's SACM id (review of #1376).
 * `Core::set_description_text` and `Core::remove_description` take
 * it, and an add answers with it (`created`). Element Properties keys
 * its fields by it, so what is typed in one is never written into
 * another that an edit or an undo has moved into its place. Not the
 * case's text, and never shown.
 */
furtherDescriptionKeys: Array<string>, 
/**
 * Why its further descriptions cannot be added, edited or removed, or
 * null when they can (W97 to W99): `AF-EDIT-114` for a choice, whose
 * one text is its label; `AF-EDIT-067` for an away element, whose
 * texts are the cited element's; as `edit_refusal` says for a node of
 * a pattern's copy. A read-only file refuses every edit as well.
 */
descriptionsRefusal: string | null, 
/**
 * Its participant text in each language (W78, LG2). Empty when none.
 */
participantTexts: LangText, 
/**
 * A solid ball's label in each language (W56, LG2). Empty when none.
 */
multiplicityLabelTexts: LangText, 
/**
 * The view's codes about this element.
 */
codes: Array<ViewCode>, 
/**
 * The SACM id of the argument package it is held in, or null.
 */
package: string | null, 
/**
 * A confidence Claim an ACP shows as its description (R17): it is not
 * drawn as a node, and its text is the ACP's.
 */
acpDescription: boolean, 
/**
 * The labels of the ACPs whose confidence argument it is part of, such
 * as `ACP1` or `ACP2[Confidence]`: the Claim an ACP names, or a node
 * under it (A11 of the ACP plan, derived). Empty for a node of the risk
 * argument only, and for an ACP's description, which is text.
 */
confidenceFor: Array<string>, 
/**
 * A term context (T4): the term it names, and the texts it is drawn
 * with while it has none of its own; null for any other node.
 */
term: ElementTerm | null, 
/**
 * Why no term can be added as its context (W44): `AF-EDIT-001`, a leaf;
 * `AF-EDIT-002`, a node whose GSN type is not known; `AF-EDIT-005`, no
 * argument package to hold it. Null when one can.
 */
termContextRefusal: string | null, 
/**
 * Its term contexts (T4), in the order of its lines.
 */
termContexts: Array<TermContextOf>, 
/**
 * Its SCCG element role and the review profile it chooses (milestone
 * 3, step 5; SG3, SG5); null for a node with no role, for a
 * confidence Claim shown as an ACP's description, and for a node of a
 * pattern's copy, which is read only (TP14).
 */
sccg: ElementSccg | null, 
/**
 * An away goal, assumption, justification, solution or context (R19,
 * R25): the element it repeats and the module it names. Its identifier, name, statement and
 * undeveloped mark are that element's, changed there (W62,
 * `AF-EDIT-067`). Null for any other node.
 */
away: ElementAway | null, 
/**
 * It challenges something: a challenge line leaves it (E5; GSN v3
 * §1:6.2), which makes a Goal a counter goal and a Solution counter
 * evidence (#2018).
 */
counter: boolean, 
/**
 * A module or contract reference (R27, R28): what it names. Its
 * identifier is that module's or contract's (MX5), changed there
 * (`AF-EDIT-075`); its name and statement are its own. Null for any
 * other node.
 */
reference: ElementReference | null, 
/**
 * The to-be-supported-by-contract decorator (R29; modular plan MX18):
 * a Goal whose support is to come from another module by a contract
 * not yet named. Never with `undeveloped`, which it excludes; set and
 * cleared from the node's menu (W70).
 */
supportedByContract: boolean, 
/**
 * Why the to-be-supported-by-contract mark cannot be changed to what
 * it is not (W70): `AF-EDIT-078`, not a Goal, or a counter goal;
 * `AF-EDIT-067`, an away goal, which shows the cited goal's mark;
 * `AF-EDIT-077`, the Goal is supported (GSN v3 §1:4.3.2). Null when it
 * can.
 */
supportedByContractRefusal: string | null, 
/**
 * The public decorator (R26): an interface of its module publishes it.
 */
public: boolean, 
/**
 * Why the public mark cannot be changed to what it is not (W67):
 * `AF-EDIT-002`, a neutral node; when setting it, `AF-EDIT-070`, not
 * an element an away element may repeat, `AF-EDIT-005`, in no argument
 * package, `AF-EDIT-071`, several interfaces implement its module;
 * when clearing it, `AF-EDIT-072`, away elements cite it through its
 * interface (`publicCitedBy` names them), `AF-EDIT-015`, something
 * else names a citation clearing would remove. Null when it can.
 */
publicRefusal: string | null, 
/**
 * With `AF-EDIT-072`, the away elements that cite it through the
 * interface citations clearing it would remove (MX16, MX13); empty
 * otherwise.
 */
publicCitedBy: Array<RemovalCiter>, 
/**
 * When making it public gives its module its first interface (W67;
 * MX16, decided by the user on 6 December 2026): the module then
 * publishes only its public elements, and these away elements, which
 * cite another of its elements, then cite what it does not publish
 * (AF-GSN-016). Asked before it is made. Null otherwise.
 */
publicNarrowing: PublicNarrowing | null, 
/**
 * When clearing its mark removes the interface the editor made, left
 * holding nothing, so the module shares everything again (W67, MX16):
 * the module identifier (MX5). Null otherwise.
 */
publicWidening: string | null, 
/**
 * Where its module is in a module of modules: the modules it may be
 * public in, its own first, then each around it (W107, GSN v3
 * §1:4.6.5). Empty for any other node, whose one module is what
 * `public` and the rest say.
 */
publicIn: Array<PublicModule>, };

export type ElementTerm = { 
/**
 * The SACM id of the `Term` or `Expression`.
 */
id: string, 
/**
 * What it is drawn with while it has no name of its own: the term's
 * name, or its value when it has none.
 */
name: string, 
/**
 * The `lang` of its name (LG6), which Element Properties' text takes
 * (#1190): null when the name has none, which is read as English
 * (#1307); empty when `name` is its value, which is in no language
 * (LG7).
 */
nameLanguage: string | null, 
/**
 * What it is drawn with while it has no statement of its own: the
 * term's definition in the interface language, or null.
 */
definition: string | null, 
/**
 * The term's definition in each language (LG2): a field of the term
 * context's statement in a language takes the definition in that
 * language, never another's.
 */
definitionTexts: LangText, };

export type TermContextOf = { 
/**
 * The SACM id of the term.
 */
term: string, 
/**
 * The SACM id of the context.
 */
context: string, 
/**
 * The context's GSN identifier (T1).
 */
identifier: string, };

export type RelationshipDetails = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * The SACM class, such as `AssertedInference`: the frontend words it.
 */
class: string, 
/**
 * How its edges are drawn.
 */
kind: EdgeKind, name: string | null, 
/**
 * SACM's target: the conclusion of support, what context is for, what a
 * challenge challenges.
 */
target: RelationshipEnd | null, 
/**
 * The further conclusions of a GSN Metamodel line left as read, in
 * GSN's direction, with more than one source (GF-1): each told as a
 * target beside `target`, as SACM would name it, though SACM's target
 * is one. Empty for any other relationship.
 */
otherTargets: Array<RelationshipEnd>, 
/**
 * SACM's sources: the premises, the context, what challenges.
 */
sources: Array<RelationshipEnd>, 
/**
 * The `reasoning`: the Strategy of an inference.
 */
reasoning: RelationshipEnd | null, 
/**
 * The view's codes about this relationship.
 */
codes: Array<ViewCode>, 
/**
 * Its declaration (SACM 2.3 §11.8): `asserted` when the file gives
 * none; null for a literal a later libSACM adds. Shown in its
 * properties only: GSN has no notation for it on a line (E6,
 * AF-VIEW-008; #940).
 */
declaration: Declaration | null, 
/**
 * For one declared `defeated`, the declaration the defeat replaced, as
 * DF1's tag records it; null otherwise, or when none is recorded.
 */
replaced: Declaration | null, 
/**
 * It is abstract: part of a pattern.
 */
isAbstract: boolean, 
/**
 * It is a citation of a relationship elsewhere (E9).
 */
cited: boolean, 
/**
 * Its description, in each language the file holds it in (W109), as a
 * node's `statement_texts`; no values when it has none. In its
 * properties only: GSN draws none.
 */
descriptionTexts: LangText, 
/**
 * Why its description cannot be written: `AF-EDIT-126` in a file open
 * read-only, `AF-EDIT-011` for a line of a pattern's copy; null when it
 * can be.
 */
descriptionRefusal: string | null, 
/**
 * Why its declaration cannot be cleared, set back to `asserted` (W89):
 * `AF-EDIT-116` for one declared `defeated`, `AF-EDIT-121` for one
 * declared `asCited` or a citation, `AF-EDIT-015` when it would hide
 * a held place, `AF-EDIT-011` for a line the case's diagram does not
 * draw, as one of a pattern's copy; null when it can be, or is
 * `asserted` already.
 */
clearRefusal: string | null, };

export type RelationshipEnd = { 
/**
 * The SACM id the relationship names.
 */
id: string, 
/**
 * The GSN identifier, when the end is a node of the diagram.
 */
identifier: string | null, 
/**
 * What the node is drawn as, when the end is a node of the diagram.
 */
node: NodeKind | null, 
/**
 * The end is a relationship the diagram draws: a challenge may point at
 * one.
 */
relationship: boolean, };

export type ModuleLine = { 
/**
 * The line's id in the diagram.
 */
id: string, from: ModuleLineEnd, to: ModuleLineEnd, 
/**
 * What runs from `from` to `to`.
 */
forward: ModuleRelation, 
/**
 * What runs from `to` back to `from`; null when nothing does.
 */
backward: ModuleRelation | null, };

export type ModuleLineEnd = { 
/**
 * The SACM id of the module or contract module.
 */
id: string, 
/**
 * Its identifier (MX5).
 */
identifier: string, 
/**
 * The identifiers of its interfaces the line goes through (CA11).
 */
interfaces: Array<string>, };

export type ModuleRelation = "supportedBy" | "inContextOf" | "composite";

export type Declaration = "asserted" | "needsSupport" | "assumed" | "axiomatic" | "defeated" | "asCited";

export type LineHolding = "assumed" | "axiomatic" | "needsSupport" | "asCited" | "abstract" | "cited" | "described" | "reasoning";

export type HiddenElement = { 
/**
 * Its SACM id.
 */
id: string, 
/**
 * What the diagram shows for it where it draws it: its identifier, or
 * its SACM id. For one it draws nowhere, its identifier; with none, its
 * name, and with neither, its SACM id.
 */
identifier: string, 
/**
 * What it is; null for what is no GSN element.
 */
kind: NodeKind | null, };

export type HeldLine = { 
/**
 * The SACM id of the relationship.
 */
relationship: string, holding: LineHolding, 
/**
 * The identifier of the node its lines leave: its Strategy, or the
 * node it supports or is context of. For a challenge refused for its
 * reasoning, the counter goal or counter evidence.
 */
from: string, 
/**
 * The identifiers of the nodes its lines go to, its premises or
 * context, in its order; for such a challenge, what it challenges: a
 * node, or a line by its ends, as `(G1 – G2)`.
 */
to: Array<string>, 
/**
 * With `reasoning`, the element it names; null otherwise.
 */
hidden: HiddenElement | null, };

export type ViewCode = { 
/**
 * Such as `AF-VIEW-003`.
 */
code: string, 
/**
 * The id an end or reasoning names, for `AF-VIEW-009`.
 */
end: string | null, };

export type NodeKind = "goal" | "strategy" | "solution" | "context" | "assumption" | "justification" | "moduleReference" | "contractReference" | "choice" | "neutral" | "module" | "contract";

export type Found = { 
/**
 * The document's revision, and the review's.
 */
revision: number, reviewRevision: number, 
/**
 * More was typed than a search may have, and nothing was looked for.
 */
tooLong: boolean, 
/**
 * How many characters it may have.
 */
longest: number, 
/**
 * The groups that hold something, the most certain first (FN3).
 */
groups: Array<FindGroup>, 
/**
 * The words typed that nothing looked through has, whatever the filters allow.
 */
nowhere: Array<string>, 
/**
 * How many there would be in each group without the filters: none with no
 * word typed.
 */
unfiltered: Array<FindGroupCount>, lists: FindLists, 
/**
 * The modules and elements the filters name that the case has no more, by
 * SACM id. Such a filter allows nothing.
 */
gone: Array<string>, 
/**
 * All that a diagram draws of what was found, however many the groups
 * hold, to mark it there (FN14).
 */
drawn: FindDrawn, 
/**
 * What was looked through, and how many of each: nothing when too much was
 * typed.
 */
looked: Array<FindLooked>, notSearched: Array<FindNotSearched>, };

export type FindFilters = { kinds: Array<FindKind>, states: Array<FindState>, 
/**
 * Modules, by SACM id: held in one, or in one within it.
 */
modules: Array<string>, 
/**
 * Languages, by a tag. The words are then looked for in texts of these,
 * and in what is in no language, such as an identifier.
 */
languages: Array<string>, 
/**
 * Elements, by SACM id: it stands below one, to the end of the argument,
 * through away elements into other modules.
 */
under: Array<string>, };

export type FindKind = NodeKind | FindItemKind;

export type FindItemKind = "term" | "caseModule" | "line" | "claimPoint" | "patternPackage" | "finding" | "proposal" | "problem";

export type FindProblems = { 
/**
 * The document's revision the list is of: of another, it is not looked
 * through.
 */
revision: number, problems: Array<FindProblem>, };

export type FindProblem = { 
/**
 * Its place in the problem list, which its result gives as its id.
 */
place: number, code: string, severity: ProblemSeverity, text: string, 
/**
 * The SACM ids of the elements it is about.
 */
elements: Array<string>, };

export type FindLooked = { what: FindThings, count: number, };

export type FindThings = "elements" | "terms" | "modules" | "lines" | "claimPoints" | "patterns" | "findings" | "proposals" | "problems";

export type FindStanding = "open" | "resolved" | "withdrawn" | "stale" | "accepted" | "rejected" | "defeated" | "error" | "warning" | "info";

export type FindPoint = { 
/**
 * The relationship it is on, whose ends are the hit's `on`.
 */
line: string, 
/**
 * Its claim is a text of its own, which no diagram draws.
 */
isDescription: boolean, };

export type FindState = "undeveloped" | "supportedByContract" | "uninstantiated" | "defeated";

export type FindLists = { 
/**
 * The kinds and states the case has.
 */
kinds: Array<FindKindOffered>, states: Array<FindStateOffered>, 
/**
 * Every module of the case, each after the one that holds it.
 */
modules: Array<FindModuleOffered>, 
/**
 * The languages of its texts, by their first tag. One alone is no choice.
 */
languages: Array<FindLanguageOffered>, 
/**
 * The element asked for, then those chosen that the case still has.
 */
under: Array<FindUnderOffered>, };

export type FindKindOffered = { kind: FindKind, count: number, };

export type FindStateOffered = { state: FindState, count: number, };

export type FindModuleOffered = { module: FindNode, 
/**
 * The SACM id of the module that holds it.
 */
holder: string | null, count: number, };

export type FindLanguageOffered = { language: string, count: number, };

export type FindUnderOffered = { element: FindNode, count: number, };

export type FindGroup = { kind: FindGroupKind, 
/**
 * How many there are, however many `hits` holds.
 */
count: number, 
/**
 * The first of them, as many as were asked for.
 */
hits: Array<FindHit>, };

export type FindGroupCount = { kind: FindGroupKind, count: number, };

export type FindGroupKind = "identifier" | "cites" | "allWords" | "someWords" | "similar" | "patterns" | "filtered";

export type FindThrough = { how: FindHow, typed: string, found: string, };

export type FindHow = "form" | "glossary" | "similar";

export type FindHit = { 
/**
 * What it is opened by, with its kind: a SACM id, the id of a finding or
 * a proposal, or a problem's place.
 */
id: string, kind: FindKind, 
/**
 * As the diagram of the whole case shows it; what it is called for a term,
 * a module or a pattern, and a problem's code.
 */
identifier: string, name: string | null, nameLanguage: string | null, 
/**
 * The module that holds it.
 */
module: FindNode | null, 
/**
 * The pattern that holds it, or that it is, by its package.
 */
pattern: FindNode | null, 
/**
 * The elements it is about, for what is no element: a line's ends.
 */
on: Array<FindNode>, 
/**
 * The glossary a term is in, by its name.
 */
within: string | null, 
/**
 * Of an assurance claim point, where it is.
 */
point: FindPoint | null, 
/**
 * How a finding, a proposal or a problem stands, or that the case has it
 * as defeated.
 */
standing: FindStanding | null, 
/**
 * What it stands under: what it supports, is in the context of or
 * challenges. The first few, and how many more there are.
 */
parents: Array<FindNode>, moreParents: number, 
/**
 * The text that shows best why it was found; `None` when it has none.
 */
excerpt: FindExcerpt | null, 
/**
 * Of `someWords`, the words it does not have, as typed; of `similar`,
 * those it has nothing like either.
 */
lacks: Array<string>, 
/**
 * What it has in place of words typed.
 */
through: Array<FindThrough>, 
/**
 * Of an element, the ways it is connected, in the order they are offered,
 * each with to how many (`Core::connections`).
 */
connected: Array<FindConnected>, };

export type FindConnected = { relation: FindRelation, count: number, };

export type FindRelation = "challengedBy" | "challenges" | "supports" | "supportedBy" | "context" | "inContextOf" | "cites" | "citedBy" | "sameDocument";

export type FindConnections = { relation: FindRelation, to: Array<FindConnection>, };

export type FindDrawn = { 
/**
 * With all that was looked for.
 */
whole: Array<string>, 
/**
 * With some of the words alone, or with one only spelled nearly so.
 */
part: Array<string>, };

export type FindConnection = { to: FindConnectedTo, 
/**
 * Of a challenge of a line, the end of the line that is not the
 * element's own, by its identifier.
 */
line: string | null, isDefeated: boolean, 
/**
 * The line between them is, by which it is then connected no longer.
 */
isLineDefeated: boolean, };

export type FindConnectedTo = { "type": "element", id: string, kind: FindKind, identifier: string, name: string | null, nameLanguage: string | null, 
/**
 * Of one with no name, what it states.
 */
statement: string | null, statementLanguage: string | null, module: FindNode | null, 
/**
 * The pattern package that holds it, by its SACM id.
 */
pattern: string | null, } | { "type": "module", id: string, identifier: string, } | { "type": "document", name: string | null, language: string | null, version: string | null, date: string | null, } | { "type": "location", address: string, };

export type FindNode = { 
/**
 * The SACM id.
 */
id: string, identifier: string, };

export type FindExcerpt = { field: FindField, 
/**
 * The text's `lang`, or `None` when it has none. A term's may be `""`,
 * one that says it has none.
 */
language: string | null, 
/**
 * Text was left out before it, and after it.
 */
startsLate: boolean, endsEarly: boolean, pieces: Array<FindPiece>, };

export type FindPiece = { text: string, 
/**
 * It is what was looked for.
 */
found: boolean, 
/**
 * What it is of a document cited, for the interface to say.
 */
part: FindPart | null, };

export type FindPart = "version" | "date";

export type FindField = "identifier" | "name" | "statement" | "description" | "cited" | "location";

export type FindNotSearched = "linkedContents" | "uncited" | "assessments" | "problems" | "notDrawn" | "theCase";

export type Overview = { 
/**
 * The document's revision, and the review's.
 */
revision: number, reviewRevision: number, 
/**
 * Of `counts`, the errors and warnings about no node drawn, which no
 * element and no module has.
 */
unplacedErrors: number, unplacedWarnings: number, 
/**
 * The whole case.
 */
counts: OverviewCounts, 
/**
 * The modules that hold a node drawn, in the order of their first.
 */
modules: Array<OverviewModule>, 
/**
 * Every node drawn, once, in the document's order.
 */
elements: Array<OverviewElement>, };

export type OverviewModule = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its module identifier (MX5).
 */
identifier: string, counts: OverviewCounts, };

export type OverviewPicture = { 
/**
 * The SACM id asked for, a module's or a node's.
 */
id: string, diagram: Diagram, };

export type OverviewCounts = { 
/**
 * The elements a review can check: `reviewed`, `partly` and `never`
 * together.
 */
elements: number, reviewed: number, partly: number, never: number, 
/**
 * Elements with a guideline that could not be judged, each once; `partly`
 * holds them (#1397, L6c).
 */
notJudged: number, 
/**
 * Elements changed since something was filed on them that still counts.
 */
changed: number, 
/**
 * Problems, without the review's findings.
 */
errors: number, warnings: number, 
/**
 * Open findings, challenges among them.
 */
findings: number, 
/**
 * Nodes that challenge something in the argument, unanswered.
 */
unanswered: number, 
/**
 * Elements left without support on purpose.
 */
gaps: number, 
/**
 * Elements with anything in `incomplete`, each once.
 */
incomplete: number, };

export type OverviewElement = { 
/**
 * The SACM id, as in the diagram and the outline.
 */
id: string, 
/**
 * The SACM id of the module that holds it; null when none does.
 */
module: string | null, 
/**
 * The problems whose first node drawn it is, so that each counts once.
 */
errors: number, warnings: number, findings: number, 
/**
 * It challenges something, and neither it nor its line is defeated or
 * challenged in turn.
 */
unanswered: boolean, gap: OverviewGap | null, incomplete: Array<OverviewIncomplete>, 
/**
 * Null for a node no review can check, as `OutlineRow::reviewable`.
 */
review: OverviewReview | null, 
/**
 * A guideline of its review could not be judged on the data given, so it
 * is at most partly reviewed (#1397, L6c).
 */
notJudged: boolean, 
/**
 * It changed since a mark, or a finding still open, was filed on it.
 */
changed: boolean, };

export type OverviewGap = "undeveloped" | "byContract";

export type OverviewIncomplete = "noSupport" | "uninstantiated" | "noText" | "noLocation";

export type OverviewReview = "never" | "partly" | "reviewed";

export type Outline = { 
/**
 * The document's revision.
 */
revision: number, rows: Array<OutlineRow>, 
/**
 * The ACPs' descriptions (R17), which have no row, in the order of
 * their lines: each is reviewed as a node is (V14).
 */
descriptions: Array<OutlineDescription>, };

export type OutlineDescription = { 
/**
 * Its SACM id.
 */
id: string, 
/**
 * Its GSN identifier, as `ACP1`.
 */
identifier: string, 
/**
 * The SACM ids of the nodes the lines it is on leave, each once: it is
 * reviewed with the branch of each.
 */
from: Array<string>, name: string | null, 
/**
 * What it says, in the interface language where it has it.
 */
statement: string | null, 
/**
 * The `lang` of `name`, as a row's.
 */
nameLanguage: string | null, 
/**
 * The `lang` of `statement`, as a row's.
 */
statementLanguage: string | null, };

export type OutlineRow = { 
/**
 * The SACM id, as in the diagram.
 */
id: string, 
/**
 * 1 for a root.
 */
level: number, kind: NodeKind, undeveloped: boolean, 
/**
 * The identifier as it is shown: `[Module]G1` where the whole case
 * shows another node of another module with the same identifier
 * (GSN v3 §2:9.6.4; modular plan MX22), else the identifier (T1).
 */
identifier: string, 
/**
 * The module identifier (MX5) `identifier` begins with, in brackets,
 * when it is shown as `[Module]G1` (MX22); `None` otherwise.
 */
module: string | null, name: string | null, statement: string | null, 
/**
 * The `lang` of `name` (LG6), which the Navigator's text takes (WCAG
 * 3.1.2): the cited element's for an away element. Null when it has
 * none, or no name.
 */
nameLanguage: string | null, 
/**
 * The `lang` of `statement`: of the value shown in the interface
 * language (LG5). Null when it has none, or no statement.
 */
statementLanguage: string | null, 
/**
 * The node again, under another of its parents than the one the
 * diagram places it by (SP8): a leaf, whose children are under the
 * node's own row. Every node has one row that is not a reference.
 */
reference: boolean, 
/**
 * GSN's defeated decorator is on the node (GSN v3 §1:6.2.4; challenges
 * plan DF3, DF7): its own defeat, or, for an away element, the cited
 * element's. The Navigator marks it (DF10).
 */
defeated: boolean, 
/**
 * The to-be-supported-by-contract decorator (R29), drawn instead of
 * the undeveloped one, which it excludes.
 */
supportedByContract: boolean, 
/**
 * The uninstantiated decorator (R13): the element is abstract.
 */
uninstantiated: boolean, 
/**
 * The public decorator (R26): an interface of its module cites it.
 */
public: boolean, 
/**
 * An away element (R19, R25): the module identifier its compartment
 * draws (MX5). Null for any other node.
 */
away: string | null, 
/**
 * A review can check it: SCCG has a role for it (SG3). Not an away
 * element, reviewed where it belongs, nor a reference to a module or
 * a contract, a choice, or a node GSN has no symbol for (#1490).
 */
reviewable: boolean, 
/**
 * The line that puts the row under the row above it, as the diagram
 * draws it: what the row is to its parent. Null for a root. A row
 * says it so that the Navigator, the diagram's text alternative,
 * tells context from support (WCAG 1.3.1, #1294).
 */
relation: OutlineRelation | null, 
/**
 * The line in `relation` is declared defeated (GSN v3 Table 1:6-2;
 * DF4): the diagram draws its cross on it. False for a root.
 */
lineDefeated: boolean, 
/**
 * The line in `relation`, as the diagram's edge names it: its
 * relationship and its two ends. The canvas selects it from the row
 * (Alt+Up, #1291); every line the diagram draws is one row's. Null for
 * a root.
 */
line: CseLine | null, };

export type OutlineRelation = "supports" | "inContextOf" | "challenges" | "challengesLine" | "neutral";

export type Package = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * 1 for a package at the top of the file.
 */
level: number, 
/**
 * The SACM class, such as `ArgumentPackage`: the frontend words it.
 */
kind: string, name: string | null, 
/**
 * The `lang` of its name (LG6), which the Case Explorer's text takes
 * (WCAG 3.1.2). Null when it has none, or no name.
 */
nameLanguage: string | null, 
/**
 * How many elements it holds directly, utility elements (descriptions,
 * notes, tagged values) aside.
 */
elements: number, 
/**
 * For an argument package or a contract module the view draws, why it
 * cannot be removed (W59, W73): `AF-EDIT-061` when it holds elements,
 * `AF-EDIT-062` when something outside it refers to it or into it,
 * `AF-EDIT-063` when it is all the file holds; null when it can be.
 * For a pattern package of the case, why it cannot be removed whole
 * (W82): `AF-EDIT-106` while an instance names one of its elements,
 * `AF-EDIT-062` when anything else outside it refers into it,
 * `AF-EDIT-108` when it holds a link to another file or content not
 * read, `AF-EDIT-089` when XMI metadata names it; null when it can be. Null
 * for every other package, which is not removed from the Case
 * Explorer.
 */
removalRefusal: string | null, 
/**
 * Whether its row opens a diagram (`show_package`): an argument
 * package with an argument view, which one that holds modules and no
 * argument has not (MX21 a), a contract module the view draws (R30),
 * or a pattern package of the case, whose row opens the pattern's
 * diagram, read only (TP14).
 */
opens: boolean, 
/**
 * Whether it has an architecture view (`show_architecture`; contracts
 * plan CA9): an argument package that holds modules, mixed or not
 * (MX21), or an assurance case package, whose view is the whole
 * case's.
 */
architecture: boolean, 
/**
 * Whether it is an argument package that holds argument packages: a
 * module of modules (MX21 a). New Module… on its row adds one inside
 * it.
 */
holdsModules: boolean, 
/**
 * Whether it is a confidence module: an argument package whose top
 * goals all are confidence arguments, Claims an ACP names (A11 of the
 * ACP plan, derived; nothing in the file says so).
 */
confidence: boolean, 
/**
 * For an argument package, why no module can be added inside it:
 * `AF-EDIT-087` when it holds an argument (MX21 a); null when one can.
 * Null for every other package.
 */
insideRefusal: string | null, 
/**
 * Whether it is a pattern package of the case, the copy of a pattern a
 * use made, or inside one (TP14): read only, so nothing is added to,
 * renamed in or removed from it (`AF-EDIT-103`). Only the pattern
 * package itself opens a diagram: the pattern's, read only.
 */
pattern: boolean, 
/**
 * For a pattern package of the case, the version of the pattern it is
 * a copy of (TP14), which tells two copies of one pattern apart; null
 * for every other package.
 */
patternVersion: string | null, 
/**
 * Whether it is the case's own package, whose name is the case's and
 * is set from its row (`set_case_name`, W93): at the top of the file,
 * and no pattern's.
 */
theCase: boolean, 
/**
 * For a module, a contract module or the case's own package, its
 * description in each language it holds (W102, #1358), which Element
 * Properties shows and sets with nothing selected: empty when it has
 * none. Null for every other package, an interface, a pattern's copy
 * and what it holds, and every package of a pattern file, whose
 * root's description is the pattern's (W77).
 */
description: LangText | null, 
/**
 * Whether the whole case's architecture view draws it (CA9): a module
 * or contract module held in no module, no pattern's. With more than
 * one such, the file's row and a file opened show that view (#1304).
 */
caseModule: boolean, 
/**
 * For an argument interface (`ArgumentPackageInterface`), the argument
 * package it implements, the module it belongs to (SACM 2.3 §11.6),
 * whose diagram its row shows (#1309); null for every other package,
 * for an interface that names none or a module with no argument view,
 * and for one in a pattern's copy (TP14).
 */
implements: string | null, 
/**
 * For an argument interface, the SACM ids of the elements it publishes
 * (R26): its public elements, which its row marks in its module's
 * diagram (#1309). Empty for every other package.
 */
publishes: Array<string>, };

export type Point = { x: number, y: number, };

export type Rect = { x: number, y: number, width: number, height: number, };

export type Shape = { "type": "rectangle", rect: Rect, } | { "type": "parallelogram", rect: Rect, skew: number, } | { "type": "roundedRectangle", rect: Rect, radius: number, } | { "type": "ellipse", rect: Rect, } | { "type": "circle", rect: Rect, } | { "type": "dome", rect: Rect, dome: number, } | { "type": "roundedTop", rect: Rect, radius: number, } | { "type": "moduleReference", rect: Rect, tab: Rect, } | { "type": "contractReference", rect: Rect, tab: Rect, bottomTab: Rect, } | { "type": "neutral", rect: Rect, } | { "type": "diamond", rect: Rect, };

export type TextRole = "identifier" | "name" | "statement" | "package" | "acp" | "multiplicity" | "choice" | "module" | "offDiagram" | "interface";

export type AcpMark = { 
/**
 * The SACM id of the confidence Claim.
 */
claim: string, 
/**
 * The SACM id of its argument package when another than the edge's:
 * what a click opens. Null for a description.
 */
package: string | null, 
/**
 * Whether the Claim is the ACP's own description, drawn as no node
 * (R17): what is said of it is said at the square. False for a goal,
 * whether this diagram draws it or not.
 */
description: boolean, 
/**
 * The square, centred on the line.
 */
square: Rect, label: TextLine, };

export type MultiplicityKind = "many" | "optional";

export type MultiplicityMark = { kind: MultiplicityKind, 
/**
 * The circle's centre, on the line.
 */
centre: Point, radius: number, 
/**
 * Beside a solid ball, when it has one; null on a hollow ball.
 */
label: TextLine | null, };

export type AcpKind = "description" | "localGoal" | "argument";

export type AcpChoice = { kind: AcpKind, 
/**
 * Why it cannot be added (`AF-EDIT-002`, `AF-EDIT-005`, `AF-EDIT-011`,
 * `AF-EDIT-027`, `AF-EDIT-029`), or null when it can.
 */
refusal: string | null, };

export type AcpGoal = { 
/**
 * The SACM id of its Claim.
 */
claim: string, 
/**
 * The label the ACP would have, such as `ACP1[Confidence ACP1]`.
 */
label: string, 
/**
 * Why the line's ACP cannot name it (`AF-EDIT-033`, `AF-EDIT-034`, or
 * what refuses the line), or null when it can.
 */
refusal: string | null, 
/**
 * The module references that would stand for a goal more once it is
 * linked: it is then no longer an ACP's own (W36, V16, #1827).
 */
references: Array<RemovalCiter>, };

export type AcpChoices = { revision: number, 
/**
 * The identifier the next ACP takes, such as `ACP1`: what the interface
 * names a confidence argument's package after.
 */
identifier: string, choices: Array<AcpChoice>, 
/**
 * The goals that exist an ACP of the line may name, in document order.
 */
goals: Array<AcpGoal>, };

export type MultiplicityChoice = { kind: MultiplicityKind | null, 
/**
 * Why it cannot be chosen (`AF-EDIT-053`: no ball on such a line;
 * `AF-EDIT-054`: the node is under several; `AF-EDIT-052`: an instance
 * of a pattern element), or null when it can.
 */
refusal: string | null, };

export type MultiplicityChoices = { revision: number, 
/**
 * The SACM id of the node at the line's lower end, which holds the
 * ball, and its GSN identifier.
 */
element: string, identifier: string, 
/**
 * The ball the line carries, or null.
 */
current: MultiplicityKind | null, 
/**
 * None, many and optional, in that order.
 */
choices: Array<MultiplicityChoice>, 
/**
 * A ball set marks the node uninstantiated too: it is not yet.
 */
marks: boolean, 
/**
 * The node has a label, which a hollow ball or none removes.
 */
labelled: boolean, 
/**
 * The node records a ball, which None removes: what a case's line menu
 * offers, where a ball is not set (W65; `AF-EDIT-069`).
 */
removable: boolean, 
/**
 * The line goes into a choice (G5-Q1): the GSN identifier of the Goal
 * above it, which names the choice, as `identifier` cannot, a choice
 * showing none. Its mark, set with the ball, is not drawn (E14). Null
 * for a line into any other node.
 */
choice: string | null, 
/**
 * None clears the node's uninstantiated mark too: a choice whose mark
 * nothing but its ball needs (W91), which the status then says.
 */
unmarks: boolean, };

export type BallGone = { kind: MultiplicityKind, 
/**
 * Its label goes too.
 */
labelled: boolean, 
/**
 * The element is uninstantiated, and keeps its mark.
 */
marked: boolean, };

export type TextLine = { text: string, role: TextRole, x: number, baseline: number, 
/**
 * The measured width, which `measureText` should match.
 */
width: number, size: number, 
/**
 * 400 or 600.
 */
weight: number, };

export type TermMark = { 
/**
 * The term's SACM id.
 */
term: string, 
/**
 * Which use of the statement, from 0 in text order.
 */
occurrence: number, x: number, baseline: number, width: number, size: number, };

export type LinkMark = { 
/**
 * The whole address, as the text writes it.
 */
address: string, 
/**
 * Which address of the node, from 0: the name's, then the statement's.
 */
occurrence: number, x: number, baseline: number, width: number, size: number, };

export type Cross = { strokes: [[Point, Point], [Point, Point]], };

export type Decorator = { "type": "undeveloped", centre: Point, half: number, } | { "type": "defeated", cross: Cross, } | { "type": "uninstantiated", centre: Point, half: number, } | { "type": "choiceLabel", label: TextLine, } | { "type": "letter", text: string, x: number, baseline: number, size: number, } | { "type": "public", symbol: Rect, tab: Rect, } | { "type": "contract", symbol: Rect, tabs: [Rect, Rect], } | { "type": "connector", square: Rect, label: TextLine, 
/**
 * The SACM ids of the interfaces, in the order the label names
 * them.
 */
interfaces: Array<string>, };

export type AwayMark = { 
/**
 * The line across the shape, from its left side to its right.
 */
divider: number, 
/**
 * The module symbol's body, shaded, and the tab on its top left.
 */
symbol: Rect, tab: Rect, 
/**
 * The module identifier, wrapped: a click on it opens `package` with
 * `cites` selected.
 */
label: Array<TextLine>, 
/**
 * The SACM id of the element repeated.
 */
cites: string, 
/**
 * The SACM id of the argument package that holds it.
 */
package: string, 
/**
 * The linked file that holds it, by the `href`'s document part
 * (module files plan SF3): read-only and not shown, so nothing opens
 * from the mark. Null for an element of this file.
 */
file: string | null, };

export type DiagramNode = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * A copy of a shared leaf (#996): the SACM id of the node it is drawn
 * under. Every copy has the element's `id`, and selecting, editing and
 * marking act on the id, so on every copy; the id and this key the node
 * drawn. Null for a node drawn once.
 */
copyUnder: string | null, 
/**
 * In a package's diagram, the SACM id of the other argument package the
 * node belongs to, whose name its `package` lines show; null otherwise.
 */
package: string | null, kind: NodeKind, shape: Shape, text: Array<TextLine>, 
/**
 * Where its statement uses terms, in text order.
 */
terms: Array<TermMark>, 
/**
 * The web addresses its drawn name and statement hold, in text order
 * (#1038).
 */
links: Array<LinkMark>, decorators: Array<Decorator>, 
/**
 * An away element's module compartment, or null (R19, MX14).
 */
away: AwayMark | null, 
/**
 * A module reference (R27): the SACM id of the argument package it
 * names, whose diagram a click on its tab opens; a contract reference
 * (R28): its contract module's, unless that is not drawn
 * (`AF-VIEW-022`); a symbol of the architecture view (CA13): its
 * module's or contract module's, which a click anywhere on it opens.
 * Null for any other node.
 */
opensModule: string | null, 
/**
 * A module symbol of the architecture view whose module holds modules
 * (MX21): a click opens its architecture view rather than its
 * argument view (CA13).
 */
opensArchitecture: boolean, 
/**
 * Everything drawn for the node. No two nodes' bounds overlap.
 */
bounds: Rect, };

export type EdgeKind = "supportedBy" | "inContextOf" | "challenge" | "neutral";

export type LineStyle = "solid" | "dashed" | "dotted";

export type Arrowhead = "filled" | "hollow" | "open" | "none";

export type Head = { arrowhead: Arrowhead, 
/**
 * The tip, then the other two corners.
 */
points: Array<Point>, };

export type DiagramEdge = { 
/**
 * The SACM id of the relationship.
 */
relationship: string, from: string, 
/**
 * The SACM id of what the arrow points at: a node, or a relationship
 * when `to_relationship` is set.
 */
to: string, 
/**
 * A challenge of a relationship: the tip is on that relationship's line.
 */
toRelationship: boolean, kind: EdgeKind, line: LineStyle, 
/**
 * From the `from` node's outline to the arrowhead. A curve is given as
 * the points along it.
 */
points: Array<Point>, arrowhead: Arrowhead, 
/**
 * The tip, on what the arrow points at, then the other two corners.
 */
head: Array<Point>, 
/**
 * The assurance claim points on the line, each a solid square with its
 * label beside it; on a relationship's first edge only.
 */
acps: Array<AcpMark>, 
/**
 * GSN's ball of multiplicity or optionality on the line, just before
 * the arrowhead, or null (E13).
 */
multiplicity: MultiplicityMark | null, 
/**
 * GSN's defeated decorator on a defeated relationship's first edge,
 * clear of its ACPs and its ball (Table 1:6-2; DF4), or null.
 */
cross: Cross | null, 
/**
 * The architecture view's further arrowheads (Table 1:4-4): a
 * composite relationship's second chevron, and the heads at the
 * `from` end of a link with a relationship running back. Empty in an
 * argument view.
 */
heads: Array<Head>, 
/**
 * Everything drawn for the edge, for culling.
 */
bounds: Rect, };

export type Diagram = { nodes: Array<DiagramNode>, edges: Array<DiagramEdge>, bounds: Rect, };

export type Legend = { 
/**
 * Every symbol, in the legend's order: by group, as GSN v3 lists them.
 */
entries: Array<LegendEntry>, 
/**
 * The symbols the diagram shown draws, in the legend's order: none
 * while nothing is open.
 */
used: Array<LegendSymbol>, };

export type LegendEntry = { symbol: LegendSymbol, 
/**
 * The heading it is listed under.
 */
group: LegendGroup, diagram: Diagram, };

export type LegendSymbol = "goal" | "strategy" | "solution" | "context" | "assumption" | "justification" | "neutral" | "supportedBy" | "inContextOf" | "neutralRelationship" | "undeveloped" | "uninstantiated" | "multiplicity" | "optionality" | "choice" | "awayGoal" | "awaySolution" | "awayContext" | "awayAssumption" | "awayJustification" | "moduleReference" | "contractReference" | "public" | "supportedByContract" | "module" | "contractModule" | "interfaceConnector" | "moduleSupportedBy" | "moduleInContextOf" | "moduleComposite" | "moduleBothWays" | "assuranceClaimPoint" | "challenge" | "defeated";

export type LegendGroup = "elements" | "relationships" | "decorators" | "modules" | "architecture" | "confidence";

export type ElementKind = "goal" | "strategy" | "solution" | "context" | "assumption" | "justification";

export type TextField = "identifier" | "name" | "statement" | "multiplicityLabel" | "participant";

export type WhenHeld = "refuse" | "swap" | "replace";

export type AddChoice = { kind: ElementKind, 
/**
 * Why it cannot be added there (`AF-EDIT-001` to `AF-EDIT-006`, and
 * `AF-EDIT-086` in a module that holds modules), or null when it can.
 * The menu leaves out a kind that cannot be added.
 */
refusal: string | null, 
/**
 * Adding it also clears the parent Goal's undeveloped decorator (W11),
 * which the diagram then shows; the menu has no notes.
 */
develops: boolean, 
/**
 * A Goal under a Strategy or a choice: the relationship it becomes one
 * more premise of, when that keeps its description, written for the
 * premises it had (W3, W25, #944), by the identifier of what it is to,
 * as a move's `described`. Empty when refused.
 */
described: Array<string>, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, };

export type AddChoices = { revision: number, 
/**
 * The six kinds, in the order the standard introduces them.
 */
choices: Array<AddChoice>, };

export type DefeatChoice = { revision: number, 
/**
 * It is drawn defeated, with the cross: its own defeat, or, for an
 * away element, the cited element's (DF7).
 */
defeated: boolean, 
/**
 * Why it cannot be marked (or, when `defeated`, cleared), or null when
 * it can: `AF-EDIT-118`, no challenge targets it (DF6); `AF-EDIT-117`,
 * a Strategy, a Solution, a Context or another node SACM 2.3 cannot
 * declare defeated (DF5); `AF-EDIT-067`, an away element (DF7);
 * `AF-EDIT-027`, a line other than its relationship's first;
 * `AF-EDIT-002`, drawn neutral; `AF-EDIT-119`, a defeat that records
 * no declaration to restore.
 */
refusal: string | null, };

export type AwayChoice = { 
/**
 * `goal`, `solution`, `context`, `assumption` or `justification`.
 */
kind: ElementKind, 
/**
 * Why it cannot be added joined as its kind is (an away goal by
 * support, an away solution as evidence, the others as context), or
 * null: `AF-EDIT-001` to
 * `AF-EDIT-006` as an add, `AF-EDIT-011`, `AF-EDIT-064` (no other
 * module holds one), `AF-EDIT-066` (under an away element).
 */
refusal: string | null, 
/**
 * For an away goal, why it cannot be added as context instead (GSN v3
 * §1:4.3.8), or null; for the others the same as `refusal`.
 */
contextRefusal: string | null, 
/**
 * An away goal joined by support under a Strategy: the relationship it
 * becomes one more premise of, when that keeps its description (W60,
 * W3, W25, #944), as an add's `described`. Empty when `refusal` is
 * not null.
 */
described: Array<string>, };

export type AwayCandidate = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * `goal`, `solution`, `context`, `assumption` or `justification`:
 * which away kind repeats it.
 */
kind: NodeKind, identifier: string, name: string | null, 
/**
 * In the interface language.
 */
statement: string | null, 
/**
 * The `lang` of each, which the dialog's text takes (WCAG 3.1.2,
 * #1190). Null for one in no language.
 */
nameLanguage: string | null, statementLanguage: string | null, 
/**
 * Why an away goal may not repeat this goal in support, where it may as
 * context: it would close a circle through another module
 * (`AF-EDIT-018`) or a confidence argument (`AF-EDIT-122`). Null where
 * it may.
 */
refusal: string | null, 
/**
 * The same as context, where it may in support.
 */
contextRefusal: string | null, };

export type AwayModule = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its module identifier (MX5).
 */
identifier: string, 
/**
 * What may be cited of it: any element of the kind, or, when it has an
 * interface, those an interface publishes (MX6 c).
 */
elements: Array<AwayCandidate>, 
/**
 * An interface implements it, so `elements` lists only what an
 * interface publishes (MX6 c, MX16): the dialog says so.
 */
interface: boolean, 
/**
 * Why a module reference under the node may not name it in support
 * (W68), or null: `AF-EDIT-076`, it is the parent's module or holds
 * it, or its module references lead back to either; `AF-EDIT-018`, it
 * would support the node through itself (AF-GSN-025); `AF-EDIT-122`,
 * the node is in the confidence argument of what it stands for
 * (AF-GSN-035).
 */
referenceRefusal: string | null, 
/**
 * The same for a module reference joined as context.
 */
referenceContextRefusal: string | null, 
/**
 * It holds modules (MX21 a): a module of modules, whose elements are
 * its contained modules', each listed by itself. The away dialog
 * leaves out one with nothing to cite; a module reference may name it.
 */
holdsModules: boolean, 
/**
 * The linked file that holds it, by the `href`'s document part, or
 * null for a module of this file (module files plan SF4). Then `id`
 * and each element's `id` are that file's ids behind its document part
 * and `#` (`linked-steering.sacm.xmi#SG2`), which `addAway` takes as
 * `cites`, and the away element cites it by that `href`.
 */
file: string | null, };

export type ReferenceChoice = { 
/**
 * Why it cannot be added in support, by evidence, or null:
 * `AF-EDIT-001` to `AF-EDIT-006` as an add, `AF-EDIT-011` (support
 * under a Strategy), `AF-EDIT-066` (under an away element),
 * `AF-EDIT-074` (under a reference), `AF-EDIT-076` (no module it may
 * name).
 */
refusal: string | null, 
/**
 * Why it cannot be added as context, or null, with the same codes.
 */
contextRefusal: string | null, };

export type AwayChoices = { revision: number, 
/**
 * The away goal, solution, context, assumption and justification, in
 * that order (GSN v3 Table 1:4-1's).
 */
kinds: Array<AwayChoice>, 
/**
 * Every module of the case other than the parent's, in document order,
 * each with the elements one of them may cite, possibly none (MX6).
 */
modules: Array<AwayModule>, 
/**
 * The module reference (W68).
 */
reference: ReferenceChoice, };

export type ContractParticipant = { 
/**
 * The argument package's SACM id, which the command names.
 */
id: string, 
/**
 * Its module identifier (MX5).
 */
identifier: string, 
/**
 * Why it cannot take part, or null: `AF-EDIT-083` when it has no
 * interface, `AF-EDIT-071` when it has several.
 */
refusal: string | null, };

export type ContractParticipants = { revision: number, modules: Array<ContractParticipant>, };

export type ContractTable = { 
/**
 * The document's revision it was read at.
 */
revision: number, 
/**
 * The SACM id of the contract module (an `ArgumentPackageBinding`).
 */
contract: string, 
/**
 * Its contract identifier (R28).
 */
identifier: string, 
/**
 * "Participant Modules", in the file's order.
 */
participants: Array<ContractTableParticipant>, 
/**
 * "Goals Matched Between Participant Modules" (§2:9.4.2 step 1).
 */
matched: Array<ContractTableMatch>, 
/**
 * "Context and Solutions held to be consistent" (step 2).
 */
consistent: Array<ContractTableHeld>, 
/**
 * "Resolved Away element references between participant modules"
 * (step 3).
 */
references: Array<ContractTableReference>, };

export type ContractTableModule = { 
/**
 * The SACM id of the argument package.
 */
id: string, 
/**
 * Its module identifier (MX5).
 */
identifier: string, };

export type ContractTableParticipant = { 
/**
 * The SACM id the binding names.
 */
id: string, 
/**
 * Its identifier (MX5).
 */
identifier: string, 
/**
 * It is an interface, as SACM 2.3 asks; else an argument package.
 */
interface: boolean, 
/**
 * The module it is the interface of, or the package itself; null when
 * it implements none.
 */
module: ContractTableModule | null, };

export type ContractTableElement = { 
/**
 * The SACM id of the away element, which the diagram draws.
 */
away: string, 
/**
 * The SACM id of the module whose diagram draws the away element: the
 * contract module, or the participant module referring.
 */
held: string | null, 
/**
 * The SACM id of the element it repeats (R20).
 */
element: string, kind: NodeKind, identifier: string, name: string | null, statement: string | null, 
/**
 * The `lang` of each, which the table's text takes (#1190). Null for
 * one in no language.
 */
nameLanguage: string | null, statementLanguage: string | null, 
/**
 * The participant module it is cited through, or else the one that
 * declares it: what a goal is required or addressed by.
 */
module: ContractTableModule, 
/**
 * The module that declares it: the participant module holding it, or
 * else the argument package holding it.
 */
declared: ContractTableModule, };

export type ContractTableMatch = { required: ContractTableElement, 
/**
 * Null when nothing in the contract addresses a goal at its top.
 */
addressed: ContractTableElement | null, };

export type ContractTableHeld = { element: ContractTableElement, 
/**
 * The goals it is context of or evidence for, as the away goals of the
 * contract module repeat them.
 */
of: Array<ContractTableElement>, };

export type ContractTableReference = { 
/**
 * The element cited, and the module declaring it (its owner).
 */
element: ContractTableElement, 
/**
 * The participant module referring to it.
 */
referencedFrom: ContractTableModule, 
/**
 * Resolved against the published interface (step 3): a participant
 * interface publishes it. When no interface of its module publishes
 * it, AF-GSN-016 also reports the away element in the problem list.
 */
published: boolean, };

export type RemovalCiter = { 
/**
 * The SACM id of the away element.
 */
id: string, kind: NodeKind, 
/**
 * Its identifier: the cited element's (MX4).
 */
identifier: string, 
/**
 * The module identifier (MX5) of the argument package it is in, or its
 * id when it is in none.
 */
module: string, };

export type PublicNarrowing = { 
/**
 * The module identifier (MX5) of the module given an interface.
 */
module: string, 
/**
 * The away elements in other modules that then cite what it does not
 * publish, in the order the diagram draws them.
 */
affected: Array<RemovalCiter>, 
/**
 * The module references whose goals this changes (V16), to it, to a
 * module in it or to one around it, in the order the diagram draws them.
 */
references: Array<RemovalCiter>, };

export type PublicModule = { 
/**
 * The SACM id of the argument package: what `setPublic` names.
 */
module: string, 
/**
 * Its module identifier (MX5).
 */
identifier: string, 
/**
 * An interface of this module publishes the node (R26).
 */
public: boolean, 
/**
 * Why that cannot be changed, as `publicRefusal` says it. Null when it
 * can.
 */
refusal: string | null, 
/**
 * With `AF-EDIT-072`, the away elements that refuse it.
 */
citedBy: Array<RemovalCiter>, 
/**
 * Each module that publishing it here gives its first interface, as
 * `publicNarrowing`: this one, and those in it that do not publish the
 * node yet.
 */
narrowing: Array<PublicNarrowing>, 
/**
 * The identifier of each module that shares everything again when the
 * node is no longer public here, as `publicWidening`.
 */
widening: Array<string>, 
/**
 * The away elements that cite what is not public once the node is no
 * longer public here, and did not before (AF-GSN-016).
 */
unpublished: Array<RemovalCiter>, 
/**
 * The identifiers of the goal's context promoted, or no longer
 * promoted, with it.
 */
with: Array<string>, };

export type ElementAway = { 
/**
 * The SACM id of the element repeated, read through interface
 * citations (R20).
 */
cites: string, 
/**
 * The module identifier its compartment shows (MX5): the package that
 * holds the element, or the interface the citation goes through.
 */
module: string, 
/**
 * The SACM id of the argument package that holds the element: "Open
 * in module" shows its diagram with `cites` selected (MX14).
 */
package: string, 
/**
 * The linked file that holds it (module files plan SF3), which is not
 * opened: then `cites` and `package` are that file's ids behind its
 * document part and `#`. Null for an element of this file.
 */
file: string | null, };

export type ElementInstance = { 
/**
 * The SACM id of the pattern package: its row in the Case Explorer
 * opens the pattern's diagram (`show_package`).
 */
package: string, 
/**
 * The pattern's name (TP4), or null.
 */
name: string | null, 
/**
 * The pattern's identifier (TP3), or null.
 */
identifier: string | null, 
/**
 * The pattern's version (TP3), or null.
 */
version: string | null, 
/**
 * The SACM id of the element of the pattern package it instantiates.
 */
element: string, 
/**
 * That element's identifier as the pattern's diagram draws it (T1).
 */
elementIdentifier: string, };

export type ElementReference = { 
/**
 * The SACM id of the argument package a module reference names, which
 * "Open module" shows; of the argument package binding a contract
 * reference names, its contract module (R30), which "Open contract
 * module" shows.
 */
names: string, 
/**
 * Its module or contract identifier (MX5), the one drawn.
 */
identifier: string, 
/**
 * Whether what it names is drawn, so that it opens: a module, or a
 * contract module the view draws; false for a binding R15 keeps out
 * (`AF-VIEW-022`).
 */
opens: boolean, 
/**
 * The SACM ids of the goals it stands for (V16), in the diagram's
 * order: those the module's interface publishes, else its top goals.
 */
goals: Array<string>, };

export type RemovalNode = { 
/**
 * A confidence Claim an ACP shows as its description, which is not
 * drawn: it goes with the line that carries the ACP.
 */
acpDescription: boolean, 
/**
 * The SACM id.
 */
id: string, kind: NodeKind, 
/**
 * The GSN identifier.
 */
identifier: string, name: string | null, statement: string | null, };

export type Removal = { revision: number, 
/**
 * The nodes it deletes: the node chosen first, then what goes with it.
 * Empty when it is refused.
 */
nodes: Array<RemovalNode>, 
/**
 * The labels of the assurance claim points it takes, such as
 * `ACP2[Confidence]`, other than descriptions, which `nodes` lists.
 */
acps: Array<string>, 
/**
 * Why it cannot be removed (`AF-EDIT-011`, `AF-EDIT-015`,
 * `AF-EDIT-120` when a line that would lose it as a premise is
 * challenged, `AF-EDIT-116` when that line is defeated,
 * `AF-EDIT-068` when away elements cite what it would delete, or
 * `AF-EDIT-005` when a Strategy kept has no package to hold the place
 * of its next Goal), or null when it can. The frontend words it.
 */
refusal: string | null, 
/**
 * With `AF-EDIT-068`, the away elements that cite what it would
 * delete, in the order the diagram draws them (W63); empty otherwise.
 */
citedBy: Array<RemovalCiter>, 
/**
 * The citations in interfaces that publish a node it deletes, which go
 * with it (W18, MX16), in the order of `nodes`.
 */
publications: Array<RemovalPublication>, 
/**
 * The modules whose interface, made by the editor and left holding
 * nothing by those citations, goes too, so they share everything
 * again (MX16), by their module identifiers.
 */
sharedAgain: Array<string>, 
/**
 * The relationships that stay, losing a premise, and keep their
 * description, which may still speak of what went (W18, #929): by the
 * identifier of what each is to (its target, or for a challenge of a
 * line the node that line leaves), each once.
 */
described: Array<string>, 
/**
 * The module references that would stand for a goal more: one
 * made for an ACP that goes, which stays (V16, #1827).
 */
references: Array<RemovalCiter>, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, };

export type RemovalPublication = { 
/**
 * The SACM id of the citation in the interface.
 */
citation: string, 
/**
 * The SACM id of the node it publishes.
 */
element: string, 
/**
 * That node's identifier.
 */
identifier: string, 
/**
 * The module identifier (MX5) of the interface that holds it.
 */
interface: string, };

export type ConfidenceArgument = { 
/**
 * The SACM id of its package, which goes with it; null for a goal of
 * the line's own package, whose package stays (A10).
 */
package: string | null, 
/**
 * The package's name; null when it has none, or a blank one, or for a
 * goal of the line's own package.
 */
name: string | null, 
/**
 * The nodes deleting it deletes: the confidence goal first.
 */
nodes: Array<RemovalNode>, 
/**
 * Why it cannot be deleted with the ACP (`AF-EDIT-015`), or null when it
 * can. The ACP alone may still be removed.
 */
refusal: string | null, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, };

export type AcpRemoval = { revision: number, 
/**
 * The ACP's label, such as `ACP1` or `ACP2[Confidence]`.
 */
label: string, 
/**
 * The description the ACP shows, which goes with it; null for a
 * confidence argument, a goal of the line's argument, or a description
 * another ACP also shows.
 */
description: RemovalNode | null, 
/**
 * The confidence argument, which the user keeps or deletes with the
 * ACP: in a package of its own, or a goal of the line's package made for
 * the ACP (A10); null for any other Claim in the line's package.
 */
argument: ConfidenceArgument | null, 
/**
 * The module references that would stand for a goal more were the ACP
 * removed and its goal kept: one made for the ACP, and no longer an
 * ACP's own (V16, #1827).
 */
references: Array<RemovalCiter>, 
/**
 * Why it cannot be removed (`AF-EDIT-031`), or null when it can. The
 * frontend words it.
 */
refusal: string | null, };

export type LineRemoval = { revision: number, 
/**
 * The labels of the assurance claim points that go with the line, such
 * as `ACP2[Confidence]`. A description goes with its ACP; a confidence
 * argument in a package of its own stays.
 */
acps: Array<string>, 
/**
 * The module references that would stand for a goal more: one
 * made for an ACP that goes with the line, which stays (V16, #1827).
 */
references: Array<RemovalCiter>, 
/**
 * Why it cannot be removed (`AF-EDIT-005`, `AF-EDIT-015`, `AF-EDIT-036`
 * to `AF-EDIT-039`), or null when it can. The frontend words it.
 */
refusal: string | null, 
/**
 * The ball on the line, which goes with it (W37, W55), or null.
 */
ball: BallGone | null, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, };

export type MoveTarget = { 
/**
 * The SACM id of the node.
 */
id: string, 
/**
 * Why the moved node cannot go under it (`AF-EDIT-001` to `AF-EDIT-004`,
 * `AF-EDIT-018` to `AF-EDIT-020`, `AF-EDIT-025`, `AF-EDIT-122`; and, from the
 * operations the move would make there, `AF-EDIT-005`, `AF-EDIT-015`,
 * `AF-EDIT-017`, `AF-EDIT-116` or `AF-EDIT-120`), or null when it can.
 * The frontend words it.
 */
refusal: string | null, 
/**
 * Moving there also clears this Goal's undeveloped decorator.
 */
develops: boolean, 
/**
 * The relationships that stay, gain or lose the node as a premise
 * there, and keep their description, written for the premises they
 * had (W25, #937): by the identifier of what each is to, each once, as
 * a removal's `described`. Empty when refused.
 */
described: Array<string>, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, };

export type MoveLine = { 
/**
 * The SACM id of the relationship the line is drawn for.
 */
relationship: string, 
/**
 * The nodes the line runs from and to.
 */
from: string, to: string, 
/**
 * Why the challenge cannot go there (`AF-EDIT-002`, `AF-EDIT-004`,
 * `AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-018` to `AF-EDIT-020`,
 * `AF-EDIT-027`), or
 * null when it can.
 */
refusal: string | null, };

export type MoveTargets = { revision: number, 
/**
 * The SACM id of the node to move.
 */
id: string, 
/**
 * Why the node cannot be moved at all (`AF-EDIT-002`, `AF-EDIT-004`,
 * `AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-016`, `AF-EDIT-017`,
 * `AF-EDIT-024`), or null when it can. `nodes` is then empty.
 */
refusal: string | null, 
/**
 * Why it cannot be moved to the top level (`AF-EDIT-006`,
 * `AF-EDIT-019`; and, from the operations the move would make,
 * `AF-EDIT-005`, `AF-EDIT-015` or `AF-EDIT-017`), or null when it can.
 */
canvas: string | null, 
/**
 * The ball on the node's line, which goes with the line when the node
 * is moved to the top level (W21, W55), or null.
 */
canvasBall: BallGone | null, 
/**
 * The relationships that lose the node as a premise when it is moved
 * to the top level and keep their description, as a place's
 * `described` (#937).
 */
canvasDescribed: Array<string>, 
/**
 * With `AF-EDIT-015` for the top level, the line it is refused for, as
 * a place's `held` (#940).
 */
canvasHeld: HeldLine | null, 
/**
 * Every node of the diagram, in its order.
 */
nodes: Array<MoveTarget>, 
/**
 * For a counter goal or counter evidence, every line of the diagram, in
 * its order: a challenge may be moved onto a line (W32). Empty for any
 * other node.
 */
lines: Array<MoveLine>, };

export type ModuleTarget = { 
/**
 * Its SACM id: an argument package or a contract module.
 */
package: string, 
/**
 * Its module identifier (MX5), as the Case Explorer names it.
 */
identifier: string, 
/**
 * Why the node cannot be moved into it (`AF-EDIT-019` its own,
 * `AF-EDIT-080` a contract module, `AF-EDIT-086` a module of modules,
 * `AF-EDIT-103` a pattern's copy, `AF-EDIT-140` an identifier it
 * has, `AF-EDIT-142` an away element that would cite its own module,
 * `AF-EDIT-143` a module reference that would stand for other goals,
 * `AF-EDIT-076` a module reference that would name its own module),
 * or null when it can.
 */
refusal: string | null, 
/**
 * With `AF-EDIT-142`: the identifier of an away element that would
 * cite its own module, which the reason names; null otherwise.
 */
away: string | null, 
/**
 * With `AF-EDIT-143`: the identifier of a module reference that would
 * stand for other goals, which the reason names; null otherwise.
 */
reference: string | null, 
/**
 * The away elements the move would leave citing what is not public,
 * which AF-GSN-016 then reports, in the order the diagram draws them:
 * the user is asked before the move is made (W105, #1771). Empty when
 * it cannot be made.
 */
unpublished: Array<RemovalCiter>, };

export type ModuleTargets = { revision: number, 
/**
 * The SACM id of the node to move.
 */
id: string, 
/**
 * Why the node cannot be moved into any module (`AF-EDIT-011`,
 * `AF-EDIT-079`, `AF-EDIT-103`, `AF-EDIT-005`, `AF-EDIT-141`), or
 * null when it can. `modules` is then empty.
 */
refusal: string | null, 
/**
 * The SACM id of the module it is in; null when refused.
 */
from: string | null, 
/**
 * The nodes that move: the node first, then what is under it only
 * through it.
 */
nodes: Array<string>, 
/**
 * Every module of the case, in document order.
 */
modules: Array<ModuleTarget>, };

export type ConnectTarget = { 
/**
 * The module identifier (MX5) of the module that holds the node, where
 * the connection may be made there, for the list it is chosen from
 * (#1324); null where it may not, or where the node is in no module.
 */
module: string | null, 
/**
 * The SACM id of the node.
 */
id: string, 
/**
 * Why the connection cannot be made there by any line, or null when it
 * can. The frontend words it.
 */
refusal: string | null, 
/**
 * Connecting there by support also clears the parent's undeveloped
 * decorator.
 */
develops: boolean, 
/**
 * The relationships that gain the node as a premise there and keep
 * their description (W25, #937), as a move's place's.
 */
described: Array<string>, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is what the
 * line holds (#940); null otherwise.
 */
held: HeldLine | null, 
/**
 * It may be connected there by a support line.
 */
support: boolean, 
/**
 * It may be connected there by a context line. With `support` too, the
 * user is asked which (an away goal or a module reference joined to
 * nothing, or a goal of another module cited by a new away goal).
 */
context: boolean, 
/**
 * From the parent's side, for an element of another module: the SACM id
 * of the away element of the parent's module that cites it and is
 * joined to nothing, connected in its place; null otherwise.
 */
reuses: string | null, 
/**
 * From the parent's side, for an element of another module: a new away
 * element citing it is made in the parent's module (W60, W66).
 */
cites: boolean, };

export type ConnectTargets = { revision: number, 
/**
 * The SACM id of the node to connect, or of the parent.
 */
id: string, 
/**
 * Why the node cannot be connected at all (`AF-EDIT-002`, `AF-EDIT-005`,
 * `AF-EDIT-011`, `AF-EDIT-017`, `AF-EDIT-048`), or nothing connected
 * under the parent (`AF-EDIT-001`, `AF-EDIT-002`, `AF-EDIT-005`,
 * `AF-EDIT-011`, `AF-EDIT-066`, `AF-EDIT-074`, `AF-EDIT-079`, `AF-EDIT-114`), or null
 * when it can. `nodes` is then empty.
 */
refusal: string | null, 
/**
 * Every node of the diagram, in its order.
 */
nodes: Array<ConnectTarget>, };

export type RenumberedNode = { 
/**
 * The SACM id.
 */
element: string, 
/**
 * Its name (T2), which tells it from the others that share its
 * identifier; null when it has none.
 */
name: string | null, 
/**
 * The `lang` of its name, which the repair's words give it (WCAG
 * 3.1.2, #1190); null for none.
 */
nameLanguage: string | null, identifier: string, };

export type Glossary = { revision: number, 
/**
 * The interface language its definitions are in: a change of language
 * changes them, though not the revision.
 */
language: string, packages: Array<GlossaryPackage>, };

export type EvidenceRegister = { revision: number, 
/**
 * The interface language its locations are read in: a change of
 * language changes them, though not the revision.
 */
language: string, rows: Array<EvidenceRow>, };

export type EvidenceRow = { 
/**
 * The SACM id of its `ArtifactReference`.
 */
id: string, 
/**
 * Its GSN identifier (T1).
 */
identifier: string, 
/**
 * Its name and statement as the diagram draws them (T2, T3).
 */
name: string | null, statement: string | null, 
/**
 * The `lang` of each, which the Evidence tab's text takes (WCAG
 * 3.1.2): the statement's of the value shown (LG5). Null when it has
 * none, or no text.
 */
nameLanguage: string | null, statementLanguage: string | null, 
/**
 * It challenges something: counter evidence (EV2).
 */
counter: boolean, 
/**
 * The SACM id of the argument package that holds it.
 */
package: string | null, 
/**
 * The nodes it supports (V2).
 */
supports: Array<EvidenceTarget>, 
/**
 * What it challenges, nodes or lines (V2).
 */
challenges: Array<EvidenceTarget>, 
/**
 * What it supports, and challenges, through an away solution's line,
 * in another module (V32; modular plan MX20).
 */
awaySupports: Array<EvidenceAway>, awayChallenges: Array<EvidenceAway>, 
/**
 * What its reference cites, in order (V3).
 */
cites: Array<EvidenceCited>, 
/**
 * What it cites in another document, as written; not resolved (V3).
 */
hrefs: Array<string>, 
/**
 * The location of each `Resource` it cites directly (V4).
 */
locations: Array<EvidenceLocation>, 
/**
 * Each `Artifact` it cites directly, once, in the order first cited,
 * with its version and date (§12.7, W53).
 */
artifacts: Array<EvidenceArtifact>, };

export type EvidenceNode = { id: string, identifier: string, };

export type EvidenceTarget = { "type": "node", id: string, identifier: string, } | { "type": "line", relationship: string, from: EvidenceNode, to: EvidenceTarget, } | { "type": "relationship", relationship: string, };

export type EvidenceAway = { target: EvidenceTarget, 
/**
 * The SACM id of the away solution.
 */
away: string, 
/**
 * The module identifier (MX5) of the module the away solution is in,
 * not a SACM id.
 */
module: string, };

export type EvidenceCited = { 
/**
 * The SACM id, as the reference names it.
 */
id: string, 
/**
 * Its SACM class (`Artifact`, `Resource`, `Term`…): the frontend words
 * it. Null for an id of no element of the file.
 */
class: string | null, 
/**
 * Its name, or a term's value when it has none.
 */
name: string | null, 
/**
 * The `lang` of its name (LG6). Null when it has none, or `name` is a
 * term's value, which is in no language.
 */
nameLanguage: string | null, };

export type EvidenceLocation = { 
/**
 * The SACM id of the `Resource`.
 */
resource: string, 
/**
 * The location in the interface language (T3).
 */
text: string, 
/**
 * The location in each language (LG2): a location is a
 * `MultiLangString` (SACM 2.3 §12.10), written as a statement is
 * (W45, LG1).
 */
texts: LangText, 
/**
 * The GSN identifiers of the other evidence citing the same `Resource`
 * (EV8), the first twenty.
 */
sharedWith: Array<string>, };

export type EvidenceArtifact = { 
/**
 * The SACM id of the `Artifact`.
 */
artifact: string, 
/**
 * Its name as T2 reads it; null when it has none or an empty one
 * (W12).
 */
name: string | null, 
/**
 * The `lang` of its name; null when it has none (LG8).
 */
nameLanguage: string | null, version: string | null, date: string | null, 
/**
 * The person or team responsible for it, and its approval status, as
 * written (V38, #1416): null for none.
 */
owner: string | null, status: string | null, 
/**
 * What the report examined, each at a version (V37, #1489).
 */
covers: Array<CoveredInput>, };

export type CoveredInput = { 
/**
 * The SACM id of the input's `Artifact`.
 */
input: string, 
/**
 * The key a file of changes names it by; null when it has none.
 */
key: string | null, 
/**
 * Its name as T2 reads it, and the `lang` of it; null for none.
 */
name: string | null, nameLanguage: string | null, 
/**
 * The version the report examined, as written (§12.7).
 */
version: string | null, };

export type CaseInputs = { revision: number, inputs: Array<CaseInput>, };

export type CaseInput = { key: string, 
/**
 * Its name as T2 reads it, and the `lang` of it; null for none.
 */
name: string | null, nameLanguage: string | null, 
/**
 * Each version the file has of it, once, in document order.
 */
versions: Array<string>, };

export type ChangesOpened = { "result": "opened" } | { "result": "refused", code: string, arguments: Array<string>, };

export type ChangeImpact = { revision: number, 
/**
 * What is proposed, as the file names it.
 */
name: string, 
/**
 * When the file was made, as written; null when it does not say.
 */
madeAt: string | null, 
/**
 * Every report the evidence cites, in the order first cited.
 */
reports: Array<ChangeReport>, 
/**
 * The evidence that cites no report, by SACM id: of it nothing is known.
 */
noReport: Array<string>, 
/**
 * The nodes that rest on something the open file does not hold, by SACM
 * id: whatever is said of the rest, of that nothing is known.
 */
elsewhere: Array<string>, 
/**
 * The away Solutions that repeat those two in another module, by SACM
 * id: no more is known of them.
 */
unknownRepeats: Array<string>, 
/**
 * What rests on those, by SACM id. What rests on a report is its own
 * `rests`.
 */
aboveUnknown: Array<string>, 
/**
 * The keys of the file no report cited as evidence covers.
 */
unused: Array<string>, };

export type ChangeReport = { 
/**
 * The SACM id of its `Artifact`.
 */
artifact: string, 
/**
 * Its name as T2 reads it, and the `lang` of it; null for none.
 */
name: string | null, nameLanguage: string | null, version: string | null, state: ChangeState, 
/**
 * What it covers; first the report itself, when the file names it.
 */
inputs: Array<ChangeInput>, 
/**
 * It covers something the open file does not hold too.
 */
unread: boolean, 
/**
 * The Solutions that cite it, by SACM id.
 */
evidence: Array<string>, 
/**
 * The away Solutions that repeat that evidence in another module.
 */
repeats: Array<string>, 
/**
 * The goals and strategies that rest on those, by SACM id.
 */
rests: Array<string>, 
/**
 * The lines between them.
 */
lines: Array<ChangeLine>, 
/**
 * What is asked of it, which a decision is told: the same text while
 * its version and what changed of what it covers are the same (WC9).
 * Not for reading.
 */
question: string, 
/**
 * What was decided of it for this change (WC8), kept in the review;
 * null when it is still to be decided.
 */
decision: ChangeDecision | null, 
/**
 * What an agent suggests be decided, waiting for a person (WC11); null
 * for none, and once it is decided.
 */
suggestion: ChangeSuggestion | null, };

export type ChangeLine = { relationship: string, from: string, to: string, };

export type ChangeState = "lookAgain" | "notAffected" | "notKnown";

export type ChangeDecision = { verdict: ChangeVerdict, 
/**
 * Why; never null for one still valid.
 */
reason: string | null, by: string | null, 
/**
 * When, in milliseconds since 1970.
 */
at: number, 
/**
 * The agent whose suggestion it is as it stood; null for a person's own.
 */
suggestedBy: string | null, };

export type ChangeSuggestion = { verdict: ChangeVerdict, reason: string, 
/**
 * The agent's client.
 */
client: string, at: number, };

export type ChangeInput = { 
/**
 * It is the report itself, not something it covers.
 */
itself: boolean, 
/**
 * Null for one without a key, which no file can name.
 */
key: string | null, name: string | null, nameLanguage: string | null, 
/**
 * The versions the report examined.
 */
examined: Array<string>, 
/**
 * It is covered at a version the case does not say, too or only.
 */
unversioned: boolean, 
/**
 * The version the file gives; null when it does not name it.
 */
now: string | null, 
/**
 * What changed, in the file's words.
 */
note: string | null, compared: Compared, };

export type Compared = "changed" | "same" | "notKnown";

export type CitableEvidence = { revision: number, 
/**
 * The interface language its locations are read in.
 */
language: string, rows: Array<CitableRow>, };

export type CitableRow = { 
/**
 * Its SACM id.
 */
id: string, 
/**
 * `Artifact` or `Resource`, as SACM 2.3 spells it.
 */
class: string, 
/**
 * Its name as T2 reads it; null when it has none or an empty one
 * (W12).
 */
name: string | null, 
/**
 * The `lang` of its name; null when it has none (LG8).
 */
nameLanguage: string | null, 
/**
 * A `Resource`'s location in the interface language (V4); null for an
 * `Artifact`, and for none.
 */
location: string | null, 
/**
 * An `Artifact`'s version and date, as written (§12.7).
 */
version: string | null, date: string | null, 
/**
 * An `Artifact`'s owner and approval status, as written (V38).
 */
owner: string | null, status: string | null, 
/**
 * The evidence that cites it directly, in the diagram's order (EV8).
 */
citedBy: Array<EvidenceNode>, };

export type ArtifactField = "name" | "version" | "date" | "owner" | "status";

export type CseRegister = { revision: number, 
/**
 * The interface language its texts are read in.
 */
language: string, 
/**
 * The case has more than one module of its own (CA9), a confidence
 * module (A11) not counted: the tab shows each claim's.
 */
modular: boolean, rows: Array<CseClaim>, };

export type CseClaim = { 
/**
 * The node and what it says (T1 to T3); for a row of a relationship,
 * the relationship's SACM id as its id and its identifier.
 */
node: CseSide, 
/**
 * The row is of a relationship, not a node: one counter evidence
 * challenges that the diagram draws no line for, or that a chain of
 * challenges coming back on itself leads to. Its pieces are kept.
 */
ofRelationship: boolean, 
/**
 * It is defeated (DF3, DF7, DF10): drawn with GSN's cross.
 */
defeated: boolean, 
/**
 * The SACM id of the module that draws it, which choosing its row
 * shows (CA-4); null for a node in no module.
 */
module: string | null, 
/**
 * That module's identifier (MX5).
 */
moduleName: string | null, 
/**
 * Its evidence: the pieces that support it, then those that challenge
 * it or one of its supports.
 */
evidence: Array<CsePiece>, 
/**
 * The Justifications in its context, then in its Strategies'.
 */
justifications: Array<CseJustification>, 
/**
 * The assurance claim points on its evidence's relationships, each once.
 */
acps: Array<CseAcp>, };

export type CsePiece = { 
/**
 * The line it is drawn as, which choosing it selects, and the
 * relationship that carries it.
 */
line: CseLine, 
/**
 * The evidence: a node drawn as a Solution.
 */
evidence: CseSide, 
/**
 * It challenges the claim, or one of its supports (CS2).
 */
counter: boolean, 
/**
 * The support it challenges, when that is not the claim itself.
 */
against: CseAgainst | null, 
/**
 * The Strategy it supports its claim through (CS3).
 */
via: EvidenceNode | null, 
/**
 * The Strategies above `via` it passes through, the uppermost first:
 * empty but under a Strategy drawn beneath another.
 */
through: Array<EvidenceNode>, 
/**
 * The away solution it is cited through (modular plan MX20): its line
 * is the one above, in the module that cites the evidence.
 */
away: CseAway | null, 
/**
 * The SACM id of the argument package that holds the evidence.
 */
package: string | null, 
/**
 * Its relationship is defeated (DF4, DF10): the diagram crosses its
 * first line.
 */
defeated: boolean, 
/**
 * The locations of the resources it cites (V4), as the Evidence tab
 * reads them.
 */
locations: Array<string>, };

export type CseAgainst = { 
/**
 * The SACM id of the relationship challenged.
 */
relationship: string, 
/**
 * What it is by: the nodes its lines lead to, the Strategy left out.
 * Empty for a relationship the diagram draws no line for.
 */
by: Array<EvidenceNode>, 
/**
 * The support is defeated (DF4, DF10): a challenge of it succeeded.
 */
defeated: boolean, 
/**
 * What is challenged is a context line (InContextOf), not a support.
 */
context: boolean, 
/**
 * What is challenged is itself a challenge: the piece counters it
 * (GSN v3 §1:6.3.14), and so is neither for nor against the claim.
 */
challenge: boolean, };

export type CseJustification = { node: CseSide, 
/**
 * The claim or the Strategy whose context it is in.
 */
on: EvidenceNode, };

export type CseLine = { relationship: string, from: string, to: string, };

export type CseAway = { 
/**
 * The SACM id of the away solution.
 */
id: string, 
/**
 * The module identifier its compartment shows (MX5), not a SACM id, as
 * `ElementAway::module`: of the package that holds the evidence, or of
 * the interface it is cited through.
 */
module: string, };

export type CseSide = { id: string, identifier: string, name: string | null, statement: string | null, 
/**
 * The `lang` of each (#1190). Null for one in no language.
 */
nameLanguage: string | null, statementLanguage: string | null, };

export type CseAcp = { claim: string, label: string, 
/**
 * The package of its confidence argument when it is another than the
 * relationship's: what the ACP opens, as a click on it does.
 */
package: string | null, 
/**
 * The SACM id of the relationship it is on.
 */
relationship: string, 
/**
 * The claim's pieces of evidence on that relationship.
 */
on: Array<EvidenceNode>, 
/**
 * What its confidence `Claim` says, and the `lang` of each (#1190).
 */
name: string | null, statement: string | null, nameLanguage: string | null, statementLanguage: string | null, };

export type GlossaryPackage = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its name; null when it has none.
 */
name: string | null, 
/**
 * The `lang` of its name (LG6), which the Glossary tab's text takes
 * (WCAG 3.1.2). Null when it has none, or no name.
 */
nameLanguage: string | null, 
/**
 * Whether terms and categories can be added to it: a
 * `TerminologyPackage`, not an interface or a binding.
 */
addable: boolean, terms: Array<GlossaryTerm>, categories: Array<GlossaryCategory>, };

export type GlossaryCategory = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its name; null when it has none.
 */
name: string | null, 
/**
 * The `lang` of its name (LG6); null when it has none, or no name.
 */
nameLanguage: string | null, 
/**
 * How many terms and categories name it.
 */
uses: number, };

export type GlossaryCategoryName = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its name, or its SACM id when it has none.
 */
name: string, };

export type TermKind = "term" | "expression";

export type GlossaryTerm = { 
/**
 * The SACM id.
 */
id: string, kind: TermKind, 
/**
 * Its name; null when it has none, as many expressions.
 */
name: string | null, 
/**
 * Its text: what is found in statements.
 */
value: string, 
/**
 * Its definition, its description in the interface language; null when
 * it has none.
 */
definition: string | null, 
/**
 * Its definition in each language (LG2); empty when none.
 */
definitionTexts: LangText, 
/**
 * The `lang` of its name (LG6); null when it has none, or no name.
 */
nameLanguage: string | null, 
/**
 * Its categories, in the order it names them.
 */
categories: Array<GlossaryCategoryName>, 
/**
 * Its source, a `Term`'s `externalReference`; null when it has none.
 */
source: string | null, 
/**
 * A pattern's parameter (TP5; R34): in a pattern file, an abstract
 * `Term` whose text is one token in curly brackets, such as
 * `{command}`. Never in a case, where a token is plain text.
 */
parameter: boolean, };

export type TermField = "name" | "text" | "definition" | "source";

export type GlossaryUses = { revision: number, 
/**
 * The SACM id of the term or category.
 */
element: string, 
/**
 * In document order, each once.
 */
uses: Array<GlossaryUse>, };

export type GlossaryUseKind = "node" | "term" | "category" | "other";

export type GlossaryUse = { 
/**
 * The SACM id.
 */
element: string, kind: GlossaryUseKind, label: string, 
/**
 * Whether its description holds the reference: a statement (or a
 * definition) that is, or names, the term.
 */
inText: boolean, };

export type TermUses = { revision: number, 
/**
 * The interface language the statements are read in: a change of
 * language changes them, and so every offset, though not the revision.
 */
language: string, nodes: Array<NodeTermUses>, };

export type NodeTermUses = { 
/**
 * The node's SACM id.
 */
node: string, uses: Array<TermUse>, };

export type TermUse = { term: string, start: number, end: number, };

export type ProblemRepair = { "kind": "makeContext", element: string, relationship: string, described: Array<string>, } | { "kind": "removeLine", relationship: string, from: string, to: string, refusal: string | null, 
/**
 * With `AF-EDIT-015`, the line it is refused for when that is
 * what the line holds (#940); null otherwise.
 */
held: HeldLine | null, } | { "kind": "clearUndeveloped", element: string, refusal: string | null, } | { "kind": "markUninstantiated", element: string, refusal: string | null, } | { "kind": "removeLabel", relationship: string, from: string, to: string, marks: boolean, refusal: string | null, } | { "kind": "removeBall", relationship: string, from: string, to: string, labelled: boolean, unmarks: boolean, refusal: string | null, } | { "kind": "clearLabel", element: string, refusal: string | null, } | { "kind": "clearAwayText", element: string, refusal: string | null, } | { "kind": "removeAway", element: string, refusal: string | null, } | { "kind": "renumber", nodes: Array<string>, given: Array<RenumberedNode>, refusal: string | null, } | { "kind": "foldStrategy", strategy: string, goal: string | null, 
/**
 * The Goal's identifier (T1), for the words: the problem names only
 * the Strategy.
 */
goalIdentifier: string | null, refusal: string | null, } | { "kind": "removeResource", resource: string, refusal: string | null, } | { "kind": "removeArtifact", artifact: string, refusal: string | null, } | { "kind": "declareParameter", token: string, refusal: string | null, } | { "kind": "removeParameter", term: string, token: string, refusal: string | null, } | { "kind": "tagUntagged", };

export type EditResult = { "result": "applied", revision: number, 
/**
 * The element the interface selects: the one an add made, the node
 * a removed one was drawn under, or the node moved. Null for undo,
 * redo, a change of text and the removal of a top-level node.
 */
element: string | null, 
/**
 * The SACM ids the command created, changed and deleted.
 */
created: Array<string>, changed: Array<string>, deleted: Array<string>, 
/**
 * The marks of passes that found nothing the change took away (PK7,
 * #1854): a counter goal gone, as by Undo, opens its challenge
 * again. Absent for none.
 */
unmarked?: Array<Unmarked>, 
/**
 * The proposals whose accept Undo took back, open again, in the
 * order they were made (#1949). Absent for none, and where Redo had
 * edits to make again, which opening them would lose: they were
 * made after the accept, on what it left.
 */
reopened?: Array<string>, 
/**
 * Of an undo or a redo: the revision the edit taken back, or made
 * again, was first made at, so what it did can be said (#2023).
 * Absent for any other command.
 */
edit?: number, } | { "result": "refused", code: string, } | { "result": "refused", code: string, finding: string, } | { "result": "unchanged" } | { "result": "reviewed", reviewRevision: number, } | { "result": "shown", revision: number, proposal: string | null, };

export type History = { revision: number, 
/**
 * Of what is shown: while a proposal is open, its own changes (PP3).
 */
canUndo: boolean, canRedo: boolean, 
/**
 * The edit Undo would take back, by the revision it was first made at:
 * what the shell puts its own steps, as a kind of problem hidden,
 * between (#2023). Absent with none.
 */
undoes?: number, 
/**
 * The finding whose last decision Undo takes back next, before any
 * change of the case, with `take_back_finding` (#1929): of those
 * confirmed together, which it takes back in one step, the first;
 * absent for none, and while a proposal is open.
 */
takesBack?: string, 
/**
 * Where that decision is among those Undo can take back, which tells
 * it from another on the same finding (#2023). Absent with none.
 */
takesBackAt?: number, 
/**
 * The case has changes that are not saved: it is not in the state it
 * was opened or last saved in. Undo back to that state is saved again
 * (plan decision S3). A proposal's changes are not the case's.
 */
modified: boolean, 
/**
 * The proposal open, whose case is shown; null when the case is.
 */
proposal: string | null, 
/**
 * The review has changes not saved to a report: it is not at the
 * revision it was opened from or last saved to a report at (RR8).
 */
reviewModified: boolean, 
/**
 * The review's revision (FI6), 0 with nothing open: what a save asked
 * now saves of it, read without the whole review (SG5 of the agent
 * save plan).
 */
reviewRevision: number, 
/**
 * What the document at `revision` says of itself when it is a pattern
 * file (R24): read with every revision, so a restore, an undo or a redo
 * that changes the root packages is followed (TP19). Null for a case,
 * or nothing open.
 */
pattern: PatternFile | null, 
/**
 * How many open proposals wait to be made again on the case as it is
 * (RS6): the shell asks for each ([`crate::Core::rebase_next`]).
 */
rebasing: number, 
/**
 * Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
 * Metamodel file (GF-1, GM4). Null for one that can be edited, or
 * nothing open.
 */
readOnly: string | null, };

export type Rebasing = { waiting: number, reviewRevision: number, };

export type ReviewWrite = { "result": "written", reviewRevision: number, json: string, } | { "result": "refused", code: string, };

export type ReviewOpened = { "result": "opened", revision: number, reviewRevision: number, findings: number, marks: number, proposals: number, stale: number, orphaned: number, } | { "result": "refused", code: string, arguments: Array<string>, };

export type WriteResult = { "result": "written", revision: number, xmi: string, } | { "result": "refused", code: string, };

export type ImportQuestions = { "result": "asked", refused: Array<ImportRefusal>, listed: Array<ImportItem>, } | { "result": "refused", code: string, };

export type ImportItem = { 
/**
 * Its `xmi:id`, the identifier it is drawn with (T1).
 */
id: string, class: ImportClass, 
/**
 * Its name (T2) and statement (T3) as the diagram draws them, each with
 * its `lang`.
 */
name: string | null, nameLanguage: string | null, statement: string | null, statementLanguage: string | null, 
/**
 * What an away context cites, its `citedElement`: after the import it
 * is drawn with that Context's identifier and text (R25). Null for a
 * choice, or one that cites nothing (which refuses the import).
 */
cites: string | null, };

export type ImportClass = "choice" | "awayContext";

export type ImportRefusal = { code: string, element: string, detail: string | null, };

export type ImportResult = { "result": "written", xmi: string, } | { "result": "refused", refusals: Array<ImportRefusal>, };

export type ImportOpened = { "result": "imported", file: OpenedFile, } | { "result": "refused", refusals: Array<ImportRefusal>, } | { "result": "cancelled" };

export type SaveResult = { "result": "saved", revision: number, name: string, 
/**
 * The document parts of the case's `href`s that a save to another
 * folder rewrote so that each names the same file from there
 * (module files plan SF8), which the save's confirmation lists;
 * absent when none was.
 */
relinked?: Array<Relinked>, 
/**
 * File ▸ Save's second file (SG5 of the agent save plan): how the
 * review's report fared once the case was saved, saved, refused
 * or its dialog cancelled; absent when the review had nothing to
 * save. The case is saved whatever it says: the two files are not
 * one transaction.
 */
review?: SaveResult, } | { "result": "refused", code: string, 
/**
 * The `href`'s document part the refusal is about, for those of a
 * save to another folder.
 */
document?: string, } | { "result": "cancelled" };

export type Relinked = { from: string, to: string, };

export type RecoveryCopy = { "result": "keep", revision: number, copy: string, } | { "result": "remove", revision: number, } | { "result": "refused", code: string, };

export type FoundRecovery = { "result": "found", name: string, writtenAt: number, baseMatches: boolean, 
/**
 * How many review findings it carries (FI12).
 */
findings: number, 
/**
 * How many review proposals it carries (PP11).
 */
proposals: number, 
/**
 * How many passes it carries as having found nothing (PK8), and
 * nodes challenged with nothing found (CR6 of the challenge round).
 */
marks: number, 
/**
 * How many review requests it carries (DL16).
 */
requests: number, 
/**
 * How many decisions on reports a change affects it carries (#1489).
 */
decisions: number, 
/**
 * And how many of agents' suggestions on them (WC11).
 */
suggestions: number, 
/**
 * The copy holds a review alone, no SACM, made while a GSN
 * Metamodel file of this name was open read-only (GF-1), and the
 * file open holds other content: restored, its findings go on this
 * file's elements of the same ids, which may be other claims, and
 * the document is left as it is (#1027).
 */
reviewOfOtherFile: boolean, } | { "result": "unreadable", code: string, };

export type KeepResult = { "result": "kept" } | { "result": "setAside" } | { "result": "removed" } | { "result": "notRemoved", name: string, } | { "result": "skipped" } | { "result": "refused", code: string, };

export type Problems = { revision: number, 
/**
 * The review's revision the list was made at: its Review source comes
 * from the review, which changes on its own (FI6).
 */
reviewRevision: number, problems: Array<Problem>, 
/**
 * How many of each severity, what the status bar shows: every problem,
 * those of the diagram among the information.
 */
counts: DiagnosticCounts, };

export type Problem = { source: ProblemSource, severity: ProblemSeverity, 
/**
 * Such as `AF-GSN-001`, `SACM-REF-001` or `AF-VIEW-003`.
 */
code: string, 
/**
 * The requirement it enforces: a GSN v3 requirement, such as
 * `GSN3-CORE-014`, or a row of libSACM's functionality matrix.
 */
requirement: string | null, 
/**
 * libSACM's template id, such as `SACM-MULT-001/too-many`: which form
 * of the code it is, for the frontend's words.
 */
template: string | null, arguments: Array<MessageArgument>, 
/**
 * What it is about; the first is the one to show.
 */
elements: Array<ProblemElement>, 
/**
 * The SACM id of the relationship it is about, if any.
 */
relationship: string | null, 
/**
 * Where in the file, for what libSACM reported reading it.
 */
line: number | null, column: number | null, 
/**
 * The repairs the editor can make of it, in the order they are
 * offered (F1 of `docs/roadmap/milestone-2-repair.md`); empty when it
 * has none.
 */
repairs: Array<ProblemRepair>, };

export type ProblemElement = { 
/**
 * The SACM id.
 */
id: string, 
/**
 * Its GSN identifier and kind, when the diagram draws it as a node; a
 * module's identifier (MX5) for an argument package or an interface,
 * which has no kind.
 */
identifier: string | null, kind: NodeKind | null, };

export type ProblemSeverity = "error" | "warning" | "info";

export type ProblemSource = "gsn" | "sacm" | "read" | "diagram" | "evidence" | "glossary" | "guidelines" | "review";

export type Review = { 
/**
 * Data supplied for each packet set in review order.
 */
snapshots?: Array<ReviewSnapshot>, 
/**
 * Goes up with every change to the findings or proposals, or to which
 * proposal is open, and only then.
 */
revision: number, 
/**
 * The catalogue new findings cite.
 */
sccgVersion: string, 
/**
 * Each with its state against the case as shown (PP3).
 */
findings: Array<ReviewFinding>, proposals: Array<ReviewProposal>, 
/**
 * The proposal open, if one is (PP8).
 */
open: string | null, 
/**
 * The passes marked as having found nothing (PK7), each with its state
 * against the case as shown.
 */
marks: Array<ReviewMark>, 
/**
 * The user's review requests, in the order asked; one active at most
 * (DL16).
 */
requests: Array<ReviewRequestKept>, 
/**
 * The active request's nodes, in its order, each with the review
 * profile of its role and that profile's passes, as the case is now
 * (RP2 of `docs/roadmap/review-progress.md`): a node is checked once
 * every pass has filed. Empty when no request is active.
 */
requestNodes: Array<ReviewRequestNode>, 
/**
 * The id the next request will be given: `R1`, `R2`, ….
 */
nextRequest: string, 
/**
 * The nodes a challenge found nothing in (CR6 of the challenge
 * round), each a mark with no pass and its state against the case as
 * shown; absent for none.
 */
challenged?: Array<ReviewMark>, 
/**
 * The guidelines assessed one by one (D3 of the SCCG 0.12 plan), in
 * the order assessed, each with its state against the case as shown;
 * absent for none.
 */
assessments?: Array<ReviewAssessment>, 
/**
 * How each pass stands, guideline by guideline (D3), for each node
 * that has a finding, a mark or an assessment, or is a node of the
 * active request, and has a profile, in the case's order; absent for
 * none.
 */
coverage?: Array<NodeCoverage>, 
/**
 * What was decided of the reports a change affects (WC9, #1489), in the
 * order first decided, for whichever change; absent for none.
 */
decisions?: Array<KeptDecision>, 
/**
 * What agents suggested be decided on such reports, not decided on yet,
 * for whichever change; absent for none.
 */
suggestions?: Array<KeptSuggestion>, };

export type ReviewFinding = { 
/**
 * `F1`, `F2`, …: never given twice in a review.
 */
id: string, 
/**
 * The node: its SACM id, and its identifier and kind while the diagram
 * draws it.
 */
node: ProblemElement, 
/**
 * The guideline ids, in the profile's order.
 */
guidelines: Array<string>, 
/**
 * The pass that carries them; null where the profile has none.
 */
pass: string | null, 
/**
 * As the reviewer wrote them.
 */
problem: string, repair: string | null, reviewer: string | null, 
/**
 * The MCP client that filed it, if an agent did (MF8): shown beside
 * the reviewer, so a person sees an agent's finding as one (RA3).
 */
client: string | null, 
/**
 * Milliseconds since 1970, by the frontend's clock.
 */
filedAt: number, editedAt: number | null, sccgVersion: string, filedAgainst: FiledAgainst, 
/**
 * The review profile of the node's role now: what an edit's guidelines
 * are checked against. Null when the node is gone or has no profile.
 */
profile: string | null, status: FindingStatus, state: FindingState, 
/**
 * The last time a later review's agent said it still applies, citing
 * it instead of filing it again (MF18); null until one has.
 */
stillApplies: StillApplies | null, 
/**
 * The last time a later review's agent said it no longer applies, and
 * why (#832), for the person to resolve; kept once they resolve it;
 * null until one has, and once they open it again, edit it or say it
 * still applies.
 */
noLongerApplies: NoLongerApplies | null, 
/**
 * The kind of doubt it is, which makes it a challenge (CR4 of the
 * challenge round); absent for a finding with none.
 */
doubt?: Doubt, 
/**
 * True when it is recorded in the case and its counter goal is no
 * longer in the case shown: it is shown open again (CR7), worked out
 * at each revision. Absent otherwise.
 */
recordedGone?: boolean, 
/**
 * What it said before each amendment by the agent that filed it
 * (#997), oldest first; empty for none.
 */
amended: Array<Amendment>, };

export type FiledAgainst = { 
/**
 * Its SCCG element role.
 */
role: string, identifier: string, 
/**
 * Its statement in each language the file held.
 */
statement: Array<FiledText>, };

export type FiledText = { lang: string | null, text: string, };

export type FindingStatus = { "status": "open" } | { "status": "withdrawn", at: number, } | { "status": "resolved", at: number, by: string | null, note: string | null, 
/**
 * How a challenge ended (CR7), and `noLongerApplies` for a finding
 * with no doubt confirmed so (#1929); absent for any other.
 */
outcome?: ChallengeOutcome, 
/**
 * The SACM id of the counter goal a challenge recorded is (CR7),
 * or a refuted challenge recorded in the case (CR8); absent for
 * any other.
 */
counterGoal?: string, 
/**
 * The SACM id of the counter goal that counters a refuted
 * challenge recorded in the case (CR8), challenging the line of
 * `counterGoal`, which is marked defeated; absent for any other.
 */
counteredBy?: string, 
/**
 * True where the person confirmed an agent's word that it no longer
 * applies (#1929), kept as `noLongerApplies`: also a challenge's
 * that is `fixed`. Absent for any other.
 */
confirmed?: boolean, 
/**
 * How many were confirmed as no longer applying together, in one
 * step, this one with them (#1929); absent for one decided alone.
 */
together?: number, };

export type FindingShown = { 
/**
 * The node's SACM id.
 */
node: string, guidelines: Array<string>, problem: string, repair: string | null, doubt: Doubt | null, 
/**
 * How it was resolved, null while it was open: resolved by another
 * since, it is another's decision that would be written over.
 */
resolved: ResolvedShown | null, 
/**
 * An agent's word that it no longer applies, null for none: checked by
 * what confirms that word or takes it away (#1929).
 */
noLongerApplies: WordShown | null, };

export type FindingRead = { id: string, shown: FindingShown, };

export type ResolvedShown = { by: string | null, note: string | null, outcome: ChallengeOutcome | null, };

export type WordShown = { at: number, by: string | null, client: string | null, reason: string, 
/**
 * `against` of the word shown, what tells the element it was said of;
 * null for a word with none.
 */
against: string | null, };

export type StillApplies = { 
/**
 * Milliseconds since 1970, by the shell's clock.
 */
at: number, 
/**
 * The reviewer's name, if the agent's user gave one.
 */
by: string | null, 
/**
 * The MCP client that said it (MF8).
 */
client: string | null, };

export type NoLongerApplies = { 
/**
 * Milliseconds since 1970, by the shell's clock.
 */
at: number, 
/**
 * The reviewer's name, if the agent's user gave one.
 */
by: string | null, 
/**
 * The MCP client that said it (MF8).
 */
client: string | null, 
/**
 * Why it no longer applies, as the agent wrote it.
 */
reason: string, 
/**
 * What tells the element it was said of from another, not to be shown:
 * given back in `WordShown`. Null for a word that kept none.
 */
against: string | null, 
/**
 * Whether it is of the element as it is now (#1929).
 */
standing: WordStanding, };

export type WordStanding = "current" | "outOfDate" | "unknown";

export type Amendment = { 
/**
 * Milliseconds since 1970, by the shell's clock.
 */
at: number, 
/**
 * The MCP client that amended it (MF8).
 */
client: string | null, guidelines: Array<string>, problem: string, repair: string | null, };

export type FindingState = { "state": "current" } | { "state": "stale", changes: Array<FindingChange>, } | { "state": "orphaned" };

export type FindingChange = { "change": "role" } | { "change": "identifier" } | { "change": "statement" } | { "change": "guideline", id: string, replacedBy: Array<string>, } | { "change": "profile", id: string, } | { "change": "pass" };

export type ReviewResult = { "result": "done", revision: number, finding: string | null, 
/**
 * The marks of passes that found nothing this change took away
 * (PK7): a finding filed, edited, reopened or confirmed in a marked
 * pass, or a mark removed.
 */
unmarked: Array<Unmarked>, 
/**
 * How many findings `take_back_finding` took back (#1929); absent
 * for any other change.
 */
takenBack?: number, } | { "result": "refused", code: string, arguments: Array<string>, };

export type ReviewMark = { node: ProblemElement, 
/**
 * The pass; null where the node's profile has no passes.
 */
pass: string | null, by: string | null, 
/**
 * The MCP client that marked it, if an agent did (MF8).
 */
client: string | null, at: number, sccgVersion: string, 
/**
 * Stale when its node has changed since it was marked, as a finding is.
 */
state: FindingState, 
/**
 * The SCCG profile of its node's role, whose passes `pass` is of; null
 * for a node no longer in the case.
 */
profile: string | null, };

export type ReviewAssessment = { node: ProblemElement, 
/**
 * The pass the guideline is in; null where the profile has none.
 */
pass: string | null, guideline: string, code: AssessmentCode, 
/**
 * For `cannot_judge`, and only for it: the data package that stopped
 * it, by the catalogue's id.
 */
package?: string, 
/**
 * For `cannot_judge`: that package's availability state, by the
 * catalogue's id.
 */
packageState?: string, 
/**
 * For `cannot_judge`, if the reviewer said: why.
 */
reason?: string, by: string | null, 
/**
 * The MCP client that recorded it, if an agent did (MF8).
 */
client: string | null, at: number, sccgVersion: string, 
/**
 * Stale when its node has changed since it was assessed, as a mark is.
 */
state: FindingState, 
/**
 * The SCCG profile of its node's role, whose passes `pass` is of; null
 * for a node no longer in the case.
 */
profile: string | null, };

export type ReviewSnapshot = { node: string, sccgVersion: string, packages: Array<SuppliedPackage>, notPerformed: string | null, 
/**
 * The passes judged from it that count now, in the profile's order;
 * null for that of a profile with none (#1834).
 */
passes: Array<string | null>, };

export type SuppliedPackage = { id: string, state: string, omitted: { [key in string]: number }, };

export type AssessmentCode = "finding" | "no_finding" | "not_applicable" | "cannot_judge";

export type NodeCoverage = { 
/**
 * Its SACM id.
 */
node: string, 
/**
 * The SCCG profile of its role.
 */
profile: string, 
/**
 * In the profile's order.
 */
passes: Array<PassCoverage>, 
/**
 * Its passes were judged from different packets (#1834): said, and
 * nothing is stale by it.
 */
differentData: boolean, };

export type PassCoverage = { 
/**
 * Null where the profile has no passes.
 */
pass: string | null, 
/**
 * In the pass's order.
 */
guidelines: Array<GuidelineCoverage>, completed: boolean, clean: boolean, };

export type GuidelineCoverage = { guideline: string, assessed: AssessmentCode | null, };

export type AssessGuideline = { guideline: string, code: string, package?: string, reason?: string, };

export type KeptDecision = { 
/**
 * The SACM id of the report's `Artifact`.
 */
report: string, name: string | null, 
/**
 * The name of the change it was decided for.
 */
change: string, about: Array<DecidedInput>, decision: ChangeDecision, };

export type KeptSuggestion = { 
/**
 * The SACM id of the report's `Artifact`.
 */
report: string, name: string | null, 
/**
 * The name of the change it was suggested for.
 */
change: string, about: Array<DecidedInput>, 
/**
 * What it answers, as `ChangeReport::question`: with none such the
 * change file open, if any, does not ask it. Not for reading.
 */
question: string, suggestion: ChangeSuggestion, };

export type DecidedInput = { key: string, name: string | null, examined: Array<string>, now: string, };

export type ChangeVerdict = "stillValid" | "needsUpdate";

export type Unmarked = { 
/**
 * The node's SACM id.
 */
node: string, 
/**
 * The pass; null where the profile has no passes.
 */
pass: string | null, 
/**
 * True for the mark of a node challenged with nothing found (CR6 of
 * the challenge round), which a challenge filed, edited, reopened or
 * confirmed on it takes away; absent for a pass's.
 */
challenge?: boolean, };

export type PacketResult = { "result": "packet", revision: number, packet: ReviewPacket, } | { "result": "refused", code: string, arguments: Array<string>, };

export type ReviewPacket = { node: ProblemElement, 
/**
 * The SCCG element role and its GSN element name.
 */
role: string, elementType: string, profile: string, profileName: string, sccgVersion: string, passes: Array<PacketPassShown>, packages: Array<PacketPackageShown>, prechecks: Array<PacketPrecheckShown>, 
/**
 * The packet, as JSON.
 */
json: string, };

export type PacketPassShown = { 
/**
 * Null for a profile without passes.
 */
id: string | null, displayName: string | null, question: string | null, guidelineIds: Array<string>, };

export type PacketPackageShown = { id: string, 
/**
 * The catalogue's name for it.
 */
displayName: string, required: boolean, 
/**
 * `available`, `partial`, `empty` or `not_implemented` (PK3).
 */
state: string, 
/**
 * Its fields, under the catalogue's names; null when not implemented.
 */
data: Record<string, unknown> | null, 
/**
 * Why it is not implemented: an `AF-REVIEW-*` code and what it names.
 */
reason: PacketReason | null, 
/**
 * For a `partial` package, how many items each list cut at the
 * catalogue's `max_items` left out, by the field's name, and how many
 * terms of the glossary were too long to be looked for (PK3).
 */
omitted: Record<string, number>, };

export type PacketReason = { code: string, arguments: Array<string>, };

export type PacketPrecheckShown = { id: string, displayName: string, guidelineIds: Array<string>, 
/**
 * `candidate`, `clear` or `not_run` (PK4).
 */
result: string, missingFields: Array<string>, };

export type ReviewProposal = { 
/**
 * `P1`, `P2`, …: never given twice in a review.
 */
id: string, 
/**
 * The findings it answers: none, one or several (#1929).
 */
answers: Array<string>, 
/**
 * Its commands, in order, for the interface to say in words (PP10).
 */
changes: Array<ProposalChange>, by: string | null, 
/**
 * The MCP client that made it, if an agent did (MF8).
 */
client: string | null, 
/**
 * Milliseconds since 1970, by the frontend's clock.
 */
madeAt: number, editedAt: number | null, status: ProposalStatus, 
/**
 * Decided, and can be opened again (#1655): rejected, or accepted and
 * its change undone.
 */
reopens: boolean, 
/**
 * Against the case as it is (PP2), whatever its status; while it is
 * `checking`, as it was last judged.
 */
state: ProposalState, 
/**
 * Open and waiting to be made again on the case as it is, after a
 * change of it (RS6): its state and why it is stale are as last
 * judged until it is.
 */
checking: boolean, 
/**
 * Why the case's last change left it stale, when it did (AU2): a code
 * and its arguments, which the interface says in words.
 */
held: ProposalHeld | null, 
/**
 * The elements it created that have another id or identifier now than
 * when it was filed (AU3).
 */
renamed: Array<ProposalRenamed>, 
/**
 * The proposal it is built on (AU4): it runs on the case as that one
 * leaves it, and is accepted with it or after it.
 */
after: string | null, 
/**
 * Undecided and built on none, with others built on it in a line: it
 * and those, in order, as **Accept P3 and the n after it** accepts
 * them (AU4). Empty otherwise.
 */
chain: Array<string>, 
/**
 * The undecided proposals built on it, and on them, in the order they
 * were made: what rejecting it leaves stale (AU4).
 */
builtOnIt: Array<string>, 
/**
 * A new pattern proposed (TP18 b; pattern templates plan, T8): what its
 * file says of itself. It has no changes, is never stale and is not
 * shown on the case: accepted (`Core::accept_pattern_proposal`), it is
 * opened as a new pattern (`Core::open_proposed_pattern`). Null for a
 * proposal of changes.
 */
pattern: ProposedPattern | null, 
/**
 * Why it is proposed, as whoever proposed it wrote it (AU8): an
 * agent with `propose`, a person with `Core::set_proposal_why`.
 */
why: string | null, };

export type ProposedPattern = { name: string | null, identifier: string | null, version: string | null, 
/**
 * In the interface language, as a statement is.
 */
intent: string | null, 
/**
 * The `lang` of the name and of the intent, which the Review tab's
 * text takes (WCAG 3.1.2, #1190). Null for one in no language.
 */
nameLanguage: string | null, intentLanguage: string | null, };

export type EditLanguages = { 
/**
 * The interface language, which chooses the second language (LG4).
 */
interface: string, 
/**
 * The language the case's texts are read in now, on the diagram and in
 * every view (#1690; `Core::read_in`): one of the two, which a text not
 * held in it falls back from (LG5). Optional in TypeScript, as
 * `second_from` is.
 */
reads?: string, 
/**
 * English: the first English tag the texts are held in (`en-GB` in a
 * case written so), else `en` (LG3).
 */
english: string, 
/**
 * The second language: the one language other than English the texts
 * are held in, a language being its primary subtag (`ja` and `ja-JP`
 * one, by the tag used first); of several, the one chosen for the
 * session or else the interface language when the texts hold it, else
 * the one most texts are held in, the first used on a tie; when they
 * hold none, the one chosen for the session (#1322), else the
 * interface language when it is not English. Null for a case held in
 * English alone shown in English, or chosen to be English alone: then
 * only English is written.
 */
second: string | null, 
/**
 * The other languages the texts are held in, in the order the file
 * first uses them: kept, and shown read-only, never written (LG2).
 */
others: Array<string>, 
/**
 * Where `second` comes from (#1322): the case's own texts, the
 * person's choice for the session (English alone when `second` is
 * null), or the interface language. Null when there is no second
 * language and none was chosen. Optional in TypeScript, as an older
 * core and the interface's stand-ins say nothing of it.
 */
secondFrom?: SecondFrom | null, };

export type SecondFrom = "file" | "chosen" | "interface";

export type SecondLanguage = { "result": "chosen", languages: EditLanguages, } | { "result": "refused", code: string, arguments: Array<string>, };

export type UntaggedTexts = { 
/**
 * The revision it was counted at.
 */
revision: number, 
/**
 * How many texts have no language.
 */
texts: number, 
/**
 * With a language asked, how many of them tagging with it tags; 0
 * when none is asked.
 */
tagged: number, 
/**
 * With a language asked, how many it leaves with none: each holds a
 * value in that language already, or several with none, and a text
 * may not hold two values in one language (SACM 2.3 §8.5).
 */
left: number, 
/**
 * The languages the case's own texts are held in, in the order the
 * file first uses them, those inside a pattern's copy left out: which
 * of the two languages the case holds, and which the interface
 * supplies (LG4).
 */
held: Array<string>, 
/**
 * Why the texts cannot be tagged with the language asked: `AF-EDIT-128`
 * when it is no language tag, `AF-EDIT-129` when it is neither English
 * nor the second language of a case that holds one, `AF-EDIT-126` for
 * a file open read-only.
 * Null when they can, or when none is asked and the file can be
 * edited.
 */
refusal: string | null, };

export type LangText = { 
/**
 * Each value that reads as something, in the order the file holds
 * them; an `ExpressionLangString` read as its term (L8).
 */
values: Array<LangValue>, 
/**
 * The place in `values` of the one shown in the interface language
 * (LG5): the value in it, else the English one, else the first. Null
 * when none reads as something.
 */
shown: number | null, 
/**
 * The place in `values` of the one with no language that is read as
 * English (#1307): with no value tagged English, the first untagged
 * that is not a term's text. It is shown and edited as the English
 * text, and tagged `en` only when it is written. Absent when there is
 * none.
 */
english?: number, };

export type LangValue = { 
/**
 * Its `lang` as the file has it, such as `en`, `ja` or `en-GB`; null
 * for a value with none, which is in no known language (LG8): read as
 * English where it is the text's `english`, else shown read-only.
 */
lang: string | null, text: string, };

export type PatternTopicTexts = { topic: PatternTopic, texts: LangText, };

export type ProposalChange = { 
/**
 * The command, as the session names it: `add`, `setText`, `remove`,
 * `move`, `challenge`, `addTerm` and the others of W1 to W46.
 */
command: string, 
/**
 * The kind of node an add or a challenge makes.
 */
kind: ElementKind | null, 
/**
 * The text a `setText` sets.
 */
field: TextField | null, 
/**
 * The topic of the pattern's description a `setPatternText` sets
 * (W77).
 */
patternTopic: PatternTopic | null, 
/**
 * What a `setEvidenceArtifact` sets: the name, the version, the date
 * (W53), the owner or the status (W112).
 */
artifactField: ArtifactField | null, 
/**
 * The ball a `setMultiplicity` sets; null for one it removes (W55).
 */
multiplicity: MultiplicityKind | null, 
/**
 * An `addAway` joins its away goal as context, not by support
 * (W60; GSN v3 §1:4.3.8). False for every other change.
 */
asContext: boolean, 
/**
 * A `setPackageDescription` sets the case's own description (W102),
 * as the case the proposal runs on holds it; false for a module or a
 * contract module, one an earlier change makes included, and for
 * every other change.
 */
theCase: boolean, 
/**
 * The words it writes, for the change in words to quote, in the order
 * of the command's fields: a node's or a term's text set, a term's name
 * and text, a category's name, a location of evidence, the name of the
 * package a confidence argument goes into, a module's name. Empty for a
 * change that writes none. A `usePattern`'s are its pattern's name,
 * identifier and version, a `removePattern`'s its copy's name and
 * version, each empty where there is none: they name the pattern in
 * the words and are not quoted; a `tagUntagged`'s its language tag,
 * which the words name (#1195); a `setDescriptionText`'s its text
 * then its place, and a `removeDescription`'s its place, as a number
 * (#1364).
 */
texts: Array<string>, 
/**
 * The `lang` of each of `texts`, in the same order, which the words
 * that quote it give it (WCAG 3.1.2, #1190): the language the command
 * writes it in, a name renamed in the language the rename leaves it
 * in. Null for a text in no language: an identifier, a version, a
 * date, a term's text, or a module's name added, which is written
 * untagged. A `removeDescription`'s place has that of `replaced`.
 */
textLanguages: Array<string | null>, 
/**
 * The text a line's description (W109), or a node's further one a
 * `setDescriptionText` names by its place (#1750), held in the
 * language it is set in, which the change replaces or, with an empty
 * text, removes; and that of the description a `removeDescription`
 * removes, as read in the interface's language: no diagram shows it.
 * Null where it held none, or where what the proposal was made on is
 * not known, and for every other change.
 */
replaced: string | null, 
/**
 * The nodes, lines, terms and other elements it names, in the order of
 * its fields: with an identifier and kind where the case, or the
 * proposal open, draws one as a node. An add names its parent alone
 * (none at the top level), not the package it goes into; a
 * `usePattern` the Goal it is used on alone, as an add does.
 */
elements: Array<ProblemElement>, 
/**
 * The elements it created, by SACM id: a later change that names one
 * names what the proposal adds, which the case does not draw.
 */
created: Array<string>, 
/**
 * What a `usePattern` writes into the case as its answers, for the
 * change in words to quote: the value of each parameter asked once,
 * as the command gives them. Empty for every other change.
 */
patternValues: Array<PatternValue>, 
/**
 * The instances of a `usePattern`'s solid balls, ball by ball, each
 * the values of its parameters, as the command gives them. Empty for
 * every other change.
 */
patternInstances: Array<Array<PatternValue>>, };

export type ProposalStatus = { "status": "open" } | { "status": "accepted", at: number, by: string | null, revision: number | null, } | { "status": "rejected", at: number, by: string | null, note: string | null, };

export type ProposalState = "current" | "stale";

export type ProposalHeld = { code: string, arguments: Array<string>, };

export type ProposalRenamed = { was: string, is: string, wasIdentifier: string | null, isIdentifier: string | null, };

export type Proposing = { revision: number, id: string, 
/**
 * The findings it answers.
 */
answers: Array<string>, 
/**
 * How many commands it holds.
 */
commands: number, 
/**
 * The nodes (by SACM id) and lines (by relationship id) it adds, and
 * those it changes, as the diagram shown draws them.
 */
added: Array<string>, changed: Array<string>, 
/**
 * The nodes it removes, as the case draws them.
 */
removed: Array<ProblemElement>, 
/**
 * The relationships it gives other premises that keep their
 * description, written for the premises they had (#945): by the
 * identifier of the node each is to, each once, as a removal's
 * `described`. What an agent's `propose` lists as AF-REVIEW-042
 * (`af_review::kept_descriptions`, #936).
 */
described: Array<string>, 
/**
 * Built on others (AU4): what they change, shown as theirs. Its own
 * changes above are against what they leave.
 */
after: ProposingAfter | null, };

export type ProposingAfter = { 
/**
 * The proposals, from the one built on none to the one it is built on.
 */
ids: Array<string>, added: Array<string>, changed: Array<string>, removed: Array<ProblemElement>, };

export type Agents = { 
/**
 * Agents (MCP) is on (DL5).
 */
on: boolean, 
/**
 * The link listens; false while it is off, or when it could not start.
 */
listening: boolean, 
/**
 * Why it could not start, as a code; null when it did, or is off.
 */
failed: string | null, 
/**
 * The questions waiting for the user, oldest first (DL6, DL7).
 */
asks: Array<AgentAsk>, 
/**
 * Each client that has called while the application runs (DL10).
 */
clients: Array<AgentClient>, 
/**
 * The clients always allowed to file (DL7).
 */
always: Array<string>, 
/**
 * What agents did on the user's active review request, once one
 * called for it; null before, and with no request (step 2 of
 * `docs/roadmap/review-progress.md`).
 */
activity: ReviewActivity | null, };

export type AgentAsk = { id: string, 
/**
 * The client, by MCP's `clientInfo.name`: what grants are kept by.
 * Nothing proves it.
 */
client: string, 
/**
 * Its `clientInfo.title`, meant for people, when it gives one: what
 * the question names it by.
 */
title: string | null, 
/**
 * Read the case, or file in its review.
 */
need: AgentNeed, 
/**
 * For `moreFindings`, how many findings the client had filed on the
 * case when it was asked (#1151); null for every other question.
 */
filed: number | null, 
/**
 * For `moreFindings`, the batch the user is asked to allow (#1151):
 * the cap when it was asked, what Allow grants; null for every other
 * question.
 */
batch: number | null, };

export type AgentNeed = "read" | "file" | "save" | "citedFiles" | "moreFindings";

export type AgentClient = { 
/**
 * By MCP's `clientInfo.name`: what grants are kept by.
 */
name: string, 
/**
 * Its `clientInfo.title`, when it gives one: what it is shown as.
 */
title: string | null, 
/**
 * It may read the case open, in some session.
 */
reads: boolean, 
/**
 * It may file in the case's review.
 */
files: boolean, 
/**
 * It may save the case and its review, in some session (SG7).
 */
saves: boolean, 
/**
 * It may read the files the case cites, in some session (#1025).
 */
citedFiles: boolean, 
/**
 * It may read the user's pattern library, in some session: the user
 * included it when they allowed reading (TP15, #900).
 */
library: boolean, 
/**
 * Its latest requests, most recent last: at most 20.
 */
requests: Array<AgentRequest>, };

export type AgentRequest = { tool: string, 
/**
 * Milliseconds since 1970.
 */
at: number, code: string | null, };

export type ReviewActivity = { 
/**
 * The request's short id: `R2`.
 */
request: string, 
/**
 * When the request was asked, in whole milliseconds since 1970: with
 * the id, which request this is, as a report opened in place of the
 * review can hold an earlier request of the same id.
 */
asked: number, 
/**
 * The client that called for it last, by MCP's `clientInfo.name`.
 */
client: string, 
/**
 * Its `clientInfo.title`, when it gives one: what it is shown as.
 */
title: string | null, 
/**
 * When the first call for it was made, in milliseconds since 1970.
 */
pickedUp: number, 
/**
 * When the last call for it was made, in milliseconds since 1970.
 */
last: number, 
/**
 * The SACM id of the last request node named by a packet, filing or file read.
 */
node: string | null, 
/**
 * How the last call indicated a cited file read for this node.
 */
reading: FileReading | null, 
/**
 * The SACM ids of the request's nodes agents are on, each once, by id:
 * those whose packet an agent was given, or that it read a file for or
 * filed on, until its session is heard to end or Agents (MCP) is turned
 * off. Several at once with `review_packets` or several agents. One may
 * be checked since. The desktop hears the end only of a session that
 * asked its user something (#1761): the page ends the others by time.
 */
nodes: Array<string>, };

export type FileReading = "requested" | "reported";

export type AgentFiled = { 
/**
 * The client as people are shown it: its title, else its name.
 */
client: string, 
/**
 * `finding`, `citation` (MF18), `noLongerApplies` for a finding an
 * agent said no longer applies (#832), `mark`, `challenged` for a node
 * challenged with nothing found (CR6), `proposal`, or
 * `amended` or `withdrawn` for a finding its agent amended or withdrew
 * (#997), or `suggestion` of a decision on a report a change affects
 * (WC11).
 */
kind: string, 
/**
 * The finding's or proposal's id, or the report's name for a
 * suggestion; null for a mark.
 */
id: string | null, 
/**
 * The node it is on, by its SACM id; null for a proposal, and for a
 * finding amended or withdrawn.
 */
node: string | null, };

export type AgentSaved = { 
/**
 * The client as people are shown it: its title, else its name.
 */
client: string, 
/**
 * The case's file name, when the case was written.
 */
case: string | null, 
/**
 * The review's report's file name, when the review was written.
 */
review: string | null, };

export type ReviewAsk = { 
/**
 * Its short id, `R1`, `R2`, …, as the Review tab shows it.
 */
id: string, scope: ReviewScope, 
/**
 * The SACM ids of the nodes to review, in the argument's order: for
 * an element and a branch, the element chosen first.
 */
nodes: Array<string>, 
/**
 * When the user asked, by the page's clock, in milliseconds since 1970.
 */
at: number, };

export type ReviewScope = "element" | "branch" | "case";

export type RequestKind = "review" | "challenge";

export type Doubt = "rebutting" | "undercutting" | "undermining";

export type ChallengeOutcome = "fixed" | "refuted" | "recorded" | "noLongerApplies";

export type ChallengeEnding = "fixed" | "refuted";

export type RecordResult = { "result": "recorded", revision: number, reviewRevision: number, counterGoal: string, counteredBy?: string, created: Array<string>, changed: Array<string>, deleted: Array<string>, } | { "result": "refused", code: string, arguments: Array<string>, };

export type ReviewRequestKept = { id: string, scope: ReviewScope, nodes: Array<string>, by: string | null, at: number, status: ReviewRequestStatus, 
/**
 * `challenge` for a challenge request (CR3 of the challenge round);
 * absent for a review request.
 */
kind?: RequestKind, };

export type ReviewRequestNode = { 
/**
 * Its SACM id.
 */
id: string, 
/**
 * The SCCG review profile of its role; null when it has none, as a
 * neutral node, or is gone: it is not reviewed.
 */
profile: string | null, 
/**
 * The ids of the profile's passes, in its order; empty for a profile
 * with none, which is checked at its first finding or mark.
 */
passes: Array<string>, 
/**
 * For a challenge request (CR6 of the challenge round): whether the
 * node is checked, marked as challenged with nothing found or
 * challenged by a finding filed since the request; absent for a
 * review request, whose nodes are checked by their passes, and for a
 * node whose profile has no SU.1, which is not challenged.
 */
challenged?: boolean, };

export type ReviewRequestStatus = { "status": "active" } | { "status": "withdrawn", at: number, } | { "status": "dismissed", at: number, } | { "status": "replaced", at: number, };

export type SvgExport = { scope: ExportScope, theme: ExportTheme, 
/**
 * The open case's file name, which the export is named after: `brake.svg`
 * for `brake.sacm.xmi`, as the review's report is named beside it.
 */
file: string, words: ExportWords, 
/**
 * The diagram shown split at the nodes the user picked, a file for
 * each fragment in one `.zip` (X2, DX7 to DX9); `None` for one file.
 */
split: ExportSplit | null, };

export type ExportScope = "shown" | "modules";

export type ExportTheme = "light" | "dark";

export type ExportWords = { 
/**
 * The title of the whole case's diagram: `{case}`, the case's name.
 */
caseTitle: string, 
/**
 * The title of an argument package's diagram: `{case}` and `{module}`.
 */
moduleTitle: string, 
/**
 * The description: `{goals}`, `{strategies}`, `{solutions}` and
 * `{undeveloped}`, the counts drawn, away elements left out.
 */
description: string, 
/**
 * The name of a case that has none.
 */
unnamedCase: string, 
/**
 * The name of an argument package that has none.
 */
unnamedModule: string, 
/**
 * The title of the whole case's architecture view (contracts plan
 * CA9): `{case}`.
 */
caseArchitectureTitle: string, 
/**
 * The title of a module of modules' architecture view: `{case}` and
 * `{module}`.
 */
moduleArchitectureTitle: string, 
/**
 * The description of an architecture view: `{modules}` and
 * `{contracts}`, the symbols drawn.
 */
architectureDescription: string, 
/**
 * What the file says of the faces it carries, before their licence (the
 * SIL Open Font License, in English as written): `{version}`, the
 * application's, and `{sans}`, `{sansJp}` and `{mono}`, the names the
 * faces are embedded as.
 */
notice: string, 
/**
 * The title of a fragment of a split diagram: `{title}`, the diagram's
 * title, and `{fragment}`, the fragment's name.
 */
fragmentTitle: string, 
/**
 * Between the names of the fragments an off-diagram decorator names,
 * when the node it is on is repeated in several.
 */
separator: string, };

export type ExportSplit = { 
/**
 * The name of the first fragment, which holds the top of the argument.
 */
first: string, cuts: Array<ExportCut>, };

export type ExportCut = { 
/**
 * The node's SACM id: a goal or a strategy another node supports.
 */
node: string, name: string, };

export type ExportSplitOffer = { stem: string, cuts: Array<string>, };

export type PageExport = { 
/**
 * The open case's file name, which the page is named after:
 * `brake.html` for `brake.sacm.xmi`.
 */
file: string, 
/**
 * The words the page holds, as an SVG's: its title, its description
 * and the notice of its faces.
 */
words: ExportWords, viewer: ExportViewer, 
/**
 * What readers can see (X4), as the dialog's checkboxes leave it.
 */
reading: PageReading, 
/**
 * The website kit in place of the page (X5): `<case>.zip` of the
 * viewer as a module, its data, its faces and its README; `viewer` is
 * then the module and its style. `None` for the page.
 */
kit: ExportKit | null, };

export type ExportViewer = { script: string, style: string, };

export type ExportKit = { readme: string, unopened: KitUnopened, };

export type KitUnopened = { 
/**
 * Why no diagram is shown.
 */
why: string, 
/**
 * How to see it on this computer: `command`, shown after it.
 */
serve: string, command: string, 
/**
 * What to open once the command runs.
 */
open: string, 
/**
 * The export to open from disk or send instead.
 */
instead: string, };

export type PageReading = { 
/**
 * Each node's description (its statement, T3) in the details.
 */
descriptions: boolean, 
/**
 * The terms of the glossary the diagram uses, as toggletips on the
 * terms and a list (L5).
 */
glossary: boolean, 
/**
 * Every argument package and contract module (R30) as a view of its
 * own, an away element's compartment opening its module (DX6, M1) and
 * a module or contract reference what it names.
 */
modules: boolean, 
/**
 * Each node's SACM class and assertion declaration.
 */
sacm: boolean, 
/**
 * Each piece of evidence's locations (X7, DX15), a web address a link.
 */
evidence: boolean, 
/**
 * The problem list's errors and warnings on their nodes, at the
 * revision exported (X7, DX16).
 */
problems: boolean, 
/**
 * The review's open findings on their nodes, with their guidelines and
 * without who filed them (X7, DX16).
 */
findings: boolean, };
