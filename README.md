![Agent Evolution Loop banner](assets/banner.png)

# Agent Evolution Loop

[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-blue)]()
[![Implementation](https://img.shields.io/badge/implementation-Rust%20std--only-orange)]()
[![Tests](https://img.shields.io/badge/tests-10%2F10-green)]()

![Animated demo](demo.gif)

Automatic evolution for AI agents: a candidate generation is promoted only
when **every test passes**, its **measured score is strictly better**, and a
**human approves publishing**. Anything else rolls back, with an audit trail.

## Vision & Mission

Advance AI-agent evolution 50 years forward: agents that repair themselves,
live on the user's own laptop/PC, and become mass-produced robot agents —
faster and cheaper, so people with small incomes share in this progress too.
Full vision: [Amanah](https://github.com/Alkhasyyatulloh/amanah-agent-foundation),
language: [Nadi](https://github.com/Alkhasyyatulloh/nadi-lang).

## Features

| Feature | What it does |
|---|---|
| Measured score | tests + verified claims − rejected claims − benchmark |
| Candidate gate | all tests pass and score strictly better, else rollback |
| Human gate | no human approval, no promotion |
| Money safety | deposit/withdraw/KYC/payout/trade never automatic |
| Audit chain | hash-chained verdict log, tamper detectable |
| Nadi example | promotion gate in Al's own language (`examples/generation.nadi`) |

## Quick start

![Visual guide](assets/guide.png)

```bash
cargo test --release   # 10 passed, 0 failed
cargo run --release
```

Verified output:

```text
current gen1 score 123.90
candidate verdict: NeedsHuman
approve: Promote
current gen2 score 129.91
deposit auto-allowed: false
audit intact: true
evolution loop ok
```

## Architecture

![Architecture diagram](assets/architecture.png)

## Need vs built today

![Comparison](assets/comparison.png)

| Need | Built today | Honest limit |
|---|---|---|
| Self-improvement | candidate generations + score gate | score inputs are supplied by caller |
| No regression | rollback on fail/worse/equal | only as good as the tests |
| Accountability | audit hash chain | integrity tag, not cryptography |
| Owner control | human publish gate | human must actually review |

## Project structure

```text
src/lib.rs              score, gate, rollback, audit
src/main.rs             verified demo run
examples/generation.nadi  gate in Nadi
docs/guide.md           visual guide text
tools/make_assets.py    original visuals generator
```

## Roadmap

- Feed real test/claim/benchmark numbers from Amanah automatically
- Multi-candidate tournaments per generation
- Self-host update flow on the user's own laptop/PC with rollback

## FAQ

**Does it publish by itself?** No. Promotion needs human approval.
**Can it move money?** No. Money/KYC actions are never automatic.
**Is the hash cryptography?** No, it is an integrity tag, stated honestly.

## Donate

PayPal: alkhasyatulloh14@gmail.com

## Attribution

Built by Al Kh with the Amanah foundation and Nadi language. Thank you to
alkhasyatulloh14@gmail.com. MIT licensed.
