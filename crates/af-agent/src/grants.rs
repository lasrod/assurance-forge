//! What the user has let each agent do, in the application (milestone 5,
//! step 2; "Agents over MCP on the desktop" in `ARCHITECTURE.md`, DL6,
//! DL7, DL10, DL14).
//!
//! An agent reaches the case the application has open only once the user
//! grants it: reading per client and per case, filing per client, and
//! saving per client and per case (SG7 of the agent save plan), and reading
//! the files the case cites per client and per case (#1025). The first
//! call that needs a grant asks the user and is answered with the ask's id
//! (AF-MCP-004 to read, AF-MCP-009 to file, AF-MCP-032 to save, AF-MCP-036
//! to read a cited file); the agent
//! learns how the ask ended with `outcome`. **Not now** refuses
//! (AF-MCP-005; AF-MCP-045 for the cited files, which stops no review)
//! until the case is opened again. Saving is never allowed
//! **Always**: a grant that outlived the case would let a later
//! conversation write the user's files unasked. Nor is reading the files a
//! case cites: another case may cite other files.
//!
//! An agent's findings are counted per client, by its name, on the case
//! open (ASVS V2.4.1, #1151, the maintainer's decision of 13 December
//! 2026): every session of the client adds to one count, so a reconnect or
//! a new af-mcp process goes on with it. Once the client has filed as many
//! as the user's cap, the next is refused (AF-MCP-048) and the user is
//! asked whether it may file another batch of the same size
//! ([`Need::MoreFindings`]). **Go on** (any answer but **Not now**) allows
//! one more batch, then asks again; **Not now** refuses the client's later
//! findings (AF-MCP-049) until the case is closed or opened again. Reads are
//! not counted: they change nothing.
//!
//! The user's pattern library (TP15, #900) is read only when the user also
//! ticked **Include my pattern library** in the question to read: a grant
//! to read the case alone never shows it. The library's part lasts as the
//! reading it was given with, and the user can stop it apart from reading.
//!
//! A client is what MCP's `clientInfo` names it: nothing proves a name, so
//! **Always for this client** trusts that name and no more (DL7). A
//! session is one af-mcp process: **Once** lasts as long as it does, and goes
//! when its end is heard ([`Grants::session_ended`]).
//!
//! Pure: no clock, no storage. The shell gives the time, keeps what is
//! kept per user, and tells the user what is asked.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{Refusal, codes};

/// How many requests of each client the application lists (DL10).
pub const LOGGED: usize = 20;

/// How many questions of one client wait at once, its sessions together
/// (#1761): one more takes the oldest away. Most often one left by a session
/// that ended unheard. A session can have several, to read, file, save and
/// read files, so with many at work it can be one an agent waits on: that is
/// told `refused`, and asks again at its next call.
pub const WAITING_PER_CLIENT: usize = 16;

/// How many ended questions of one client are kept, the latest to end, for
/// `outcome` and `review_changes` (#1815). One goes sooner when the last of
/// its sessions is heard to end, as no other is told of it: these are most
/// often of sessions that ended unheard. More than can end at once, so an
/// answer just given is kept; one can still go before its agent asks, once
/// so many later ones of the same client's name have ended.
pub const ENDED_PER_CLIENT: usize = 64;
const _: () = assert!(ENDED_PER_CLIENT > WAITING_PER_CLIENT);

/// How many sessions one question names, the latest to ask: only
/// [`Need::MoreFindings`] has several, and one whose end was not heard would
/// stay among them (#1815).
pub const SESSIONS_PER_QUESTION: usize = 64;

/// How many findings an agent files on a case before the user is
/// asked whether it may file more, unless the user set another (#1151).
pub const FINDINGS_CAP: u32 = 50;

/// The fewest and the most the user can set the cap to (#1151).
pub const FINDINGS_CAP_MIN: u32 = 1;
pub const FINDINGS_CAP_MAX: u32 = 500;

/// What a call needs of the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Need {
    /// To read the case: every case tool.
    Read,
    /// To file findings, marks and proposals in its review.
    File,
    /// To save the case and its review, as the user's File ▸ Save does
    /// (SG6, SG7 of the agent save plan).
    Save,
    /// To read the files the case's Solutions and Contexts cite, inside
    /// the folders af-mcp was allowed (#1025).
    CitedFiles,
    /// To file another batch of findings, the client having filed as many
    /// as the cap on the case open (#1151): asked of the user, never granted by
    /// [`Grants::check`] beforehand.
    MoreFindings,
}

