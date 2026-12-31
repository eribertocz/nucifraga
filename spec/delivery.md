# Delivery

## Purpose

State what a version contains, and how it is installed, upgraded and withdrawn.

**Depends on:** `behavior/administration.md`, `architecture/storage.md`, C6 of `ornis`.

## DEL-1 What is delivered

- **DEL-1.1.** From the first version, complete C6 as a `service`, in the newest version that the published checker knows: files for Linux, macOS (both processors) and Windows, and an image; with checksums, signature, provenance and list of components. Linux on ARM also.
- **DEL-1.2.** One program, with the screens inside from the version that brings the first one (0.3); and apart, from 0.2, `nucifraga-verify`, the small verifier of THR-7.6, in files of its own, because whoever audits does not need the service: `nucifraga-verify-<version>-<platform>`, with `.exe` on Windows, one program for each platform that does not need to be unpacked, and `nucifraga-verify-<version>-notices.txt`, with the licence, the notices and the version of each component. They are attached files of C6 (its DLV-3.4), listed in the checksums and each with its signature. It is not in the image nor in the archives. License Apache-2.0.
- **DEL-1.3.** The image has only the program and, as files that are not programs, `LICENSE` and `NOTICES`; without a system shell or administrator user. The program of Linux is static, built for musl, so it needs nothing of the system.
- **DEL-1.4.** What C6 asks and is easy to forget: works with glibc 2.34; the program of the image is the same, byte for byte; `LICENSE` and `NOTICES` at the root; one signature bundle for each file; components in CycloneDX with their licenses; release sheet with every generated secret and every place with state, caches included; log in JSON Lines (DLV-7.4); each exit code listed; archives and images that can be read in only one way, without links that leave them (DLV-3.8, DLV-3.9, DLV-14.11); a new entry in the compatibility table, which also attaches its previous form (CMP-7.4); ordered stop also on Windows; health answers that reveal nothing; published advisories; and the checker of `ornis` before publishing.
- **DEL-1.5.** Tags `v*` and the environment that signs and publishes are protected: the approval of the maintainer goes before the first signature, because a signature stays in a public register. The program of Windows has the same signature bundle as the others. If C6 asks for another one, it is a change of this rule.

## DEL-2 Installing

- **DEL-2.1.** `ornis` installs, connects and starts it at its assigned name and port. By hand: `nucifraga keys new`, a file of configuration (CFG-3), `nucifraga serve` and, from 0.3, `nucifraga enroll`.
- **DEL-2.2.** `nucifraga check` reads only the configuration and its secrets, and passes with what `ornis` writes although nothing else has started. `nucifraga check --connections` proves also storage, outside copy, measures, provider, modules and models (OPS-1.4). Neither changes anything, and both say in one sentence how to correct each failure.
- **DEL-2.3.** Commands, a closed list: `serve`, `check`, `probe`, `version`, `enroll`, `brake`, `sessions`, `aliases`, `support`, `withdraw`, `persons`, `keys`, `backup`, `verify-backup`, `restore`, `audit verify`, `verify-authority`, `replay`, `recalculate`, `exam`. The version of each one is in TXT-4.2; those that it does not name are of 0.1. Their exit codes are in OPS-1. Their form: `serve`, `check`, `probe`, `keys change <new key file> [--with-damage]`, `backup <destination> [--with-damage]` and `restore <source> [--to <directory>] [--old-key <file>]`, `restore <source> --again [--old-key <file>]`, `restore --undo`, `restore --keep`, each with `--config <file>`; and without it `version`, `keys new <directory>` and `verify-backup <source>`; from 0.2, `check --connections` and `audit verify [--key <kid>]`, with `--config <file>`. `--config` and its file are two arguments, what begins with `--` is never taken as the file, there is no default place, and `--json` goes anywhere after the command. The others are written the same way in the version that brings them. The texts are in `language`; without a configuration, or if it does not say one, in the language of the operating system if it is Spanish, and otherwise in English. That language is what the first of `LC_ALL`, `LC_MESSAGES` and `LANG` with a value says; Windows does not give them, so there it is English unless one is set.

## DEL-3 Upgrading

- **DEL-3.1.** Up to 1.0 the service stops for seconds to be upgraded, and the missions go on afterwards. `ornis` pauses the whole platform to upgrade it (UPG-1.10): missions wait and continue. It starts after the other modules and stops before them.
- **DEL-3.2.** Before it, `ornis` makes a copy. Returning to the previous version is restoring that copy (STO-4.6); if the upgrade did not end, `ornis` undoes it as STO-4.8 says. A start that migrates may last up to 60 minutes (UPG-1.20 of `ornis`), and says how much is left.
- **DEL-3.3.** **Support.** The last minor version, and the one before for 90 days from the next [Default], receive corrections of security and of loss of data. Before 1.0, only the last one.
- **DEL-3.4.** A withdrawn version is marked in its release and has an advisory, which `ornis` reads and tells the administrator. Nucifraga does not go out to look for it.

## DEL-4 Duties with the platform

