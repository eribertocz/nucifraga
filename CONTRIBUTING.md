# Contributing

Nucifraga is being specified; there is no program yet. How we work, and who decides what, is in
[`spec/engineering/development-workflow.md`](spec/engineering/development-workflow.md). This is the short way in.

## Before anything

- **Everything begins in an issue.** Propose the idea before writing: a change without an issue is not reviewed.
- **The specification is changed first**, in a change of its own; the code comes after and does what it says.
- Only the maintainer merges, tags and releases.
- Everything in the repository is in English.
- A vulnerability is not told in an issue: [`SECURITY.md`](SECURITY.md).

## Check a change of the specification

It needs Python 3.11 or later, with `jsonschema`, and nothing else. At the root:

```sh
pip install jsonschema
python3 tools/all.py
```

It says what fails and where. It also writes again `spec/INDEX.md`, `spec/requests.md` and `coverage/`, which go in the same change and are not edited
by hand.

## Check a change of the code

`cargo xtask check` does it all. It exists from version 0.1, whose first issue completes this page (ENG-2.3).

## A good change

- One thing, small enough to be read whole.
- Each rule that it fulfils has a test with its identifier in the name, seen to fail before.
- It says what was tried, what was not and what is missing.
- It names no competitor, and holds no secret, real datum or real conversation.

If an artificial intelligence wrote part of it, say so: it is welcome, and whoever sends it answers for it. Agents read
[`AGENTS.md`](AGENTS.md) first.
