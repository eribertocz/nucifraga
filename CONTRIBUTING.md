# Contributing

Nucifraga is being built, version by version; there is no program to install yet. How we work, and who decides what, is in
[`spec/engineering/development-workflow.md`](spec/engineering/development-workflow.md). This is the short way in.

## Before anything

- **Everything begins in an issue.** Propose the idea before writing: a change without an issue is not reviewed.
- **The specification is changed first**, in a change of its own; the code comes after and does what it says.
- Only the maintainer merges, tags and releases.
- Everything in the repository is in English.
- A vulnerability is not told in an issue: [`SECURITY.md`](SECURITY.md).

## From an empty computer to every check green

Install Git, [Python](https://www.python.org/downloads/) 3.11 or later, [rustup](https://rustup.rs) and a C compiler, which the
libraries of cryptography need. The version of Rust is written in `rust-toolchain.toml`, and rustup brings it by itself. Then,
at the root:

```sh
python3 -m pip install jsonschema==4.26.0
cargo install --locked cargo-deny@0.22.3
cargo xtask check
```

The last one runs the same checks as the CI, and says what fails and where. What only the host can prove, such as its
settings and the reviews of a change, is not proved here.

## While you work

- **Only the specification:** `python3 tools/all.py` takes seconds. It also writes again `spec/INDEX.md`, `spec/requests.md` and
  `coverage/`, which go in the same change and are not edited by hand.
- **One part of the code:** `cargo xtask check lints tests` runs only those that you name.
- **A version of a library, or a crate:** first its table in `spec/`, in a change of its own (FLU-3.3).

## A good change

- One thing, small enough to be read whole.
- Each rule that it fulfils has a test with its identifier in the name, seen to fail before.
- It says what was tried, what was not and what is missing.
- It names no competitor, and holds no secret, real datum or real conversation.

If an artificial intelligence wrote part of it, say so: it is welcome, and whoever sends it answers for it. Agents read
[`AGENTS.md`](AGENTS.md) first.
