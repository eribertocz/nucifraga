# Changes

Written for whoever uses Nucifraga. Versions follow [semantic versioning](https://semver.org).

## Unreleased

Nothing that can be started yet.

- `nucifraga check --config <file>` looks at a configuration and at the files of its secrets, without starting anything, and
  says in Spanish or in English what to correct. With `--json` it answers with a `nucifraga.report`.
- `nucifraga keys new <directory>` makes the two keys that an installation needs, readable only by their owner. It never writes
  over a key.
- `nucifraga keys change <new key file> --config <file>` changes the key that opens everything that is kept. If it is cut, the
  same order ends it.
