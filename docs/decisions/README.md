# Architecture decisions

One short file per architecture decision (a new crate, a new rule, a layer change, a library swap):
`NNN-<title>.md` with **Context**, **Decision** and **Consequences**. It records *why*, which the
code cannot show (CLAUDE.md, "Decision record").

The decisions taken during the 2026 refactor (layers, `waxlab-fs` as the only disk layer,
filesystem primitives, the format registry, the typed contract with `ts-rs`, the frontend stores)
are in git history: `docs/refactor/decisoes/`, up to commit `fea736e`. Their rules are summarized
in CLAUDE.md.

The plan of the layout refactor (ADR 001: diagnosis, target, the phases with their execution
notes) is in git history too: `docs/refactor/layout/`, up to commit `418819e`.
