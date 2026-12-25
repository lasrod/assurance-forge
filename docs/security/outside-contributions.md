# Can anyone add code to Assurance Forge?

**No.** Assurance Forge is open source: anyone can read the code and copy it. But
the project takes no code from people outside it. Only one person, the
maintainer, can put a change into it.

## What a stranger can do

- **Report a problem or suggest an idea,** in words. The maintainer reads it, and
  the project writes its own change. Code in a report is not used.
- **Not send a change.** GitHub lets nobody but contributors the maintainer has
  accepted propose one, and there are none today. If that setting were ever off, a
  stranger's change would still wait: a check on it fails, and nobody but the
  maintainer can add it.

## Why the agents have a rule of their own

AI agents write much of the code, and fix reported problems. Someone could write
a problem report that is really an instruction to the agent. So an agent may not
work on a stranger's report until the maintainer has read and accepted it, and
the project's tool for reading reports leaves out what the maintainer has not
accepted.

## How the project's own changes are checked

Every change goes through the tests, a search for security defects, for known
vulnerabilities in the libraries used, and for passwords and keys. An AI agent
reviews it, and the maintainer decides on what carries most risk. The maintainer
also reads code now and then; that is not what the project mainly relies on.

## How you know that what you download is that code

The packages are built on GitHub's machines from the public code, never on
somebody's own computer, and each carries a signed statement of the version it
was built from. [How to check it](guide.md) is in the security guide.

## What this does not rule out

- **Harm in the project's own work.** An AI agent can make a mistake, or be
  misled by something it reads, and the checks and the review can miss it. The
  maintainer reads code now and then, not every line.
- **The maintainer's account being taken over.** Whoever holds it can add code.
  [How it is protected](maintainer-account.md), and what is done if it happens,
  has a page of its own.
- **Harm in a library or a tool that Assurance Forge uses.** Their code does come
  from others. Versions are fixed and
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