/// The user's answer to an ask (DL6, DL7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Answer {
    /// For this session of the client.
    Once,
    /// Reading: for every session of the client, while this case is open.
    WhileOpen,
    /// Filing: for the client, kept per user.
    Always,
    /// Refused until the case is opened again.
    NotNow,
}

/// How an ask ended, as `outcome` says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// The user has not answered yet.
    Waiting,
    Allowed,
    Refused,
}

/// A question to the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ask {
    /// `A1`, `A2`, …: what the agent's refusal names.
    pub id: String,
    pub client: String,
    /// The session that asked, for which **Once** is (#1735); for
    /// [`Need::MoreFindings`], each that did, its batch being the client's.
    pub sessions: Vec<String>,
    pub need: Need,
    pub outcome: Outcome,
    /// For [`Need::MoreFindings`], how many findings the client had filed
    /// on the case when it was asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filed: Option<u32>,
    /// For [`Need::MoreFindings`], how many it asked to file at once, the
    /// most of any call that waits on it (#1924).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// For [`Need::MoreFindings`], the batch the user is asked to allow:
    /// the cap when it was asked, which the question says and an answer
    /// that allows grants, whatever the cap is set to meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<u32>,
}

/// What one client filed on the case open, in all its sessions, counted
/// against the cap (#1151).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Batch {
    /// The findings it filed.
    filed: u32,
    /// How many it may have filed before it is asked again, once the user
    /// let it go on; until then, the cap.
    until: Option<u32>,
    /// The user answered Not now: its later findings are refused.
    refused: bool,
}

impl Batch {
    /// How many it may have filed before it is asked: the batch the user
    /// allowed, or the cap if that is higher.
    fn limit(&self, cap: u32) -> u32 {
        self.until.map_or(cap, |until| until.max(cap))
    }

    /// Whether `count` more findings stay within it.
    fn lets(&self, count: u32, cap: u32) -> bool {
        self.filed.saturating_add(count) <= self.limit(cap)
    }
}

/// One request of a client, as the application lists it (DL10): never the
/// case's text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Logged {
    pub tool: String,
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The refusal's code; `None` when answered.
    pub code: Option<String>,
}

/// A grant, to one session or every session of a client.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Grant {
    /// To this session (Once).
    Session(String),
    /// To every session (While this case is open; Always).
    Client,
    /// Refused until the case is opened again.
    Refused,
}

/// What the user has granted, asked and seen (DL6, DL7, DL10).
#[derive(Clone, Debug, Default)]
pub struct Grants {
    /// Reading, per client, for the case open now.
    read: BTreeMap<String, Vec<Grant>>,
    /// Filing, per client, for the case open now; and the clients always
    /// allowed to file, kept per user.
    file: BTreeMap<String, Vec<Grant>>,
    /// The user's pattern library, per client: given with reading, in the
    /// same question, only when the user included it (TP15, #900).
    library: BTreeMap<String, Vec<Grant>>,
    /// Saving, per client, for the case open now: never kept (SG7).
    save: BTreeMap<String, Vec<Grant>>,
    /// Reading the files the case cites, per client, for the case open
    /// now: never kept (#1025).
    cited: BTreeMap<String, Vec<Grant>>,
    always: BTreeSet<String>,
    /// The cap the user set (#1151); [`FINDINGS_CAP`] until they set one.
    findings_cap: Option<u32>,
    /// What each client filed on the case open, by its name (#1151).
    batches: BTreeMap<String, Batch>,
    /// The questions that wait, and those that ended, as long as they are
    /// kept ([`ENDED_PER_CLIENT`]).
    asks: Vec<Ask>,
    /// The ids of those that ended, per client, in the order they did.
    ended: BTreeMap<String, VecDeque<String>>,
    last_ask: u32,
    log: BTreeMap<String, VecDeque<Logged>>,
}

/// Whether `grants`, a client's of one kind, let it in some session.
fn holds(grants: Option<&Vec<Grant>>) -> bool {
    grants.is_some_and(|grants| !grants.contains(&Grant::Refused) && !grants.is_empty())
}

impl Grants {
    /// No grants, with `always` the clients always allowed to file.
    pub fn new(always: impl IntoIterator<Item = String>) -> Self {
        Self {
            always: always.into_iter().collect(),
            ..Self::default()
        }
    }