- **DEL-4.1.** **What `ornis` asks for,** by command and through the local socket: `sessions end <file>`; `persons remove <file>` (IDN-4.6); `aliases apply <file>` with the accounts joined, and `aliases undo <file>`; and `persons without-passkey --count`, with one number and no names. The persons, each with issuer and subject, travel in the file, never as arguments, which other users of the computer can read. Each one is recorded and can be repeated without harm: a person unknown, removed or already joined counts as done. On joining, shared decisions pass at once to the person who remains; conversations and memory, when they prove to be both (PRV-4.3); grants, mandates and passkeys do not pass: they are given again. On separating, each thing returns to whom it was.
- **DEL-4.2.** It trusts the additional authorities of `tls_trust_bundle`.
- **DEL-4.3.** While it listens only on the computer itself it accepts `http://localhost:<port>` for its own address and for its issuer, and declares `loopback_http` (C6 1.1); in the mode `local`, its address is that of IDN-5.8. With any other address without `https` it refuses to start. `tls_certificate` and `tls_key` go together: without them it listens only on the computer itself, and on any other address it refuses to start.
- **DEL-4.4.** It keeps its table of what it needs from each module, and tells `ornis` the UTC hour of its nightly runs, so as not to coincide (DEP-4.3).
- **DEL-4.5.** **The common test of the platform (C2).** Nucifraga is one of its channels: with a precise reading (UND-1.5) it gives the same canonical figure, receipt and refusal as Ceyx and Accipiter, in Spanish and English, without a model or a secret from outside.
- **DEL-4.6.** The release sheet also states what is easy to forget: bindings and which keys, what it accepts and provides, resources, 30 seconds to stop, several issuers, an image also for ARM, the path of the workflow that signs, and each key of the configuration that was renamed or withdrawn since the previous minor version, with what is written now (DLV-11.4 of `ornis`, DEL-6).
- **DEL-4.7.** `ornis` keeps its requests to this module in an issue of this repository. It is answered, with what is adopted and in which version, by the maintainer or with their approval.
- **DEL-4.8.** As browsers reserve `__Host-` for `https`, with `http` on the computer itself (DEL-4.3) the cookie has a name of its own with the port in it, and everything else stays the same.
- **DEL-4.9.** **How those orders behave** (DLV-7.9, DLV-7.10 of `ornis`, C6 1.2). `sessions end` ends the sessions, stops the running missions and pauses the mandates of each person, ends their grants, and leaves their watches asleep until they sign in and give the grant again, but it is **not a cut** (IDN-4.7): whoever still has a role signs in again. The file is read once, not copied, and refused if its `order` is not that of the command. They end with 0 only when all is done and kept; otherwise with a code of the list, and what was done stays; without the service, 6. They write nothing on the standard output, except `persons without-passkey --count`, only the number, and `enroll --link`, only the link. No log and no output names a person. Each one ends in less than 2 minutes, or goes on inside and says that it is not done yet.

## Codes

`NUC_DEL_CONFIGURATION`, `NUC_DEL_STATE_NEWER`, `NUC_DEL_COMMAND`, `NUC_DEL_COMMAND_LATER`, `NUC_DEL_LISTEN`.

## DEL-5 Withdrawing

- **DEL-5.1.** The guide has the steps: last backup, stop, delete the program, its state and its keys, each named with its place. The other modules go on the same.
- **DEL-5.2.** Before that, one screen of the administrator, and `nucifraga withdraw --list`, says what stays outside: grants and clients at the provider, drafts and branches in the modules, keys accepted by hand, programs, proposals that wait and routines that will stop. With an administrator's signature, it ends the grants and mandates and withdraws the proposals.
- **DEL-5.3.** What belongs to the company (shared decisions, words, crafts and the record) is exported whole, in an open format, by an administrator, at any time and not only on leaving.

## DEL-6 What is replaced

Decided by the maintainer for every project of the platform ([`decisions/0010`](decisions/0010-compatibility.md)). It is mandatory, and wins over any other rule.

- **DEL-6.1.** **Up to 1.0, and 1.0 included, there is no backward compatibility, without exceptions.** 1.0 itself keeps nothing of 0.x. What is replaced is withdrawn in the same version, and only one form is left. All its code is deleted: what reads the old form, its notices and any converter; no command to convert is made. Using the old form is an ordinary error, which says the file, the line and what to write (CFG-1.5), and the person corrects it by hand. The list of changes says what changed and how it is written now.
- **DEL-6.2.** **After 1.0 there is.** What a later version replaces of what 1.0 has goes on working, with a notice that names the new form, until the next major version: what is replaced in 1.4 works in all of 1.x and is deleted in 2.0. Only a major version (X.0.0) withdraws something, and it is announced at least one minor version before. When that major version arrives, all the old code is deleted and only one form is left: using the old one is the ordinary error of DEL-6.1. The tests of compatibility of the major version before are deleted with it, and begin again from the new one.
- **DEL-6.3.** **Always, the data of whoever uses it is not lost:** on upgrading, it passes once to the new version, by itself and without a command (STO-4.5). Afterwards nothing reads the old form, and up to 1.0 the next minor version deletes that step too. This is not compatibility: nothing old goes on working.
- **DEL-6.4.** **Always, what another project reads has a version of its own:** contracts, schemas and API. It is not broken without a new version of the contract, and without telling the projects that use it at least one version before. A major version (X.0.0) accepts only one version of each contract, the new one. Telling them is writing outside this repository, so the maintainer authorizes each one (FLU-2.1).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The checker of C6 over the files of a version | No finding | DEL-1.1 |
| 2 | Upgrade in the middle of a mission | It ends, with no repeated effect | DEL-3.1 |
| 3 | Start an earlier version over new state | `NUC_DEL_STATE_NEWER`; nothing is touched | DEL-3.2 |
| 4 | Up to 1.0, and in 1.0, a configuration with a key that the version before had and this one replaced | An ordinary error, with the file, the line and what to write; it does not start | DEL-6.1 |
| 5 | After 1.0, the same within one major version | It works, with a notice that names the new form | DEL-6.2 |
| 6 | Upgrade over a storage of the previous minor version, cut at every step | Everything is there, in the new form, and nothing works with the old one | DEL-6.3 |
| 7 | 2.0.0 receives a document of a contract that it replaced | An ordinary error, which says the version that it accepts | DEL-6.4 |
| 8 | A schema changes what was valid, without a new major version of its contract | The check fails | DEL-6.4 |
