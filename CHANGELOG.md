# Changes

Written for whoever uses Nucifraga. Versions follow [semantic versioning](https://semver.org).

## Unreleased

- **`nucifraga-verify`, a program apart that verifies the record without Nucifraga.** `nucifraga-verify --key <kid> [--storage
  <folder>] [--outside <folder>] [--language <es|en>] [--json]` looks at the data or a backup, at the outside copy, or at both, and
  names the first thing broken of each part. It needs no secret and no configuration, connects to nothing and writes nothing. It
  shares no code with the service.
- Every error of the configuration file says the file, the line and what to write: `/etc/nucifraga/nucifraga.toml, line 12: the value
  of server.listen_port is not valid.` Before, only one of a file that is not TOML said its line.
- **What was replaced, and how it is written now.** The sentences of `NUC_DEL_CONFIGURATION`, but that of a file that cannot be read,
  begin with the file and the line, `{file}, line {line}: `, or `{file}, línea {line}: ` in Spanish, and what comes after begins with a
  small letter. `The configuration file is not valid TOML at line 3.` is now `{file}, line 3: this is not valid TOML.` The code,
  `about` in the report of `--json` and the code of exit are the same. No key of the configuration changed.

## 0.1.0

The first version. It is installed, checked, backed up, restored and withdrawn. It starts, answers whether it is ready and stops in
order. It does nothing else yet: nobody signs in, and it connects to nothing outside.

Reviewed by its own project; without an independent outside review.

- It is published for Linux and macOS on both processors, for Windows, and as an image with only the program. It needs nothing
  else installed. Each file has its signature, and each archive its list of components.
- `ornis` can install it, back it up and upgrade it with what its release sheet says (C6 1.1).
- [The guide](docs/README.md), in English and in Spanish, says how to install it, back it up, restore it, upgrade it and take it
  away, and what to do when something fails.
- `nucifraga serve --config <file>` starts the service. It takes its storage, which it makes the first time, and answers
  `/healthz` and `/readyz` over TLS 1.3 or 1.2, or without encryption only on the computer itself. A renewed certificate is
  used without a restart: on `SIGHUP`, or in a minute. It writes its log in JSON Lines, and stops in order in less than 30
  seconds, also on Windows. It comes with service files for systemd and launchd.
- `nucifraga probe --config <file>` says whether the service that runs with that configuration is ready, and `nucifraga
  version` which one it is.
- `nucifraga check --config <file>` looks at a configuration and at the files of its secrets, without starting anything, and
  says in Spanish or in English what to correct. It refuses a storage on a disk of the network, a certificate that is not that of
  its key, and a folder or a key inside another of its folders. With `--json` it answers with a `nucifraga.report`.
- `nucifraga keys new <directory>` makes the two keys that an installation needs, readable only by their owner; on Windows, by
  whoever can open their folder. It never writes over a key.
- `nucifraga keys change <new key file> --config <file>` changes the key that opens everything that is kept. If it is cut, the
  same order ends it.
- `nucifraga backup <destination> --config <file>` copies all that is kept, with the service running or stopped. The copy is
  encrypted as it was, serves on any of the systems, and does not have the installation key: keep `storage.key` apart. If
  something is damaged it says what and makes no copy.
- `nucifraga verify-backup <source>` says whether a backup is complete and unaltered.
- `nucifraga restore <source> --config <file>` puts a backup in the place of what there is, with the service stopped. What there
  was is kept until `restore --keep`, and comes back with `restore --undo`. With `--to <directory>` it is rehearsed apart. If it
  is cut at any moment, the same order or the next start ends it, and two states are never mixed. If something that is not of
  Nucifraga is in the way, it names it and does not touch it.
