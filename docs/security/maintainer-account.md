# How the maintainer's account is protected

One GitHub account, the maintainer's, can put a change into Assurance Forge and
publish a release. Whoever takes it over can do the same. This page says what
makes that unlikely, what is done if it happens, and what is still possible.

It is the maintainer's own statement, of 25 December 2026. Most of it is
settings of an account and a computer, which no test of the project reads.

## What makes it unlikely

- **A password is not enough to sign in.** GitHub also asks for a code from
  another device of the maintainer's.
- **The recovery codes are kept apart** from the computer and from that device.
- **The computer's system disk is encrypted.** Someone who takes the computer
  while it is off or locked cannot simply read what is on it.
- **The computer locks itself** after five minutes without use, and sooner when
  the maintainer walks away with their phone.
- **No other person's account can write to the project.**

## What limits the harm

- **Every change to the code is public,** with its time, and the main version's
  history cannot be rewritten while the project's rules on GitHub are in force.
  Whoever holds the account can change those rules.
- **A published release cannot be altered,** from the first release after 0.7.0.
  A harmful version of those would have to be a new release, which everyone can
  see. The files of 0.7.0 and earlier releases can still be replaced by whoever
  holds the account.

## What is done if it happens

From another device, in this order:

1. **Shut the intruder out of the account.** Change the password and sign out
   every session. Remove every access token, key and authorized application, and
   every email address, passkey and second factor that is not the maintainer's.
   Make new recovery codes. If any of this fails, ask GitHub's support to lock
   the account.
2. **Close what was opened in the projects.** Remove every collaborator, deploy
   key, installed application, webhook and runner that the maintainer did not
   add.
3. **Replace the secrets** that the account could use: those with which the web
   application and the website are published.
4. **If the computer was taken or broken into,** sign it out of the other
   services it was signed in to, the web host and the maintainer's email first,
   and change their passwords. A computer that comes back is erased before it is
   used again.
5. **Find what was done,** in every project and package the account can publish:
   Assurance Forge, its plugin for AI agents, libSACM and DATUM. Read the
   account's security log on GitHub, which shows sign-ins and changes of
   settings. Compare the code, the rules, the workflows and the releases, with
   the files of the older ones, with the last state known to be good. The code's
   history alone is not enough: the intruder's changes carry the maintainer's
   name.
6. **Undo it.** Take the changes back, put the last good web application back,
   and withdraw a harmful release.
7. **Tell the users** in a security advisory: which versions are affected, since
   when, and what to do.

These steps have not been practised.

## What is still possible

- **A computer taken while it is unlocked is already signed in.** No second
  factor is asked for, and GitHub sends no warning of a new sign-in. Until the
  steps above are taken, whoever has it can add code and publish a release.
- **Nobody else has to approve.** A second person who must approve each change
  would stop an intruder who has only this account. The project has one
  maintainer, who accepted this risk in writing for 1.0 on 25 December 2026.
- **The AI agents use the same account.** One that breaks its rules is not held
  back by anything on this page
  ([the rule for agents](outside-contributions.md#what-this-does-not-rule-out)).

The threat is RL7 in [the threat model](threat-model.md). To report a problem
privately, see
[SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md).
