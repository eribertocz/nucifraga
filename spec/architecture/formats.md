# Formats

## Purpose

Fix, byte by byte, what several parts must do in the same way: canonical documents, hashes, signatures,
storage and the record. Two programs written apart from this file must agree (THR-7.6).

**Depends on:** `storage.md`, `../behavior/audit.md`, `../contracts/README.md`.

## FMT-1 Canonical document

- **FMT-1.1.** Canonical JSON is RFC 8785 over a document that already passed its schema, in UTF-8 without a mark at the start.
- **FMT-1.2.** Numbers in JSON are whole and between -(2^53-1) and 2^53-1. Everything else (figures, larger integers) is text: `0|-?[1-9][0-9]*|-?(0|[1-9][0-9]*)\.[0-9]+`, without exponent or sign `+`; and, besides the pattern, no zero with a minus (`-0.0`). A figure is kept with the decimals its module gave: `1.5` and `1.50` are two texts, and comparing figures is an operation (CAL), not a comparison of texts. A number of JSON is written `0` or `-?[1-9][0-9]*`: `-0`, `1.0` and `1e3` are refused by how they are written, before they are converted.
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
- **FMT-2.8.** **The short code** is the first 80 bits of the hash of the envelope, in 16 digits of the alphabet of FMT-2.7, in groups of 4. It is the same on every screen and in `verify-authority`. A shorter one could be imitated by trying other random bits.

## FMT-3 Storage

- **FMT-3.1.** Layout, the same in both places:

| Path | Content |
|---|---|
| `format` | The version of this layout |
| `installation` | The identifier of the installation: a random UUID and a line feed, made at the first start and never changed. A restored state keeps it |
| `blobs/<2 first digits>/<sha256>` | A blob |
| `streams/<kind>/<id>/<from>` | A batch of events, named only by the number of its first one, with 12 digits |
| `streams/<kind>/<id>/checkpoint-<n>` | A checkpoint, which names its blob |
| `keys/<owner>/<id>` | A wrapped key (FMT-5) |
| `marks/<name>` | Leases and signs of life; never in the backup |
| `lock`, `copying`, `reserve`, `socket`, `restoring/`, `replaced/` | Only in a directory (STO-1.8, STO-1.9, STO-4.1, STO-4.10); never in the backup |
| `backup.json`, `backup.sha256` | Only in a backup: its index, `nucifraga.backup`, and the hash of it (STO-4.2) |
| `cache/` | Only in `cache.path`; never in the backup |

`<id>` is `_` for a stream of which there is only one. `<p>`, a person, is the first 32 digits of the
HMAC-SHA-256 of their issuer, a byte 0 and their subject, with the key `names` (FMT-5.1), which is made
once and never changes, so that changing the installation key changes no name. Every `<id>`, `<p>` and name of
a key is in lower case (`[a-z0-9_-]`, 64 at most) and is not a name that Windows reserves, so that a backup
serves on every system.

