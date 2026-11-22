# FORK CHANGELOG

Every change this fork carries on top of upstream, newest first, and the reason
it exists. The commits hold the code — `git log --oneline v3.13.1..fork/v3.13.1`
— so these entries stay on the **why**: enough to decide, during a rebase,
whether the change is still worth carrying and what to protect while resolving a
conflict. See [FORK_README.md](FORK_README.md) for the workflow.

---

## About shows the build's commit next to the version

**Added** 2026-11-22, on upstream `v3.13.1`

Settings → About reads `Version 3.13.1 (e9410048)` instead of `Version 3.13.1`.

**Why.** The version number comes from upstream's release, so it cannot tell two
builds apart: a fork build and the plain upstream release both report `3.13.1`,
and so does every rebuild of the fork branch between two upstream releases.
Since this fork ships its own images and rebuilds them whenever a change lands,
there was no way to look at a running container and know which build it was —
whether a deploy actually took, or which code a problem is in. The commit hash
answers that on the screen that already exists for it.

**What to know.** The hash is read from the checkout at build time. Docker
builds have no checkout, because `.git` is excluded from the build context, so
they are given it as the `WF_GIT_COMMIT` build argument — the build commands in
[FORK_README.md](FORK_README.md) pass it. A build that gets neither falls back
to showing the bare version, exactly as upstream does, rather than failing or
showing an empty bracket.

**Drop it when** upstream shows a build commit in About.

**Verify.** Build with the commit passed in and open Settings → About: the hash
must match `git rev-parse --short=8 HEAD` of the tree that was built.

---

## Cross-currency transfers between your own accounts keep net deposit

**Added** 2026-11-21, on upstream `v3.13.1`

A linked cash transfer between two of your accounts in different currencies no
longer moves the portfolio's **Net Deposit**.

**Why.** Moving money between your own accounts is neither a deposit nor a
withdrawal, but upstream converts each leg to the base currency on its own, at
the transfer day's market rate. Any transfer made at a different rate — which is
every real one, since banks and brokers do not hand you the mid rate — leaves
the two legs not cancelling, and the remainder lands in Net Deposit. Three
transfers of 74,999.99 THB to 2,201.35 USD at about 34.07, against a 33.942
market rate, left it 845.30 THB short on a THB base. Net Deposit is what returns
are measured against, so a figure that drifts on every cross-currency transfer
makes those numbers untrustworthy, and the drift is silent: nothing on screen
accounts for the gap.

**What to know.** Both legs now count one base value — the leg already in the
base currency, or else the outgoing leg at its own date's rate — so the money
keeps what was actually paid for it. The remainder shows up where it belongs, as
an FX loss in total value, rather than as a smaller deposit. Cash balances,
account-currency net deposit, same-account conversions, unlinked transfers and
security transfers are untouched. Not covered: the receiving account's own TWR
still values the incoming leg at the market rate.

**Drop it when** upstream counts both legs of a linked cross-currency transfer
at one base value. The fork's own test decides: run it against upstream's
`crates/portfolio-engine/src/project.rs` and drop this change if it passes.

**Verify.** `cargo test --locked -p wealthfolio-portfolio-engine`, then hover the
dashboard chart on a day with a linked THB→USD transfer: Net Deposit must not
move.
