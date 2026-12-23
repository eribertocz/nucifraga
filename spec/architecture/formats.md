# Formats

## Purpose

Fix, byte by byte, what several parts must do in the same way: canonical documents, hashes, signatures,
storage and the record. Two programs written apart from this file must agree (THR-7.6).

**Depends on:** `storage.md`, `../behavior/audit.md`, `../contracts/README.md`.

## FMT-1 Canonical document

- **FMT-1.1.** Canonical JSON is RFC 8785 over a document that already passed its schema, in UTF-8 without a mark at the start.
- **FMT-1.2.** Numbers in JSON are whole and between -(2^53-1) and 2^53-1. Everything else (figures, larger integers) is text: `0|-?[1-9][0-9]*|-?(0|[1-9][0-9]*)\.[0-9]+`, without exponent, sign `+` or negative zero. A figure is kept with the decimals its module gave: `1.5` and `1.50` are two texts, and comparing figures is an operation (CAL), not a comparison of texts.
- **FMT-1.3.** Our own texts are in Unicode NFC. Texts and names of a module are kept as they arrived, without normalizing, because they identify something there; they are only normalized to compare them on a screen.
- **FMT-1.4.** Instants are `YYYY-MM-DDTHH:MM:SS.mmmZ`. A period has start included, end excluded and the name of its zone. Binary values go in base64url without filling.
- **FMT-1.5.** A repeated name in an object, a text that is not valid UTF-8 or a number out of range makes the document invalid.

## FMT-2 Hashes and signatures

- **FMT-2.1.** The hash of a document is SHA-256 of: its name of contract, a byte 0, its major version, a byte 0, and its canonical JSON. So a document never passes for another. It is written in 64 lower case hexadecimal digits.
- **FMT-2.2.** The keys of the service sign with Ed25519. Their public part is a JWK, its `kid` is its RFC 7638 thumbprint, and all, present and past, are in `/.well-known/nucifraga-keys` with the instants from and until which they sign.
- **FMT-2.3.** A person's passkey signs with ES256, EdDSA or RS256, in that order of preference. The challenge is the hash of the envelope of APR-4.15, and the stored proof holds the envelope, the authenticator data, the client data and the signature.
- **FMT-2.4.** What a person approves without a passkey (low and medium risk) is signed by the key of `audit.signing_key`, which states so: it proves that the service recorded it, not that the person signed it. `verify-authority` shows the difference.
- **FMT-2.5.** The recovery key of APR-4.14 is Ed25519. Its seed is HKDF-SHA-256 of the 128 bits, with 32 zero bytes as salt and the text `nucifraga recovery 1` as information [Checked in Chromium, `models/recovery_key.js`; To verify in Safari and Firefox].

## FMT-3 Storage

- **FMT-3.1.** Layout, the same in both places:

| Path | Content |
|---|---|
| `format` | The version of this layout |
| `blobs/<2 first digits>/<sha256>` | A blob |
| `streams/<kind>/<id>/<from>` | A batch of events, named only by the number of its first one, with 12 digits |
| `streams/<kind>/<id>/checkpoint-<n>` | A checkpoint, which names its blob |
| `marks/<name>` | Leases and signs of life |
| `cache/` | Only in `cache.path`; never in the backup |

`<id>` is `_` for a stream of which there is only one. `<p>`, a person, is the first 32 digits of the
HMAC-SHA-256 of their issuer, a byte 0 and their subject, with a key derived from the installation key.

- **FMT-3.2.** A batch is one object, created only if it does not exist, and its first number is always the one after the last event read. Two writers that read the same end choose the same name, so only one can create it. That is why the name does not carry the last number: with it, two batches of different length could both exist.
- **FMT-3.3.** A stored event (`nucifraga.stored_event`) is: `n`, `kind`, `schema_version`, `at`, `replica`, `body` and `previous`. `previous` is the hash (FMT-2.1) of the event before, **as it is stored**, that is, with its body encrypted if it is, so that chains can be verified without the keys and after removing a person. The body with content of a person is encrypted (STO-3); the rest is not, and holds no content.
- **FMT-3.4.** Expired streams are deleted once a day. A blob is deleted when no living stream names it for 24 hours. What a person deletes does not wait for that: its key is destroyed at once (STO-3.7).
- **FMT-3.5.** The "oldest backup" of STO-2 is what `retention.backups` says, because Nucifraga does not see the backups of others.

## FMT-4 The record

- **FMT-4.1.** A record is an event of `audit/<replica>` whose body is `nucifraga.audit_record`. The first carries, in place of `previous`, the hash of `nucifraga.audit_start`, with the installation, the replica and the last seal known.
- **FMT-4.2.** A replica is a random identifier made at each start; a chain is never continued by another.
- **FMT-4.3.** **A seal** (`nucifraga.seal`) holds its number, the instant, the hash of the seal before it, whether a passkey ever existed, and the last number and hash of **every** living audit chain, of `authority`, and of each `proposal` and `mandate` that changed since the last seal. It is signed with the key of `audit.signing_key`. So neither the record nor the streams that decide who may do what can be shortened without being noticed. Seals are one single stream, `seals`.
- **FMT-4.4.** What expires leaves a signed checkpoint, with the number and hash of the last record deleted, so that the rest can still be verified.
- **FMT-4.5.** Changing the key writes a seal signed by both. The outside copy is one file for each seal, `<branch>-<number>`, that is only added, with the events of `authority` that it covers.
- **FMT-4.6.** **The stream `authority`** holds what decides who may do what: passkeys by their public part, acceptances, withdrawals, successors, brake, programs, signed policy, and persons and contents removed. It has no names: a person is `<p>`. As it is copied outside with the seals, a restore takes the last one and not that of the backup.
- **FMT-4.7.** At start, and every hour, the end of these streams is compared with the last outside seal. If they are behind, it starts in `read_only` and says from where.
- **FMT-4.8.** After a restore, the next seal continues from the last outside number, and names its hash and the gap. If the outside place does not answer, a new `<branch>` begins, which is joined and explained when it answers.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same document on every platform and in the separate verifier | The same hash | FMT-1, FMT-2.1 |
| 2 | A proposal and a mandate with the same canonical JSON | Different hashes | FMT-2.1 |
| 3 | The whole chain of one replica is deleted | `audit verify` names it | FMT-4.3 |
| 4 | Records older than 400 days expire | The rest verifies | FMT-4.4 |
| 5 | Two replicas write overlapping batches | One of them; the other reads again | FMT-3.2 |
| 6 | Two names of a module that differ only in their Unicode form | Two different things | FMT-1.3 |
| 7 | Someone with the storage deletes the withdrawal of a passkey | It starts in only reading | FMT-4.7 |
| 8 | Restore a copy of the day before, after withdrawing a passkey | The passkey is still withdrawn | FMT-4.6 |