    /// The clients always allowed to file are `always`, as the shell keeps
    /// them. One taken out is withdrawn as [`Grants::withdraw_always`] does
    /// it, its grants to file on the case open with it (#1761): those, for
    /// the shell to log (SD13).
    pub fn set_always(&mut self, always: impl IntoIterator<Item = String>) -> Vec<String> {
        let always: BTreeSet<String> = always.into_iter().collect();
        let taken_out: Vec<String> = self.always.difference(&always).cloned().collect();
        for client in &taken_out {
            self.withdraw_always(client);
        }
        self.always = always;
        taken_out
    }

    /// The clients always allowed to file, for the shell to keep.
    pub fn always(&self) -> impl Iterator<Item = &str> {
        self.always.iter().map(String::as_str)
    }

    /// Whether `client`, in `session`, may do what `need` says: `Ok` when
    /// the user allowed it.
    ///
    /// # Errors
    ///
    /// AF-MCP-005 when the user answered **Not now** for the case open
    /// (AF-MCP-045 for reading a cited file);
    /// AF-MCP-004 (reading), AF-MCP-009 (filing), AF-MCP-032 (saving) or
    /// AF-MCP-036 (reading a cited file) with the ask's id when not yet
    /// answered: the ask is made, or the
    /// one waiting named again.
    pub fn check(&mut self, client: &str, session: &str, need: Need) -> Result<(), Refusal> {
        if need == Need::MoreFindings {
            return self.may_file_finding(client, session);
        }
        if need == Need::File && self.always.contains(client) {
            return Ok(());
        }
        let grants = match need {
            Need::Read => self.read.get(client),
            Need::File => self.file.get(client),
            Need::Save => self.save.get(client),
            Need::CitedFiles => self.cited.get(client),
            Need::MoreFindings => None,
        };
        if grants.is_some_and(|grants| grants.contains(&Grant::Refused)) {
            // The cited files refused stop no review: a code of their own.
            let code = if need == Need::CitedFiles {
                codes::CITED_NOT_NOW
            } else {
                codes::NOT_NOW
            };
            return Err(Refusal::new(code, Vec::new()));
        }
        if grants.is_some_and(|grants| {
            grants.iter().any(|grant| match grant {
                Grant::Client => true,
                Grant::Session(given) => given == session,
                Grant::Refused => false,
            })
        }) {
            return Ok(());
        }
        let code = match need {
            Need::Read => codes::ASKED_TO_READ,
            Need::File => codes::ASKED_TO_FILE,
            Need::Save => codes::ASKED_TO_SAVE,
            Need::CitedFiles => codes::ASKED_TO_READ_FILES,
            Need::MoreFindings => codes::FINDINGS_BATCH,
        };
        // One question per session and need: handed to another session that
        // asks while it waits, **Once** would let in one the user was not
        // told of (#1735).
        if let Some(waiting) = self.asks.iter().find(|ask| {
            ask.client == client
                && ask.need == need
                && ask.outcome == Outcome::Waiting
                && ask.sessions.iter().any(|given| given == session)
        }) {
            return Err(Refusal::new(code, vec![waiting.id.clone()]));
        }
        self.make_room(client);
        self.last_ask += 1;
        let id = format!("A{}", self.last_ask);
        self.asks.push(Ask {
            id: id.clone(),
            client: client.to_owned(),
            sessions: vec![session.to_owned()],
            need,
            outcome: Outcome::Waiting,
            filed: None,
            count: None,
            batch: None,
        });
        Err(Refusal::new(code, vec![id]))
    }

    /// Takes away the oldest questions of `client` that wait, until one more
    /// is no more than [`WAITING_PER_CLIENT`]: refused, as a question is
    /// when the case changes, so an agent that still waits asks again.
    fn make_room(&mut self, client: &str) {
        let mut waiting: Vec<&mut Ask> = self
            .asks
            .iter_mut()
            .filter(|ask| ask.client == client && ask.outcome == Outcome::Waiting)
            .collect();
        let over = (waiting.len() + 1).saturating_sub(WAITING_PER_CLIENT);
        for ask in waiting.iter_mut().take(over) {
            ask.outcome = Outcome::Refused;
        }
        self.forget_old();
    }

