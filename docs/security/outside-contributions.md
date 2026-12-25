# Can anyone add code to Assurance Forge?

**No.** Assurance Forge is open source: anyone can read the code, copy it and
suggest a change. Only one person, the maintainer, can put a change into it.

## What happens to a change a stranger suggests

1. **It waits outside.** The suggestion is a copy in the stranger's own account.
   Nothing in Assurance Forge has changed.
2. **It is told apart as coming from outside.** A check on it does not pass until
   the maintainer has approved that exact version. If the stranger changes
   anything afterwards, the new version needs its own approval.
3. **The maintainer reads every line,** and looks for code that could do harm.
   What nobody can explain is not accepted.
4. **It goes through the same checks as every other change:** the tests, a search
   for security defects, for known vulnerabilities in the libraries used, and for
   passwords and keys.
5. **The maintainer adds it, in person.** The AI agents that help to build
   Assurance Forge may not.

## Why the agents have a rule of their own

Agents write much of the code, and fix reported problems. Someone could write a
problem report that is really an instruction to the agent. So an agent may not
work on a stranger's report until the maintainer has read and accepted it, and
the project's tool for reading reports leaves out what the maintainer has not
accepted.

## How you know that what you download is that code

The packages are built on GitHub's machines from the public code, never on
somebody's own computer, and each carries a signed statement of the version it
was built from. [How to check it](guide.md) is in the security guide.

## What this does not rule out

- **Harm that is hidden well.** Checks and one careful reader can miss it. The
  project has one maintainer, and no independent reviewer yet.
- **The maintainer's account being taken over.** Whoever holds it can add code.
  [How it is protected](maintainer-account.md), and what is done if it happens,
  has a page of its own.
- **Harm in a library that Assurance Forge uses.** Versions are fixed and
  compared with lists of known vulnerabilities, which does not find an unknown
  one.
- **An agent that breaks its rules.** The agents work under the maintainer's
  account, so GitHub cannot tell the two apart. The rule is written down and
  checked by a tool the agent runs, but GitHub does not enforce it.

Open source does not make a program safe by itself. It lets anyone check these
statements against the code and its history. The rule in full is in
[the project's governance](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#what-comes-from-outside),
and the threat is RL7 in [the threat model](threat-model.md). To report a
problem privately, see
[SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md).
