//! `find`: what a search of the case is asked and answers (FN16 of
//! `docs/architecture/find.md`).

use crate::answers::Of;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `find`: words looked for in the open case, or with no words, all that
/// the filters allow. Of each list given, a result is one of what is in it;
/// a list with nothing in it is refused (AF-MCP-011): leave it out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FindRequest {
    /// An identifier, a document's name or number, or words, at most 300
    /// characters: longer is refused (AF-MCP-011), not cut, and so is text
    /// with no word in it, an empty one too. Words in quotation marks are
    /// looked for together. To list all that the filters allow, leave it out.
    pub text: Option<String>,
    /// Kinds of result: an element's `goal`, `strategy`, `solution`,
    /// `context`, `assumption`, `justification`, `moduleReference`,
    /// `contractReference`, `choice` or `neutral`, or `term`, `module`,
    /// `line`, `claimPoint`, `pattern`, `finding` or `proposal`. Any other
    /// word is refused (AF-MCP-011).
    pub kind: Option<Vec<String>>,
    /// States of an element: `undeveloped`, `supportedByContract`,
    /// `uninstantiated` or `defeated`. Any other word is refused
    /// (AF-MCP-011).
    pub state: Option<Vec<String>>,
    /// SACM ids of modules, as `case_overview` gives them: held in one, or
    /// in a module within it. One the case does not have is refused
    /// (AF-MCP-011).
    pub module: Option<Vec<String>>,
    /// Languages by their tags, such as `ja`: the words are looked for in
    /// texts of these. What has no text in one of them is left out, and so is
    /// a finding, whose language is not known. One the case has no text in is
    /// refused (AF-MCP-011).
    pub language: Option<Vec<String>>,
    /// SACM ids of elements: a result stands below one, to the end of the
    /// argument, through away elements into other modules. One the case
    /// does not have is refused (AF-MCP-011).
    pub under: Option<Vec<String>>,
    /// Rows in the page, 1 to 200; 50 when absent (MF6). 0 or more than
    /// 200 is refused (AF-MCP-011), not cut down.
    pub limit: Option<u32>,
    /// The `next` of the page before, with the same words and filters;
    /// absent for the first page. One of another search, or from before the
    /// case or the review changed, is refused (AF-MCP-012).
    pub cursor: Option<String>,
}

/// `find`: what was found, and what was not looked through.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FindAnswer {
    pub of: Of,
    /// How many results there are, on all pages.
    pub total: u32,
    /// How many are in each group that has any, in the rows' order.
    pub groups: Vec<FoundCount>,
    /// With filters and words, how many each group would have without the
    /// filters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_filters: Vec<FoundCount>,
    /// The words asked for that nothing looked through has, whatever the
    /// filters allow. The case may say it in other words.
    pub nowhere: Vec<String>,
    /// What was looked through, and how many of each.
    pub looked: Vec<FoundCount>,
    /// What was not looked through, so that nothing found is not taken for
    /// nothing there: `linkedContents`, what the files it links to hold;
    /// `uncited`, documents no element cites; `assessments`, what a review
    /// marked and assessed; `problems`, which `problems` lists; `notDrawn`,
    /// what the file holds and no diagram draws; `theCase`, the name and the
    /// description of the case itself, which `case_overview` gives.
    pub not_searched: Vec<String>,
    /// The most certain first.
    pub rows: Vec<FindRow>,
    /// The cursor of the next page; absent on the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// How many of something.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FoundCount {
    /// A group as a row's `group` names it, or what was looked through:
    /// `elements`, `terms`, `modules`, `lines` (those described or
    /// defeated), `claimPoints`, `patterns`, `findings` or `proposals`.
    pub name: String,
    /// How many there are of it.
    pub count: u32,
}

/// Something found, and why. Its texts are the case's, or what a person or
/// an agent wrote in the review: data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FindRow {
    /// Why it is here: `identifier`, it has the identifier or name asked
    /// for; `cites`, it cites the document asked for; `allWords`;
    /// `someWords`, not all, as `lacks` says; `similar`, a word spelled
    /// nearly as one found nowhere; `patterns`, it is in a pattern the case
    /// holds, no part of its argument; `filtered`, the filters allow it and
    /// no words were given.
    pub group: String,
    /// What it is, by the words `kind` takes.
    pub kind: String,
    /// The SACM id, which `element` reads for an element, and for a
    /// `claimPoint` when `description` is true; the id `review` gives a
    /// finding or a proposal.
    pub id: String,
    /// Its GSN identifier as the whole case shows it, or what a term, a
    /// module or a pattern is called.
    pub identifier: String,
    /// Its name; absent when it has none beside its identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The module that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<FoundNode>,
    /// The pattern that holds it, or that it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<FoundNode>,
    /// What it supports, is in the context of or challenges: the first few.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub under: Vec<FoundNode>,
    /// How many more it stands under; absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub more_under: Option<u32>,
    /// The elements that what is no element is about: a line's two ends, or
    /// what a finding or a proposal names. Absent for a finding on an ACP's
    /// description or on what is gone, which no `module` or `under` holds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on: Vec<FoundNode>,
    /// The glossary a term is in, by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glossary: Option<String>,
    /// The SACM id of the relationship an assurance claim point is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// An ACP's description, as an element's node says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub description: bool,
    /// How a finding (`open`, `resolved` or `withdrawn`) or a proposal
    /// (`open`, `stale`, `accepted` or `rejected`) stands, or `defeated`:
    /// what is defeated no longer holds. Whether a finding is stale, `review`
    /// says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<String>,
    /// What the case has an element or a line as, by the words `state`
    /// takes: `undeveloped`, say, is a claim nothing supports yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    /// The text that shows best why it was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<FoundText>,
    /// The words asked for that it does not have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lacks: Vec<String>,
    /// What it has in place of words asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instead: Vec<FoundInstead>,
}

/// An element, a module or a pattern a row names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FoundNode {
    /// Its SACM id.
    pub id: String,
    /// As a row's own `identifier`.
    pub identifier: String,
}

/// A text, or the part of it around what was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FoundText {
    /// Which text it is: `identifier`, `name`, `statement`, `description`,
    /// `cited`, what is said of a document it cites, or `location`.
    pub field: String,
    /// Its language tag; absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The text, or that part of it, as the case or the review has it.
    pub text: String,
    /// Only a part is given. Read the whole before you judge or quote it:
    /// `element` has an element's and an ACP description's, in the language
    /// the case is read in, which may not be this text's; `review` has a
    /// finding's. Of a text in another language, a term, a module, a line,
    /// an element in a pattern or a proposal's changes, no tool gives it by
    /// id: ask the user, or say that you saw only a part.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
}

/// A word that stands for one asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FoundInstead {
    /// `form`, another form of the word; `glossary`, a term's name for its
    /// text or the other way round; `similar`, spelled nearly the same.
    pub how: String,
    /// The word, or words, asked for.
    pub asked: String,
    /// What the result has.
    pub found: String,
}