- **FMT-3.2.** A batch is one object, a JSON list of stored events, in canonical form, created only if it does not exist, and its first number is always the one after the last event read. Two writers that read the same end choose the same name, so only one can create it. That is why the name does not carry the last number: with it, two batches of different length could both exist. Whoever reads a batch checks that its bytes are exactly the canonical form of what they say; otherwise, `NUC_STO_DAMAGED`.
- **FMT-3.3.** A stored event (`nucifraga.stored_event`) is: `n`, `kind`, `schema_version`, `at`, `replica`, `body` and `previous`, besides `contract` and `contract_version` (CON-1.1). In the first event of a stream, `previous` is the hash of exactly this document, which is not stored: `{"contract": "nucifraga.stream_start", "contract_version": "1.0.0", "kind": "<kind>", "id": "<id>"}`; in an audit chain, that of FMT-4.1. In the others `previous` is the hash (FMT-2.1) of the event before, **as it is stored**, that is, with its body encrypted if it is, so that chains can be verified without the keys and after removing a person. The body with content of a person is encrypted (STO-3); the rest is not, and holds no content.
- **FMT-3.4.** Expired streams are deleted once a day. A blob is deleted when no living stream names it for 24 hours; those of evidence, at the end of `retention.evidence`, although a stream names them. The list of heads of a seal is deleted when a later seal that names another list is already outside or, without an outside place, when there is one; its hash remains. What a person deletes does not wait for that: its key is destroyed at once (STO-3.7).
- **FMT-3.5.** `retention.backups` is the age of the oldest backup that is kept, as the administrator states it, because Nucifraga does not see the backups of others. With it, a person is told until when a backup can still open what they delete (STO-3.5).
- **FMT-3.6.** `format` holds the text `nucifraga <n>` and a line feed; in 0.1, `nucifraga 1`. The number goes up in every version that writes something that the one before does not read, be it a path, a kind of stream or a version of an event. That version writes the new number, replacing the file whole, before anything else. A greater number than its own is `NUC_DEL_STATE_NEWER`, in the storage and in a backup, looked at before the rest of `backup.json`. Any other content is `NUC_STO_DAMAGED`. With several replicas, the new version first works with the old number and writes only what the old one reads. It writes the new number when every replica with a sign of life of the last 60 seconds announces a version that reads it (ARC-3.7), and only then writes what is new. A running replica reads `format` again every 30 seconds, and stops writing if it is greater than its own. Until then, going back needs no restore; from then on, it does (STO-4.6).
- **FMT-3.7.** **The clock is not believed alone.** Before deleting what expired, the present instant is compared with that of the last seal. If it is earlier, or more than 48 hours later [Default], nothing expires and no mandate runs, and the administrator is told. It goes on when an administrator confirms the date, or by itself when the date of a token signed by the provider agrees within 5 minutes. While nobody can sign in yet (0.2), it waits.

## FMT-4 The record

- **FMT-4.1.** A record is an event of `audit/<replica>` whose body is `nucifraga.audit_record`. The `previous` of the first one is the hash of `{"contract": "nucifraga.audit_start", "contract_version": "1.0.0", "installation": "<id>", "replica": "<id>", "seal": "<hash of the last seal known>"}`, with `null` in `seal` if there is none. That document is the body of that first event.
- **FMT-4.2.** A replica is a random identifier made at each start; a chain is never continued by another.
- **FMT-4.3.** **A seal** (`nucifraga.seal`) holds the installation, its number, the instant, the hash of the seal before it, whether a passkey ever existed, and the last number and hash of **every** living audit chain, of `authority`, and the hash of **the list of heads** (`nucifraga.heads`): the last number and hash of every `proposal`, `mandate` and `uses` whose stream exists, in any state, ordered by kind and identifier. The list is a blob: the seal carries its hash by FMT-2.1 (`heads`) and the name of the blob (`heads_blob`). It is signed with the key of `audit.signing_key`. So neither the record nor the streams that decide who may do what can be shortened without being noticed. Seals are one single stream, `seals`: each seal is the body of a stored event, signed on its own. The instant and the hash of the seal before (`seal_before`, by FMT-2.6; `null` in the first one) are inside what is signed; the `previous` of the event is only that of its stream.
- **FMT-4.4.** What expires leaves a signed checkpoint (`nucifraga.audit_checkpoint`), with the number and hash of the last record deleted, so that the rest can still be verified.
- **FMT-4.5.** **The outside copy** is a directory or an object store (`audit.outside_copy`). It holds one file for each seal, only added, `<branch>/<number>.json`, with 12 digits; the first branch is `0001`. No file of its own begins with `ornis-`: that name is of the notes of `ornis`. Each file is `nucifraga.outside_seal`: the stored event of the seal, the events of `authority` and the lines of the list of heads that changed since the one before, and those that left because their stream expired; the first file of a branch has them all. With them anyone rebuilds the list and checks its hash. Changing the signing key is done with the old one in `audit.previous_signing_key`: at the start, the seal of the change is signed by both. Without it, the new key signs nothing until an administrator signs the change. The public keys, with their instants, are events of `authority`; if the old one was lost or stolen, an administrator signs the change, with the instant from which the old one is worth nothing, and it is recorded for ever.
- **FMT-4.6.** **The stream `authority`** holds what decides who may do what: passkeys by their public part, acceptances, withdrawals, successors, brake, programs, signed policy, the last configuration accepted (`nucifraga.configuration`: its hash, its sensitive values without secrets, and whether there ever was an outside place), and persons and contents removed. It has no names: a person is `<p>`. A removal has its instant and reaches only what was born before; whoever returns begins with a new key. As it is copied outside with the seals, a restore takes the last one and not that of the backup.
- **FMT-4.7.** At start, every hour, and with a mandate before each use, the end of these streams is compared with the last outside seal. A stream that left by its date, with its line among those that left, is not behind. If one is behind, it goes to `read_only` and says from where. If the outside place does not answer, AUD-2.4 applies.
- **FMT-4.8.** After a restore, the next seal continues from the last outside number, and names its hash and the gap (`nucifraga.restore`). If the outside place does not answer and it is opened to only reading (STO-4.4) or continues by APR-4.18, a new `<branch>` begins. **When it answers,** the branches are joined before going on: every removal and withdrawal of any of them is applied; no acceptance, passkey or mandate comes back to life by it; and an administrator sees the list.
- **FMT-4.9.** **The outside place has one owner.** It holds a file `installation`, equal to that of the storage and made with the first seal; with another one, it does not start, `NUC_DEL_CONFIGURATION`. A file is created only if it does not exist. If it exists with the same bytes, it is done. With others, two copies of one installation are writing: it goes to `read_only` with `NUC_AUD_BROKEN`. Any replica copies the seals that are missing, in order, whoever wrote them.