    /// Drops the questions that ended longest ago, but for the last
    /// [`ENDED_PER_CLIENT`] of each client: called wherever one ends.
    fn forget_old(&mut self) {
        for ask in &self.asks {
            if ask.outcome == Outcome::Waiting {
                continue;
            }
            let ended = self.ended.entry(ask.client.clone()).or_default();
            if !ended.contains(&ask.id) {
                ended.push_back(ask.id.clone());
            }
        }
        for ended in self.ended.values_mut() {
            while ended.len() > ENDED_PER_CLIENT {
                let oldest = ended.pop_front();
                self.asks.retain(|ask| Some(&ask.id) != oldest.as_ref());
            }
        }
    }

    /// The session `session` ended (#1761): the questions it alone waited on
    /// are withdrawn, as no one is there for the answer, and how those that
    /// ended before did is dropped (#1815). One withdrawn is still told to
    /// it: the browser can only guess that a session ended (WL8), and an
    /// agent that waits is then to ask again. One that other sessions asked
    /// too, [`Need::MoreFindings`], stays for them. What was granted to it
    /// alone (**Once**) goes with it, the library too (decided by the
    /// maintainer on 27 December 2026, #1815); what every session of the
    /// client has, a **Not now** and the count of its findings stay. Whether a
    /// question that waits or a grant changed.
    pub fn session_ended(&mut self, session: &str) -> bool {
        let mut changed = false;
        for grants in [
            &mut self.read,
            &mut self.file,
            &mut self.library,
            &mut self.save,
            &mut self.cited,
        ] {
            grants.retain(|_, given| {
                let before = given.len();
                given.retain(|grant| !matches!(grant, Grant::Session(its) if its == session));
                changed |= given.len() < before;
                !given.is_empty()
            });
        }
        let ended = &mut self.ended;
        self.asks.retain_mut(|ask| {
            if !ask.sessions.iter().any(|given| given == session) {
                return true;
            }
            if ask.outcome == Outcome::Waiting {
                changed = true;
                if ask.sessions.len() == 1 {
                    ask.outcome = Outcome::Refused;
                    return true;
                }
            }
            ask.sessions.retain(|given| given != session);
            if ask.sessions.is_empty()
                && let Some(ended) = ended.get_mut(&ask.client)
            {
                ended.retain(|id| *id != ask.id);
            }
            !ask.sessions.is_empty()
        });
        self.ended.retain(|_, ended| !ended.is_empty());
        self.forget_old();
        changed
    }

    /// The cap the user set in the Agents (MCP) dialog (#1151), kept within
    /// [`FINDINGS_CAP_MIN`] and [`FINDINGS_CAP_MAX`]. It holds from the next
    /// finding: a client past a lowered cap is asked at its next, but a
    /// batch the user allowed runs out first; a client waiting on a question
    /// whose findings a raised cap holds, all it asked to file at once, is
    /// allowed, its question answered so. The questions it answered, for the
    /// shell to log as grants (SD13).
    pub fn set_findings_cap(&mut self, cap: u32) -> Vec<Ask> {
        self.findings_cap = Some(cap.clamp(FINDINGS_CAP_MIN, FINDINGS_CAP_MAX));
        let cap = self.findings_cap();
        let batches = &self.batches;
        let mut answered = Vec::new();
        for ask in &mut self.asks {
            if ask.need == Need::MoreFindings
                && ask.outcome == Outcome::Waiting
                && batches
                    .get(&ask.client)
                    .is_some_and(|batch| batch.lets(ask.count.unwrap_or(1), cap))
            {
                ask.outcome = Outcome::Allowed;
                answered.push(ask.clone());
            }
        }
        self.forget_old();
        answered
    }

    /// The cap: as set, else [`FINDINGS_CAP`].
    pub fn findings_cap(&self) -> u32 {
        self.findings_cap.unwrap_or(FINDINGS_CAP)
    }

    /// Whether `client`, in `session`, may file another finding on the case
    /// open (#1151): `Ok` while the client, in all its sessions, has filed
    /// fewer than its batch allows.
    ///
    /// # Errors
    ///
    /// AF-MCP-049 once the user answered Not now for the client;
    /// AF-MCP-048 with the ask's id and the number filed once it filed as
    /// many as it may: the user is asked, or the ask waiting named again,
    /// handed to this session too.
    pub fn may_file_finding(&mut self, client: &str, session: &str) -> Result<(), Refusal> {
        self.may_file_findings(client, session, 1)
    }

