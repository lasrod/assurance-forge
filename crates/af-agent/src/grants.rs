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
//! The user's pattern library (TP15, #900) is read only when the user also
//! ticked **Include my pattern library** in the question to read: a grant
//! to read the case alone never shows it. The library's part lasts as the
//! reading it was given with, and the user can stop it apart from reading.
//!
//! A client is what MCP's `clientInfo` names it: nothing proves a name, so
//! **Always for this client** trusts that name and no more (DL7). A
//! session is one af-mcp process: **Once** lasts as long as it does.
//!
//! Pure: no clock, no storage. The shell gives the time, keeps what is
//! kept per user, and tells the user what is asked.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{Refusal, codes};

/// How many requests of each client the application lists (DL10).
pub const LOGGED: usize = 20;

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
    /// The sessions it was handed to: **Once** is for them.
    pub sessions: Vec<String>,
    pub need: Need,
    pub outcome: Outcome,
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
    asks: Vec<Ask>,
    last_ask: u32,
    log: BTreeMap<String, VecDeque<Logged>>,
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
    /// them.
    pub fn set_always(&mut self, always: impl IntoIterator<Item = String>) {
        self.always = always.into_iter().collect();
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
        if need == Need::File && self.always.contains(client) {
            return Ok(());
        }
        let grants = match need {
            Need::Read => self.read.get(client),
            Need::File => self.file.get(client),
            Need::Save => self.save.get(client),
            Need::CitedFiles => self.cited.get(client),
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
        };
        // One question per client and need: a session that asks while it
        // waits is handed it too, and its answer is for each of them.
        if let Some(waiting) = self
            .asks
            .iter_mut()
            .find(|ask| ask.client == client && ask.need == need && ask.outcome == Outcome::Waiting)
        {
            if !waiting.sessions.iter().any(|given| given == session) {
                waiting.sessions.push(session.to_owned());
            }
            return Err(Refusal::new(code, vec![waiting.id.clone()]));
        }
        self.last_ask += 1;
        let id = format!("A{}", self.last_ask);
        self.asks.push(Ask {
            id: id.clone(),
            client: client.to_owned(),
            sessions: vec![session.to_owned()],
            need,
            outcome: Outcome::Waiting,
        });
        Err(Refusal::new(code, vec![id]))
    }

    /// The user's `answer` to the ask `id`: **Once** is for the sessions it
    /// was handed to. **Always** is for filing and **While this case is open**
    /// for reading, saving and reading cited files; either other way is
    /// taken as for every session of the client while the case is open, so
    /// saving and reading cited files are never kept past the case (SG7,
    /// #1025).
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or answered already.
    pub fn answer(&mut self, id: &str, answer: Answer) -> Result<(), Refusal> {
        self.answer_with_library(id, answer, false)
    }

    /// The user's `answer` to the ask `id`, as [`Grants::answer`], with
    /// `library` whether they included their pattern library (TP15, #900).
    /// Only a question to read that is allowed gives it, for the same
    /// sessions as the reading.
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or answered already.
    pub fn answer_with_library(
        &mut self,
        id: &str,
        answer: Answer,
        library: bool,
    ) -> Result<(), Refusal> {
        let ask = self
            .asks
            .iter_mut()
            .find(|ask| ask.id == id && ask.outcome == Outcome::Waiting)
            .ok_or_else(|| Refusal::new(codes::ARGUMENT, vec!["request".to_owned()]))?;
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
        };
        grants.entry(ask.client.clone()).or_default().extend(given);
        Ok(())
    }

    /// How the ask `id` ended, told to `client` in `session` only if it
    /// was handed the ask: not another client's, nor an id of an earlier
    /// run of the application.
    ///
    /// # Errors
    ///
    /// AF-MCP-011 (`request`) for an ask there is not, or not this one's.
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

    /// Every ask, answered or not, oldest first: what `review_changes`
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

    /// What `client` holds, in some session: reading, filing.
    pub fn granted(&self, client: &str) -> (bool, bool) {
        let holds = |grants: Option<&Vec<Grant>>| {
            grants.is_some_and(|grants| !grants.contains(&Grant::Refused) && !grants.is_empty())
        };
        (
            holds(self.read.get(client)),
            self.always.contains(client) || holds(self.file.get(client)),
        )
    }

    /// Whether `client`, in some session, may save: what the application
    /// shows of it (DL10).
    pub fn saves(&self, client: &str) -> bool {
        self.save
            .get(client)
            .is_some_and(|grants| !grants.contains(&Grant::Refused) && !grants.is_empty())
    }

    /// The case open changed: grants and refusals for the case go, the
    /// library's with the reading it was given with, saving and reading
    /// cited files, as do the asks not answered; filing allowed always
    /// stays (DL6, DL7, SG7, #1025).
    pub fn case_changed(&mut self) {
        self.read.clear();
        self.file.clear();
        self.library.clear();
        self.save.clear();
        self.cited.clear();
        for ask in &mut self.asks {
            if ask.outcome == Outcome::Waiting {
                ask.outcome = Outcome::Refused;
            }
        }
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

    /// The clients that have called, each with its latest requests, most
    /// recent last.
    pub fn clients(&self) -> impl Iterator<Item = (&str, &VecDeque<Logged>)> {
        self.log.iter().map(|(client, log)| (client.as_str(), log))
    }
}
