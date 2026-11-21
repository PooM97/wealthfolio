# FORK CHANGELOG

Every change this fork carries on top of upstream, newest first, and the reason
it exists. The commits hold the code — `git log --oneline v3.13.1..fork/v3.13.1`
— so these entries stay on the **why**: enough to decide, during a rebase,
whether the change is still worth carrying and what to protect while resolving a
conflict. See [FORK_README.md](FORK_README.md) for the workflow.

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