    /// [`Grants::may_file_finding`] for the `count` findings of one node,
    /// filed all or none (#1924): `Ok` while they stay within the batch.
    ///
    /// # Errors
    ///
    /// As [`Grants::may_file_finding`], the user asked before the batch is
    /// passed; AF-MCP-054 (`count`, the cap) for more than a whole batch,
    /// which no answer of the user's would let in at once.
    pub fn may_file_findings(
        &mut self,
        client: &str,
        session: &str,
        count: u32,
    ) -> Result<(), Refusal> {
        let cap = self.findings_cap();
        let batch = self.batches.entry(client.to_owned()).or_default();
        if batch.refused {
            return Err(Refusal::new(codes::FINDINGS_NOT_NOW, Vec::new()));
        }
        if batch.lets(count, cap) {
            return Ok(());
        }
        if count > cap {
            return Err(Refusal::new(
                codes::OVER_A_BATCH,
                vec![count.to_string(), cap.to_string()],
            ));
        }
        let filed = batch.filed;
        let arguments = |id: &str| vec![id.to_owned(), filed.to_string()];
        // One question per client: its batch is its sessions' together,
        // and the answer is told to each that asked.
        if let Some(waiting) = self.asks.iter_mut().find(|ask| {
            ask.need == Need::MoreFindings
                && ask.outcome == Outcome::Waiting
                && ask.client == client
        }) {
            // Last, as the latest to ask.
            waiting.sessions.retain(|given| given != session);
            if waiting.sessions.len() == SESSIONS_PER_QUESTION {
                waiting.sessions.remove(0);
            }
            waiting.sessions.push(session.to_owned());
            waiting.count = waiting.count.max(Some(count));
            return Err(Refusal::new(codes::FINDINGS_BATCH, arguments(&waiting.id)));
        }
        self.make_room(client);
        self.last_ask += 1;
        let id = format!("A{}", self.last_ask);
        self.asks.push(Ask {
            id: id.clone(),
            client: client.to_owned(),
            sessions: vec![session.to_owned()],
            need: Need::MoreFindings,
            outcome: Outcome::Waiting,
            filed: Some(filed),
            count: Some(count),
            batch: Some(cap),
        });
        Err(Refusal::new(codes::FINDINGS_BATCH, arguments(&id)))
    }

    /// `client` filed a finding on the case open (#1151), in any session.
    pub fn filed_finding(&mut self, client: &str) {
        self.filed_findings(client, 1);
    }

    /// `client` filed `count` findings, as [`Grants::filed_finding`].
    pub fn filed_findings(&mut self, client: &str, count: u32) {
        let batch = self.batches.entry(client.to_owned()).or_default();
        batch.filed = batch.filed.saturating_add(count);
    }

    /// The user's `answer` to the ask `id`: **Once** is for the session that
    /// asked. Any other is for the client, so it answers the same question of
    /// its other sessions too. Gives the asks answered, `id`'s first, for the
    /// shell to log (SD13). **Always** is for filing and **While this case is open**
    /// for reading, saving and reading cited files; either other way is
    /// taken as for every session of the client while the case is open, so
    /// saving and reading cited files are never kept past the case (SG7,
    /// #1025).
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or answered already.
    pub fn answer(&mut self, id: &str, answer: Answer) -> Result<Vec<Ask>, Refusal> {
        self.answer_with_library(id, answer, false)
    }

    /// The user's `answer` to the ask `id`, as [`Grants::answer`], with
    /// `library` whether they included their pattern library (TP15, #900).
    /// Only a question to read that is allowed gives it, for as long and as
    /// many sessions as the reading.
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or answered already.
    pub fn answer_with_library(
        &mut self,
        id: &str,
        answer: Answer,
        library: bool,
    ) -> Result<Vec<Ask>, Refusal> {
        let answered = self.take_answer(id, answer, library);
        self.forget_old();
        answered
    }

