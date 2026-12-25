# Changes

Written for whoever uses Nucifraga. Versions follow [semantic versioning](https://semver.org).

## Unreleased

It starts, answers whether it is ready and stops in order. It does nothing else yet.

- `nucifraga serve --config <file>` starts the service. It takes its storage, which it makes the first time, and answers
  `/healthz` and `/readyz` over TLS 1.3 or 1.2, or without encryption only on the computer itself. A renewed certificate is
  used without a restart: on `SIGHUP`, or in a minute. It writes its log in JSON Lines, and stops in order in less than 30
  seconds, also on Windows.
- `nucifraga probe --config <file>` says whether the service that runs with that configuration is ready, and `nucifraga
  version` which one it is.
- `nucifraga check` also refuses a storage on a disk of the network, and a certificate that is not that of its key.
- `nucifraga check --config <file>` looks at a configuration and at the files of its secrets, without starting anything, and
  says in Spanish or in English what to correct. With `--json` it answers with a `nucifraga.report`.
- `nucifraga keys new <directory>` makes the two keys that an installation needs, readable only by their owner. It never writes
  over a key.
- `nucifraga keys change <new key file> --config <file>` changes the key that opens everything that is kept. If it is cut, the
  same order ends it.
