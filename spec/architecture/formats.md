# Formats

## Purpose

Fix, byte by byte, what several parts must do in the same way: canonical documents, hashes, signatures,
storage and the record. Two programs written apart from this file must agree (THR-7.6).

**Depends on:** `storage.md`, `../behavior/audit.md`, `../contracts/README.md`.

## FMT-1 Canonical document

- **FMT-1.1.** Canonical JSON is RFC 8785 over a document that already passed its schema, in UTF-8 without a mark at the start.
- **FMT-1.2.** Numbers in JSON are whole and between -(2^53-1) and 2^53-1. Everything else (figures, larger integers) is text: `0|-?[1-9][0-9]*|-?(0|[1-9][0-9]*)\.[0-9]+`, without exponent or sign `+`; and, besides the pattern, no zero with a minus (`-0.0`). A figure is kept with the decimals its module gave: `1.5` and `1.50` are two texts, and comparing figures is an operation (CAL), not a comparison of texts.
- **FMT-1.3.** Our own texts are in Unicode NFC. Texts and names of a module are kept as they arrived, without normalizing, because they identify something there; they are only normalized to compare them on a screen.
- **FMT-1.4.** Instants are `YYYY-MM-DDTHH:MM:SS.mmmZ`. A period has start included, end excluded and the name of its zone. Binary values go in base64url without filling.
- **FMT-1.5.** A repeated name in an object, a text that is not valid UTF-8 or a number out of range makes the document invalid.

## FMT-2 Hashes and signatures

- **FMT-2.1.** The hash of a document is SHA-256 of: its name of contract, a byte 0, its major version, a byte 0, and its canonical JSON. So a document never passes for another. It is written in 64 lower case hexadecimal digits. The hash of a document that carries signatures leaves out its member `signatures`.
- **FMT-2.2.** The keys of the service sign with Ed25519. Their public part is a JWK, its `kid` is its RFC 7638 thumbprint, and all, present and past, are in `/.well-known/nucifraga-keys` with the instants from and until which they sign.
- **FMT-2.3.** A person's passkey signs with ES256, EdDSA or RS256, in that order of preference. The challenge is the hash of the envelope of APR-4.15, and the stored proof holds the envelope, the authenticator data, the client data and the signature.
- **FMT-2.4.** What a person approves without a passkey (low and medium risk) is signed by the key of `audit.signing_key`, which states so: it proves that the service recorded it, not that the person signed it. `verify-authority` shows the difference.
- **FMT-2.5.** The recovery key of APR-4.14 is Ed25519. Its seed is HKDF-SHA-256 of the 128 bits, with 32 zero bytes as salt and the text `nucifraga recovery 1` as information [Checked in Chromium, `models/recovery_key.js`; To verify in Safari and Firefox].
- **FMT-2.6.** **What is signed is always the 32 bytes of that hash,** not its digits nor the text: by the keys of the service, by the recovery key, and as the challenge of a passkey. Signatures go in `signatures`, a list of `{kid, alg, value}`; the hash of the seal before is of the seal without them. The site identifier of a passkey is the host of `server.address`.
- **FMT-2.7.** The recovery code is written in the alphabet of Crockford (base 32), in groups of 5. The 128 bits are read as one whole number, first byte first, and written in 26 digits, so that the two bits left over are zeros at the beginning. A digit of check follows: the first 5 bits of the SHA-256 of the 16 bytes. Capitals and hyphens do not matter. The bytes `00 01 02 … 0f` are `00041-06105-0R3GG-28A1C-60T3G-FQ`.

## FMT-3 Storage

- **FMT-3.1.** Layout, the same in both places:

| Path | Content |
|---|---|
| `format` | The version of this layout |
| `blobs/<2 first digits>/<sha256>` | A blob |
| `streams/<kind>/<id>/<from>` | A batch of events, named only by the number of its first one, with 12 digits |
| `streams/<kind>/<id>/checkpoint-<n>` | A checkpoint, which names its blob |
| `keys/<owner>/<id>` | A wrapped key (FMT-5) |
| `marks/<name>` | Leases and signs of life |
| `cache/` | Only in `cache.path`; never in the backup |

`<id>` is `_` for a stream of which there is only one. `<p>`, a person, is the first 32 digits of the
HMAC-SHA-256 of their issuer, a byte 0 and their subject, with the key `names` (FMT-5.1), which is made
once and never changes, so that changing the installation key changes no name.

- **FMT-3.2.** A batch is one object, a JSON list of stored events, in canonical form, created only if it does not exist, and its first number is always the one after the last event read. Two writers that read the same end choose the same name, so only one can create it. That is why the name does not carry the last number: with it, two batches of different length could both exist.
- **FMT-3.3.** A stored event (`nucifraga.stored_event`) is: `n`, `kind`, `schema_version`, `at`, `replica`, `body` and `previous`, besides `contract` and `contract_version` (CON-1.1). In the first event of a stream, `previous` is the hash of exactly this document, which is not stored: `{"contract": "nucifraga.stream_start", "contract_version": "1.0.0", "kind": "<kind>", "id": "<id>"}`; in an audit chain, that of FMT-4.1. In the others `previous` is the hash (FMT-2.1) of the event before, **as it is stored**, that is, with its body encrypted if it is, so that chains can be verified without the keys and after removing a person. The body with content of a person is encrypted (STO-3); the rest is not, and holds no content.
- **FMT-3.4.** Expired streams are deleted once a day. A blob is deleted when no living stream names it for 24 hours; those of evidence, at the end of `retention.evidence`, although a stream names them. The list of heads of a seal is deleted when a later seal is already outside or, without an outside place, when there is a later one; its hash remains. What a person deletes does not wait for that: its key is destroyed at once (STO-3.7).
- **FMT-3.5.** The "oldest backup" of STO-2 is what `retention.backups` says, because Nucifraga does not see the backups of others.
- **FMT-3.6.** `format` holds the text `nucifraga 1` and a line feed.