## FMT-5 Encryption

- **FMT-5.1.** Everything uses AES-256-GCM, with keys of 32 random bytes. What is stored is the nonce, 12 bytes; the encrypted text; and the tag, 16 bytes, in that order. Before a wrapped key goes, in clear, the path of the key that wraps it (`storage` for the installation key) and a line feed.

| Key | Kept in | Wrapped by |
|---|---|---|
| Installation key | A file outside the storage (`storage.key`) | — |
| `names`, for `<p>` | `keys/_/names` | Installation key |
| Of the company | `keys/_/company-<n>` | Installation key |
| Of a person | `keys/<p>/person-<n>` | Installation key |
| Of the secrets given on the screen (ADM-1.6) | `keys/_/secrets-<n>` | Installation key |
| Of a conversation or a grant | `keys/<p>/<id>` | That of the person |

- **FMT-5.2.** The associated data is a text in UTF-8, with a byte 0 between its parts: for an event, `event`, kind and identifier of its stream, and its number in decimal; for a blob, `blob` and the path of its key; for a wrapped key, `key` and its own path.
- **FMT-5.3.** An encrypted body is `{"key": "<path>", "data": "<base64url>"}`. An encrypted blob begins with the path of its key and a line feed; one that is not encrypted, with only a line feed.
- **FMT-5.4.** `nucifraga keys change <new key file>`, with the service stopped, writes every key of the first level again, wrapped by the new one, and touches nothing else; then the administrator puts the new file in `storage.key`. It opens every key with the one of `storage.key` or with the new one **before writing any**; if one does not open, `NUC_STO_KEY` and nothing is written. So, if it was cut, it is run again with the same new file. Each file is replaced whole: written beside, flushed, put in its place by a rename, and its folder flushed. The service opens all of them at its start, and with a key that does not serve it ends with `NUC_STO_KEY`. The old key file is kept while a backup made with it is kept. Destroying a key is deleting its object. An object store that keeps old versions would keep it: `check --connections` detects that and says so.
- **FMT-5.5.** `storage.key` and `audit.signing_key` are files with 32 random bytes in 64 hexadecimal digits, on one line, as `ornis` makes them (DLV-6.7 of `ornis`). Those of the second are the seed of an Ed25519 key. `nucifraga keys new <directory>` makes both, `storage.key` and `audit.key`, readable only by their owner, and refuses to write over existing ones. On Windows they take the permissions of their folder, and the command says so; `ornis` prepares that folder. `check` gives a note, not an error, if on Linux or macOS others can read one of them.
- **FMT-5.6.** **When something passes to another person** (DEL-4.1, APR-4.17), its key keeps its path, and is wrapped again by the key of the one who receives it, which is what its first line says. The owner is whoever wraps it. Removing a person destroys their keys of the first level and every key they wrap, whatever its path. The pass is an event of `authority`, with both `<p>`, and is applied again after a restore.