    fn take_answer(
        &mut self,
        id: &str,
        answer: Answer,
        library: bool,
    ) -> Result<Vec<Ask>, Refusal> {
        let ask = self
            .asks
            .iter_mut()
            .find(|ask| ask.id == id && ask.outcome == Outcome::Waiting)
            .ok_or_else(|| Refusal::new(codes::ARGUMENT, vec!["request".to_owned()]))?;
        // Another batch, or none (#1151): of the client, never a grant that
        // lasts past the case. Go on is the batch the question said.
        if ask.need == Need::MoreFindings {
            let refused = answer == Answer::NotNow;
            ask.outcome = if refused {
                Outcome::Refused
            } else {
                Outcome::Allowed
            };
            let cap = ask
                .batch
                .unwrap_or_else(|| self.findings_cap.unwrap_or(FINDINGS_CAP));
            let batch = self.batches.entry(ask.client.clone()).or_default();
            if refused {
                batch.refused = true;
            } else {
                batch.until = Some(batch.filed + cap);
            }
            return Ok(vec![ask.clone()]);
        }
        let given: Vec<Grant> = match answer {
            Answer::Once => ask.sessions.iter().cloned().map(Grant::Session).collect(),
            Answer::WhileOpen => vec![Grant::Client],
            Answer::Always => {
                if ask.need == Need::File {
                    self.always.insert(ask.client.clone());
                }
                vec![Grant::Client]
            }
            Answer::NotNow => vec![Grant::Refused],
        };
        ask.outcome = if given.contains(&Grant::Refused) {
            Outcome::Refused
        } else {
            Outcome::Allowed
        };
        if library && ask.need == Need::Read && ask.outcome == Outcome::Allowed {
            self.library
                .entry(ask.client.clone())
                .or_default()
                .extend(given.iter().cloned());
        }
        let grants = match ask.need {
            Need::Read => &mut self.read,
            Need::File => &mut self.file,
            Need::Save => &mut self.save,
            Need::CitedFiles => &mut self.cited,
            // Answered above.
            Need::MoreFindings => return Ok(vec![ask.clone()]),
        };
        grants.entry(ask.client.clone()).or_default().extend(given);
        let mut answered = vec![ask.clone()];
        if answer != Answer::Once {
            let (client, need, outcome) = (ask.client.clone(), ask.need, ask.outcome);
            for other in self.asks.iter_mut().filter(|other| {
                other.client == client && other.need == need && other.outcome == Outcome::Waiting
            }) {
                other.outcome = outcome;
                answered.push(other.clone());
            }
        }
        Ok(answered)
    }

    /// How the ask `id` ended, told to `client` in `session` only if it
    /// was handed the ask: not another client's, nor an id of an earlier
    /// run of the application.
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or not this one's, or
    /// one that ended too long ago ([`ENDED_PER_CLIENT`]).
    pub fn outcome(&self, id: &str, client: &str, session: &str) -> Result<Outcome, Refusal> {
        self.asks
            .iter()
            .find(|ask| {
                ask.id == id
                    && ask.client == client
                    && ask.sessions.iter().any(|given| given == session)
            })
            .map(|ask| ask.outcome)
            .ok_or_else(|| Refusal::new(codes::ARGUMENT, vec!["request".to_owned()]))
    }

    /// Every ask kept, answered or not, oldest first: what `review_changes`
    /// reads for the questions answered since (AU7).
    pub fn asks(&self) -> &[Ask] {
        &self.asks
    }

    /// The number of the last ask (`A3` is 3), 0 before any: the asks
    /// after it are asked later.
    pub fn last_ask(&self) -> u32 {
        self.last_ask
    }

    /// The asks the user has not answered, oldest first.
    pub fn waiting(&self) -> impl Iterator<Item = &Ask> {
        self.asks
            .iter()
            .filter(|ask| ask.outcome == Outcome::Waiting)
    }

    /// Whether `client`, in `session`, may read the case now: what `status`
    /// may say of it.
    pub fn reads(&self, client: &str, session: &str) -> bool {
        self.read.get(client).is_some_and(|grants| {
            !grants.contains(&Grant::Refused)
                && grants.iter().any(|grant| match grant {
                    Grant::Client => true,
                    Grant::Session(given) => given == session,
                    Grant::Refused => false,
                })
        })
    }

    /// Whether `client`, in `session`, may read the user's pattern library
    /// now: it may read the case, the user included the library when they
    /// allowed it, and has not stopped it since (TP15, #900).
    pub fn reads_library(&self, client: &str, session: &str) -> bool {
        self.reads(client, session)
            && self.library.get(client).is_some_and(|grants| {
                grants.iter().any(|grant| match grant {
                    Grant::Client => true,
                    Grant::Session(given) => given == session,
                    Grant::Refused => false,
                })
            })
    }

    /// Whether `client`, in some session, may read the user's pattern
    /// library: what the application shows of it.
    pub fn shares_library(&self, client: &str) -> bool {
        self.granted(client).0
            && self
                .library
                .get(client)
                .is_some_and(|grants| !grants.is_empty())
    }