## FMT-4 The record

- **FMT-4.1.** A record is an event of `audit/<replica>` whose body is `nucifraga.audit_record`. The `previous` of the first one is the hash of `{"contract": "nucifraga.audit_start", "contract_version": "1.0.0", "installation": "<id>", "replica": "<id>", "seal": "<hash of the last seal known>"}`, with `null` in `seal` if there is none. That document is the body of that first event.
- **FMT-4.2.** A replica is a random identifier made at each start; a chain is never continued by another.
- **FMT-4.3.** **A seal** (`nucifraga.seal`) holds its number, the instant, the hash of the seal before it, whether a passkey ever existed, and the last number and hash of **every** living audit chain, of `authority`, and the hash of **the list of heads** (`nucifraga.heads`): the last number and hash of every `proposal` and `mandate` whose stream exists, in any state, ordered by kind and identifier. The list is a blob: the seal carries its hash by FMT-2.1 (`heads`) and the name of the blob (`heads_blob`). It is signed with the key of `audit.signing_key`. So neither the record nor the streams that decide who may do what can be shortened without being noticed. Seals are one single stream, `seals`: each seal is the body of a stored event, signed on its own. The instant and the hash of the seal before (`seal_before`, by FMT-2.6; `null` in the first one) are inside what is signed; the `previous` of the event is only that of its stream.
- **FMT-4.4.** What expires leaves a signed checkpoint (`nucifraga.audit_checkpoint`), with the number and hash of the last record deleted, so that the rest can still be verified.
- **FMT-4.5.** **The outside copy** is a directory or an object store (`audit.outside_copy`). It holds one file for each seal, only added, `<branch>/<number>.json`, with 12 digits; the first branch is `0001`. Each file is `nucifraga.outside_seal`: the stored event of the seal, the events of `authority` and the lines of the list of heads that changed since the one before, and those that left because their stream expired; the first file of a branch has them all. With them anyone rebuilds the list and checks its hash. Changing the signing key writes a seal signed by both; if the old one was lost or stolen, an administrator signs the change, with the instant from which the old one is worth nothing, and it is recorded for ever.
- **FMT-4.6.** **The stream `authority`** holds what decides who may do what: passkeys by their public part, acceptances, withdrawals, successors, brake, programs, signed policy, the last configuration accepted (`nucifraga.configuration`: its hash, its sensitive values without secrets, and whether there ever was an outside place), and persons and contents removed. It has no names: a person is `<p>`. A removal has its instant and reaches only what was born before; whoever returns begins with a new key. As it is copied outside with the seals, a restore takes the last one and not that of the backup.
- **FMT-4.7.** At start, every hour, and with a mandate before each use, the end of these streams is compared with the last outside seal. A stream that left by its date, with its line among those that left, is not behind. If one is behind, it goes to `read_only` and says from where. If the outside place does not answer, AUD-2.4 applies.
- **FMT-4.8.** After a restore, the next seal continues from the last outside number, and names its hash and the gap (`nucifraga.restore`). If the outside place does not answer and it continues by APR-4.18, a new `<branch>` begins. **When it answers,** the branches are joined before going on: every removal and withdrawal of any of them is applied; no acceptance, passkey or mandate comes back to life by it; and an administrator sees the list.

## FMT-5 Encryption

- **FMT-5.1.** Everything uses AES-256-GCM, with keys of 32 random bytes. What is stored is the nonce, 12 bytes; the encrypted text; and the tag, 16 bytes, in that order. Before a wrapped key goes, in clear, the path of the key that wraps it (`storage` for the installation key) and a line feed.

| Key | Kept in | Wrapped by |
|---|---|---|
| Installation key | A file outside the storage (`storage.key`) | — |
| `names`, for `<p>` | `keys/_/names` | Installation key |
| Of the company | `keys/_/company-<n>` | Installation key |
| Of a person | `keys/<p>/person-<n>` | Installation key |
| Of a conversation or a grant | `keys/<p>/<id>` | That of the person |

- **FMT-5.2.** The associated data is a text in UTF-8, with a byte 0 between its parts: for an event, `event`, kind and identifier of its stream, and its number in decimal; for a blob, `blob` and the path of its key; for a wrapped key, `key` and its own path.
- **FMT-5.3.** An encrypted body is `{"key": "<path>", "data": "<base64url>"}`. An encrypted blob begins with the path of its key and a line feed; one that is not encrypted, with only a line feed.
- **FMT-5.4.** Changing the installation key writes every key of the first level again, deletes the old wrapping and touches nothing else. Destroying a key is deleting its object. An object store that keeps old versions would keep it: `check --connections` detects that and says so.
- **FMT-5.5.** `storage.key` is a file with those 32 bytes in base64url, on one line. `audit.signing_key` is Ed25519, in PKCS#8 and PEM. `nucifraga keys new <directory>` makes both, readable only by their owner, and refuses to write over existing ones.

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
| 9 | The installation key is changed, and the next day a person enters | Their conversations and their passkey are there | FMT-5.4, FMT-3.1 |
| 10 | Someone with the storage writes a false checkpoint of a mandate | Ignored: that stream has none | STO-1.7 |
| 11 | A mandate is stopped, two more seals are written, and the stop is deleted | It goes to only reading | FMT-4.3, FMT-4.7 |
| 12 | A second implementation reads the example storage of the release and writes one | Each opens that of the other | FMT-3, FMT-5 |