## FMT-6 The proof, for the module that checks it

A module that opens an act to Nucifraga can demand the signature of the person, and check it by itself.
Then not even a compromised Nucifraga changes anything there without a person.

- **FMT-6.1.** It travels in the header `Person-Proof`: base64url of the canonical JSON of the schema `person.proof`, 8 KiB at most. Neither names Nucifraga: any program can use the format, and no module depends on this one. It holds the envelope (APR-4.15), the number of the call that is being made, and what the passkey answered (FMT-2.3). **A mandate is not a proof:** it fixes limits and not exact calls. Where a module demands the proof, each act is signed one by one.
- **FMT-6.2.** The envelope holds, in order, the hash (FMT-2.1) of each call, a document `person.call`; the proof carries the envelope and only the document of the call that is being made, whose hash must be the one of its number. So the header does not grow with the number of calls. That document says: the module, by its public address; the method; the path with its query; the headers that condition it (`If-Match`, `Idempotency-Key`) with their values; the SHA-256 of the bytes of the body; and until when it is valid. The person goes by exact issuer and subject.
- **FMT-6.3.** **What the module checks, in this order.** (1) Size and schema, and that the installation and the module are its own. (2) That the document of the call has the hash that the envelope gives to its number, and that the request is that call: all that FMT-6.2 lists is equal. If the request brings a condition that the envelope does not have, it is refused. (3) That issuer and subject are those of the token of the request, and that the key is of that person (FMT-6.5). (4) The signature: type `webauthn.get`, challenge equal to the hash of the envelope, origin and site identifier of Nucifraga as the administrator of the module accepted them, and the marks of presence and verification of the person. (5) If that pair of envelope and call was already spent, the first outcome is returned and nothing is done, also after its end. (6) Only if it was not: that its time has not passed, with 60 seconds of tolerance, and that the key is in force.
- **FMT-6.4.** **Then it spends it.** The pair is written in the same transaction as the change, and is kept with its outcome until 24 hours [Default] after the end of the envelope.
- **FMT-6.5.** **The keys.** `GET /v1/authority/chain` gives a module, in order, every registration of a passkey or of a recovery key, successor, acceptance of an administrator and withdrawal, each with the envelope and the signature that made it. The module checks each link by the rules of APR-4.11, APR-4.14, APR-4.16, APR-4.17 and APR-4.18: a passkey is linked by another of the same person, by their recovery key, by the one that names it successor or by an accepted administrator, and serves after its 24 hours, except those that APR-4.11 lets serve at once. The administrator of the module accepts the first link once, comparing its fingerprint with that of `nucifraga verify-authority`; a new first link is asked again. The module reads the chain every 5 minutes [Default], and never accepts one that does not continue the last it read. **So Nucifraga carries the keys and cannot invent one:** what gives them trust is the first link, accepted outside Nucifraga by the administrator of the module, and each later one is signed by an earlier key. The module asks with a token of its own whose audience is Nucifraga, and an administrator registers it as a program (FLW-2.6) that may only read this. If it could not read it for 15 minutes, it refuses the acts that demand a proof.
- **FMT-6.6.** It applies to requests that come from a program of its list, never to what a person does in the module. It only demands more: whatever token and permission were asked, still are.
- **FMT-6.7.** Where it is demanded, **the person's passkey always signs, whatever the risk** (APR-6.4): neither the signature of the service (FMT-2.4) nor a mandate is enough. So it is for all that Ceyx opens by REQ-4.4.
- **FMT-6.8.** A refusal changes nothing and says which: it is missing, it expired, it is of another call, its key is unknown or withdrawn, or its signature is false.
- **FMT-6.9.** Nucifraga publishes the schema and a kit with good and refused examples of each point of FMT-6.3: of another act, another installation, another module, another address of the passkey, expired, repeated, and signed by a key that is not accepted. All that is signed can be calculated from the request alone, with the header that comes in it, without asking Nucifraga anything. A module adopts it without using code of Nucifraga.
- **FMT-6.10.** **Whose key it is, without names in the record.** In those envelopes the person goes as the SHA-256 of 32 random bytes, their issuer, a byte 0 and their subject. The random bytes, issuer and subject are kept with the key of the person (STO-3) and given beside the link, so the module checks that they match. On removing the person they are destroyed: the link still proves the chain, and says no name.
- **FMT-6.11.** **What it does not prevent.** A compromised service can keep quiet about a withdrawal, and then a stolen passkey would still serve in the module until somebody notices. So the module lets its own administrator refuse a key by its fingerprint, without Nucifraga. Nor does it prevent showing one thing and asking to sign another (THR-8): the short code of APR-4.12 is for that.
- **FMT-6.12.** **A module with its own list.** It may leave the chain aside and accept keys one by one, in its configuration: issuer, subject, public key as a JWK and address of the passkey. Then only the keys of the list count, withdrawing one is taking it out, which its administrator does by hand: when a passkey is withdrawn or its person is removed, Nucifraga shows its fingerprint to all administrators and says that it must be taken out of those lists; and neither the 24 hours nor the 15 minutes of FMT-6.5 apply. `nucifraga verify-authority --keys` prints, from a copy of the record and without the service, each public key as a JWK, its address, its fingerprint (RFC 7638) and the hash that stands for its person (FMT-6.10). The person gives their issuer, subject and random bytes, and the command checks that they match. **What it cannot give:** a passkey never shows its public part on the device, so whoever controls the service on the very day of the registration could put another one in its place. Checking the act that registered it, with the separate verifier and the outside seals and with its person present, finds a key put or changed in any other way, but not that one. So a key is accepted only if the service is trusted on the day it was registered; one accepted before the service was compromised is safe.
- **FMT-6.13.** **The chain also gives the endings that no passkey signed** (out of the group, asleep and awake again, cut, removed), signed by the key of the service and marked so. They only take power away; none gives it, except waking what slept. The module counts the 24 hours of a new key from the later of the instant of the link and the moment it first read it; `verify-authority`, from the instant of the first outside seal that names it. So a false clock of the service gains nothing.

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
| 13 | The body of a signed call changes by one byte | The module refuses it; nothing changes | FMT-6.3 |
| 14 | The same proof arrives twice, also after a restart of the module | One effect; the first outcome | FMT-6.4 |
| 15 | A passkey was withdrawn 6 minutes ago, and the module could read the chain | Refused | FMT-6.5 |
| 16 | A compromised service links a key of its own to an administrator, signed by a person who is not one | The module refuses the link | FMT-6.5 |
| 17 | The signed call had `If-Match`, and it arrives without it | Refused | FMT-6.3 |
| 18 | The chain comes back shorter than yesterday | It is not accepted, and the administrator of the module is told | FMT-6.5 |
| 19 | A module with its own list receives a proof whose key is in the chain and not in the list | Refused | FMT-6.12 |
