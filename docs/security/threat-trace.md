# From each threat to what answers it

G1.9 of the [security case](../assurance/security-1-0.sacm) says that every threat
in the [threat model](threat-model.md) is answered by a control or accepted in
writing. This page follows each threat to the goals that argue it, so that a
reader can see which are not (#1915).

**It is a proposal, not a completed review.** An AI agent wrote it on
30 December 2026, from the threat model and the case at `dff578754`, and brought
it in line with the changes the maintainer accepted that day and the next. No person has judged
the trace yet, so G1.9 stays undeveloped. A threat nobody has thought of is
not here either: that is G1.1.5.

The form follows Common Criteria, CC:2022 Part 3: a threat has an agent, an asset
and an adverse action (ASE_SPD.1.2C), and each objective is traced to the threats
it counters (ASE_OBJ.2.2C and 2.3C). [What is used of Common Criteria](common-criteria.md)
says how far that goes. The adverse action, the controls and their tests are in
the threat's own row of the threat model.

## The result

Of the 81 threats, 52 are argued by the case, 6 are accepted in writing and
23 have a gap. *Argued* means that the case has goals with evidence for it, not
that a person has found them enough; the last column says what a goal leaves out.

**Five threats had no goal in the case**: PG3, HO4, EX3, EX4 and RL2. Each has one
since 30 December 2026. PG3, EX3 and EX4 have had evidence since 31 December: PG3 still leaves part of its
threat out, and a challenge says what EX3 leaves out. The other two are marked undeveloped, because no evidence is cited yet.
The threat model names controls for each, so this is a gap in the argument, not a
fault known in the product.

**A threat has a gap** when part of what it names has no goal, or a goal without
evidence, or when a goal that argues it has a challenge that is not yet answered.
Until 31 December 2026 the page did not hold every threat to this. Once it did, 15
threats that it had counted as argued became gaps. For most of them the product has a control and a test: what is missing
is a recorded result that the case can cite.

## What is to be achieved

By Assurance Forge and by how it is made:

| Objective | What it protects |
|---|---|
| O.INPUT | A file from someone else is refused or read without harm |
| O.KEEP | The user's work is not lost, and its meaning is not changed unseen |
| O.PAGE | The page runs only the interface's own script, and reaches only what the interface needs |
| O.LOCAL | Nothing contacts another computer without the user asking |
| O.FOLDER | On files, an agent stays inside the folders the user allowed |
| O.GRANT | In the application, an agent does only what the user allowed |
| O.ACCEPT | Only the user changes the case |
| O.CHANNEL | Only the user's own agent program and application reach each other |
| O.BOUND | A request, a message or a broken connection cannot wear the application down or act twice |
| O.TEXT | A case's text reaches an agent as content, and no log |
| O.RECORD | What an agent did can be told from what a person did, and from what another agent did |
| O.STORE | What the browser keeps is reached by the web application alone |
| O.EXPORT | An export does its reader no harm, and holds what the user chose |
| O.SUPPLY | What the software is made of is known, pinned and checked |
| O.RELEASE | What the user gets is what the project built from checked source, and installing or removing it leaves their settings as they expect |

By others, which Assurance Forge relies on and cannot enforce:

| Objective | Who | What |
|---|---|---|
| OE.ACCOUNT | The user | Their account and computer are not taken over (A1) |
| OE.PLATFORM | The browser's or the system's maker | The webview keeps its own rules and is updated (A2) |
| OE.AGENT | The user | They choose the agent, its model and its other tools (A3) |
| OE.VERIFY | The user | They check a download against its attestation. Its checksum shows a damaged download, not a replaced one |
| OE.PROJECT | The maintainer | The settings in GitHub and Cloudflare, which no test reads, are as written down |

## Three examples

- **A control of the product: MC1.** An agent asks for a case outside the folders
  the user allowed. O.FOLDER is met by resolving the path before comparing it, and
  G1.3.1 has three results for it.
- **Something others must do: LK3.** A program that runs as the user can read the
  token. Assurance Forge cannot prevent that. It rests on OE.ACCOUNT, and the
  security policy says so.
- **Not resolved: RL8.** An agent that works on the project may put harmful code
  in it. The reviews and tests may not notice (GP22), and the maintainer has not
  accepted it.

## What is checked by itself

`cargo test -p af-api --test security_case` fails when a threat is missing here,
is here twice, or names a goal or an objective that does not exist, and when an
objective is used by no threat. A threat called accepted must name the day, a recorded
decision or another accepted threat. It does not judge whether the goals are enough.

## The threats

The state is *argued*, *gap* or *accepted*. "Ch" is a challenge in the case.

| Threat | What is at stake | From whom | Objective | In the case | State | What to know |
|---|---|---|---|---|---|---|
| FL1 | Files, computer | The author of a file from someone else | O.INPUT | G1.2.1 | argued |  |
| FL2 | Computer | The author of a file from someone else | O.INPUT | G1.2.1, G1.2.15, G1.2.16 | gap | A file within the limits that freezes or stops the application is open |
| FL3 | Case | A fault in the application | O.KEEP | G1.2.2 | gap | No result shows that every save is read back and compared (Ch27) |
| FL4 | Case | A fault, or another program | O.KEEP | G1.2.3 | gap | A full disk and a program that stops are shown. A power cut was not tried (Ch23), and a change another program makes in the instant of the save is not seen (Ch36) |
| FL5 | Case | A crash | O.KEEP | G1.2.4 | argued |  |
| FL6 | Review | The author of a file from someone else | O.INPUT, O.KEEP | G1.2.1, G1.2.17, G1.2.27 | gap | The numbers in a report are shown. Other ways it could lose later work were not looked for (Ch33), and G1.2.27 has no evidence yet |
| FL7 | Files | A script in the page | O.PAGE | G1.2.5 | argued |  |
| PG1 | Case, consent | The author of a file from someone else, or of a library | O.PAGE | G1.2.6 | gap | A case's text is argued. A harmful package is not: GP21 |
| PG2 | Files, computer | A script in the page | O.PAGE | G1.1.3.1, G1.2.5, G1.2.9 | argued | The case does not name this threat |
| PG3 | Case, record | A fault in the application | O.KEEP, O.RECORD | G1.2.19 | gap | The goal leaves out a command that runs long and a fault that leaves no trace |
| PG4 | Case, consent | Another website, or a program at the development address | O.PAGE | G1.5.5, G1.5.13 | argued |  |
| PG5 | Case, consent | Another website | O.PAGE | G1.5.4 | argued |  |
| NB1 | Computer | The author of a file from someone else | O.SUPPLY, OE.PLATFORM | G1.6.1 | gap | No result shows that the checks run on every change (Ch29). A2 is the assumption for the webview |
| NB2 | Computer | The author of a file from someone else | O.INPUT | G1.1.2 | argued | The case does not name this threat |
| NB3 | Computer | The author of a file from someone else | O.INPUT | G1.2.14, G1.5.3 | argued |  |
| NB4 | Computer | The author of a file from someone else | O.SUPPLY | Ch17 | accepted | 25 December 2026, for 1.0 (SD9) |
| NB5 | User, computer | A script in the page | O.PAGE | G1.2.9 | argued |  |
| NB6 | User, consent | A script in the page | O.PAGE | G1.2.10 | argued |  |
| NB7 | That the application is used | The webview's maker | O.LOCAL | G1.1.3.3, G1.1.3.4, G1.1.3.6 | gap | Open while the application is used on Windows, and at all on macOS and Linux |
| NB8 | Other programs' settings | A script in the page | O.PAGE | G1.2.5 | gap | The check goes by kind and name, and says nothing of a program to start or of Assurance Forge Connect, which review alone holds |
| MC1 | Case, files | An AI agent the user connected | O.FOLDER | G1.3.1 | argued | Every path is resolved first and compared with the folders allowed, so its spelling does not matter |
| MC2 | Files | An AI agent the user connected, with another program | O.FOLDER | G1.3.1 | argued | The report replaces a link and never follows one |
| MC3 | Case | An AI agent the user connected | O.ACCEPT | G1.3.2 | argued | Every tool is tried, in drawn orders, and the file compared after each |
| MC4 | Case, consent | An AI agent the user connected | O.ACCEPT | G1.4.1, G1.4.2 | gap | What the evidence shows is narrower than the goals: [the review](evidence-review.md) |
| MC5 | Case, files | The author of a file from someone else | O.TEXT, OE.AGENT | G1.3.4, Ch4 | accepted | Case text is kept to its fields; in a refusal that is the path of a cited file, in an argument of its own, or the case's language tags (MF10). That it misleads the agent anyway was accepted on 14 December 2026, as the user's risk |
| MC6 | Review | An AI agent the user connected | O.BOUND | G1.3.3 | argued |  |
| MC7 | Computer | An AI agent the user connected | O.BOUND | G1.3.3, G1.2.1, G1.3.25 | argued | Requests have caps, and so have each file a request opens and each answer of a tool, a resource or a prompt. A refusal by the protocol library that repeats a malformed request of 2 MiB is held to 1 MiB too (#1978). The few answers not held to it are named in the case (C188): the answer to `initialize` and the lists are af-mcp's own text, of a size the build gives; the others carry back a very long id. The protocol library drops a request of more than 16 MiB, so an id has a bound: that is read in its code, and no result shows it |
| MC8 | Review | An AI agent the user connected | O.KEEP | G1.4.3 | argued | The threat is to what the review says of the case, not to who said it, which is MC9; G1.4.3 claims both. Shown for findings, marks and proposals. An agent that corrects or withdraws a finding of its own is not refused |
| MC9 | Record | An AI agent the user connected | O.RECORD | G1.4.3 | argued | The threat is that an agent's work is taken for a person's. The name is shown for findings, proposals and marks. It is the one the client gives itself (Ch5), so two agents that give the same name are not told apart: a name that is forged is LK3, accepted, and which agent connected is LK9, a gap |
| MC10 | Case | A reader of the log | O.TEXT | G1.3.4 | argued |  |
| MC11 | Files | The author of a file from someone else | O.FOLDER | G1.3.9 | argued | The cited location goes through the same check as a case's |
| MC12 | Computer | The author of a file from someone else | O.BOUND | G1.3.11 | argued |  |
| MC13 | Computer | The author of a file from someone else | O.BOUND | G1.3.11 | argued | No format but plain text is read |
| MC14 | Files | The author of a file from someone else | O.GRANT, O.FOLDER, OE.AGENT | G1.3.10 | argued | On a file, the folders the user allowed are the consent |
| MC15 | Case, files | The author of a file from someone else | O.TEXT, OE.AGENT | G1.3.11, Ch4 | accepted | As MC5 |
| MC16 | Sign-in to other computers | The author of a file from someone else | O.LOCAL, O.FOLDER | G1.1.3.7, G1.3.9, G1.3.22 | gap | No result covers every lookup, and no check stops new code from going round the checked function |
| LK1 | Case, consent | Another program or user on the computer | O.CHANNEL | G1.3.5 | argued | The operating system refuses other users and remote clients |
| LK2 | Case, consent | Another program or user on the computer | O.CHANNEL | G1.3.5 | argued |  |
| LK3 | Case | Another program or user on the computer, as the same user | OE.ACCOUNT | Ch5 | accepted | Out of scope of the security policy (SD10): it can write the user's files already |
| LK4 | Case, patterns | An AI agent the user connected | O.GRANT | G1.3.6, G1.3.23 | argued |  |
| LK5 | Case, review | An AI agent the user connected | O.GRANT, O.ACCEPT | G1.3.6, G1.4.1, G1.4.2 | gap | As MC4 |
| LK6 | Case | Another program or user on the computer | O.CHANNEL | G1.3.13 | argued |  |
| LK7 | Review | A broken connection | O.BOUND | G1.3.7 | argued | A change is never sent twice |
| LK8 | Computer | Another program or user on the computer | O.BOUND | G1.3.7 | argued |  |
| LK9 | Record | An AI agent the user connected | O.RECORD | G1.4.4 | gap | The log does not say which agent connected or was refused (Ch37). The web application keeps no log |
| LK10 | Token | Another program or user on the computer | O.CHANNEL | G1.3.5 | argued |  |
| LK11 | Case | An AI agent the user connected | O.GRANT, O.ACCEPT, O.KEEP | G1.2.3, G1.3.12 | gap | A change another program makes in the instant of the save is not seen (Ch36) |
| LK12 | Files | An AI agent the user connected | O.GRANT | G1.3.10 | argued |  |
| WB1 | Case, consent | Another website | O.CHANNEL | G1.3.8 | argued |  |
| WB2 | Case, consent | Another program or user on the computer | O.CHANNEL | G1.3.8 | argued | A right address is not enough: the pairing code must be proved |
| WB3 | Case | Another program or user on the computer | O.CHANNEL | G1.3.18 | argued |  |
| WB4 | Pairing code | Another program or user on the computer | O.CHANNEL, OE.AGENT | G1.3.8 | argued | That the code is in the agent's conversation was accepted on 14 December 2026 |
| WB5 | Consent | The application itself | O.CHANNEL | G1.3.8 | argued |  |
| WB6 | Case, review | An AI agent the user connected | O.GRANT, O.ACCEPT | G1.3.19, G1.4.1, G1.4.2 | gap | G1.4.2 has an open challenge: nobody has pressed Accept in the desktop application (Ch21). That no tool changes the case with every permission given is shown on the desktop, not over the web link |
| WB7 | Review | A broken connection | O.BOUND | G1.3.21 | argued |  |
| WB8 | Computer | Another program or user on the computer | O.BOUND | G1.3.20, G1.3.24 | argued |  |
| WB9 | Case | Another program or user on the computer | OE.ACCOUNT | Ch6 | accepted | 14 December 2026 (GP13) |
| BS1 | Case | Another website | O.STORE, OE.PLATFORM | G1.2.7 | argued |  |
| BS2 | Case, pairing code | A script in the page | O.STORE, O.PAGE | G1.2.6.3 | argued | The case does not name this threat |
| BS3 | Case | Someone with the same browser profile | O.STORE | G1.2.12 | argued |  |
| HO1 | The released site | The author of a change | O.RELEASE, OE.PROJECT | G1.6.11 | argued |  |
| HO2 | The released site | The author of a change | O.RELEASE, OE.PROJECT | G1.6.11 | argued |  |
| HO3 | Case | Another website | O.STORE, O.PAGE | G1.2.6.3 | argued | The case does not name this threat |
| HO4 | Case | Someone on the network | O.STORE, OE.PROJECT | G1.6.22 | gap | Its goal has no evidence yet, and is about the encrypted connection alone, not about other wrong answers from the host |
| EX1 | The reader of an export | The author of a file from someone else | O.EXPORT | G1.2.8, G1.2.31 | argued | The interactive page and the website kit each have results. The website's own pages around the diagram are not covered |
| EX2 | The reader of an export | The author of a file from someone else | O.EXPORT | G1.2.8 | argued |  |
| EX3 | Case | A fault in the application | O.EXPORT | G1.2.20 | gap | Shown for the interactive page, not for the website kit (Ch34) |
| EX4 | The reader of an export | The author of a file from someone else | O.EXPORT | G1.2.21 | argued | The test reads it with one Markdown program. GitHub's own was tried by hand: it still makes a link of `GH-12` joined to an account's name. The case names all that is not covered (C170): that form and the signs a repository adds for itself, on GitHub, and in other programs the signs only they know and an address with neither `www.` nor `//`. The maintainer accepted these limits on 31 December 2026 (P130, P134 of the case's review). G1.2.8 is about script |
| EX5 | The reader of an export | The author of a file from someone else | O.EXPORT | G1.2.8 | argued |  |
| DE1 | What ships | The author of a library or tool | O.SUPPLY | G1.6.1, Ch14 | gap | GP21: harmful code nobody has found |
| DE2 | What ships | The author of a library or tool | O.SUPPLY | G1.6.1, Ch14, Ch16 | gap | GP21 |
| DE3 | Review | The author of a change | O.SUPPLY | G1.6.3 | argued |  |
| DE4 | What ships | The author of a library or tool | O.SUPPLY | G1.6.10, Ch14 | gap | GP21 |
| RL1 | What ships, secrets | The author of a change | O.RELEASE | G1.6.4, G1.6.26 | argued | That each write on the list is needed is a person's judgement, which no test shows |
| RL2 | What ships | The author of a change | O.RELEASE, OE.PROJECT | G1.5.9 | gap | Its goal has no evidence yet. The rule is a GitHub setting |
| RL3 | What ships | Someone who replaces a download | O.RELEASE, OE.VERIFY | G1.6.7, Ch18 | argued | Protects a user who checks the download (OE.VERIFY). The checksums lie beside the download, so whoever replaces one can replace both: the attestation, which GitHub signed for the build, is what shows it. That the programs are not signed (Ch18) is a challenge to G1.6, not to this goal |
| RL4 | What ships | Someone who replaces an update | O.RELEASE | G1.6.5 | argued |  |
| RL5 | The user's settings | A fault in an installer | O.RELEASE | G1.6.12, G1.6.13, G1.6.14 | gap | Open after a removal on macOS and Linux |
| RL6 | Case, files | The author of a change | O.RELEASE | G1.6.6 | argued |  |
| RL7 | What ships | Someone outside the project | O.RELEASE, OE.PROJECT | G1.6.15, Ch12 | accepted | That a stolen account can write was accepted on 25 December 2026 |
| RL8 | What ships | An AI agent that works on the project | O.RELEASE, OE.PROJECT | Ch15 | gap | GP22: not accepted |
