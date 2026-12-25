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
  A harmful one would have to be a new release, which everyone can see.

## What is done if it happens

From another device, in this order:

1. **Shut the intruder out.** Change the password, sign out every session, and
   remove every access token, key and authorized application that the account
   has. If that fails, ask GitHub's support to lock the account.
2. **Replace the secrets** that the account could use: those with which the web
   application and the website are published.
3. **Find what was done.** Read the account's security log on GitHub, which
   shows sign-ins and changes of settings, and compare the code, the project's
   rules, its workflows and its releases with the last state known to be good.
   The code's history alone is not enough: the intruder's changes carry the
   maintainer's name.
4. **Undo it.** Take the changes back, put the last good web application back,
   and withdraw a harmful release.
5. **Tell the users** in a security advisory: which versions are affected, since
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