    /// The user stopped sharing their pattern library with `client`, in
    /// every session; reading the case stays. Whether it was shared.
    pub fn withdraw_library(&mut self, client: &str) -> bool {
        self.library
            .remove(client)
            .is_some_and(|grants| !grants.is_empty())
    }

    /// The user withdrew **Always** from `client` (#1280): it is no longer
    /// kept, and its grants to file on the case open go with it, those for
    /// one session too, so every session of it is asked at its next filing.
    /// A **Not now** stays. Whether it was always allowed: a client that
    /// was not keeps what it holds.
    pub fn withdraw_always(&mut self, client: &str) -> bool {
        if !self.always.remove(client) {
            return false;
        }
        if let Some(grants) = self.file.get_mut(client) {
            grants.retain(|grant| *grant == Grant::Refused);
            if grants.is_empty() {
                self.file.remove(client);
            }
        }
        true
    }

    /// What `client` may do, in some session: reading, filing. Filing, as
    /// saving and reading the cited files, only while it may read, which
    /// every such call needs first, **Always** too.
    pub fn granted(&self, client: &str) -> (bool, bool) {
        let reads = holds(self.read.get(client));
        let files = self.always.contains(client) || holds(self.file.get(client));
        (reads, reads && files)
    }

    /// Whether `client`, in some session, may save: what the application
    /// shows of it (DL10).
    pub fn saves(&self, client: &str) -> bool {
        self.granted(client).0 && holds(self.save.get(client))
    }

    /// Whether `client`, in some session, may read the files the case cites:
    /// what the application shows of it (DL10).
    pub fn reads_cited(&self, client: &str) -> bool {
        self.granted(client).0 && holds(self.cited.get(client))
    }

    /// The case open changed: grants and refusals for the case go, the
    /// library's with the reading it was given with, saving and reading
    /// cited files, as do the asks not answered and what each client filed
    /// and a Not now to more findings (#1151); filing allowed always stays
    /// (DL6, DL7, SG7, #1025).
    pub fn case_changed(&mut self) {
        self.read.clear();
        self.file.clear();
        self.library.clear();
        self.save.clear();
        self.cited.clear();
        self.batches.clear();
        self.end_waiting();
    }

    /// The questions waiting are refused: there is no answer to come.
    fn end_waiting(&mut self) {
        for ask in &mut self.asks {
            if ask.outcome == Outcome::Waiting {
                ask.outcome = Outcome::Refused;
            }
        }
        self.forget_old();
    }

    /// Agents (MCP) turned off (DL5): everything granted for the case goes,
    /// another batch of findings among it, and the questions waiting. A
    /// **Not now** and the count of what each client filed stay, as they
    /// last until the case is closed or opened again (DL6, DL7, DL23,
    /// #1761): turned on again, a client is not asked for anew.
    pub fn turned_off(&mut self) {
        for grants in [
            &mut self.read,
            &mut self.file,
            &mut self.save,
            &mut self.cited,
        ] {
            grants.retain(|_, given| {
                given.retain(|grant| *grant == Grant::Refused);
                !given.is_empty()
            });
        }
        self.library.clear();
        for batch in self.batches.values_mut() {
            batch.until = None;
        }
        self.end_waiting();
    }

    /// Records a request of `client`, answered or refused with `code`.
    pub fn record(&mut self, client: &str, tool: &str, at: f64, code: Option<&str>) {
        let log = self.log.entry(client.to_owned()).or_default();
        log.push_back(Logged {
            tool: tool.to_owned(),
            at,
            code: code.map(str::to_owned),
        });
        while log.len() > LOGGED {
            log.pop_front();
        }
    }

    /// The clients that have called, or may do something with the case open
    /// (DL10), by name, each with its latest requests, most recent last. One
    /// whose calls are not recorded, as a poll that asked to read, has none.
    /// Whatever a client may do, it may read ([`Grants::granted`]).
    pub fn clients(&self) -> impl Iterator<Item = (&str, &VecDeque<Logged>)> {
        static NONE: VecDeque<Logged> = VecDeque::new();
        let allowed = self.read.keys().filter(|client| self.granted(client).0);
        let names: BTreeSet<&String> = self.log.keys().chain(allowed).collect();
        names
            .into_iter()
            .map(|client| (client.as_str(), self.log.get(client).unwrap_or(&NONE)))
    }
}
