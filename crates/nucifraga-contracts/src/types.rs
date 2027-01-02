//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

/// What remains of what expired of a chain: `nucifraga.audit_checkpoint`, version 1.
pub mod audit_checkpoint_1;
/// A record: `nucifraga.audit_record`, version 1.
pub mod audit_record_1;
/// The start of a chain: `nucifraga.audit_start`, version 1.
pub mod audit_start_1;
/// The index of a backup: `nucifraga.backup`, version 1.
pub mod backup_1;
/// An error: `nucifraga.error`, version 1.
pub mod error_1;
/// Functions that a module offers: `module.functions`, version 1.
pub mod functions_1;
/// A part of the list of heads: `nucifraga.heads`, version 1.
pub mod heads_1;
/// The index of the list of heads: `nucifraga.heads_index`, version 1.
pub mod heads_index_1;
/// The public keys that sign the seals: `nucifraga.keys`, version 1.
pub mod keys_1;
/// A file of the outside copy: `nucifraga.outside_seal`, version 1.
pub mod outside_seal_1;
/// What a command answers: `nucifraga.report`, version 1.
pub mod report_1;
/// A restore: `nucifraga.restore`, version 1.
pub mod restore_1;
/// A seal: `nucifraga.seal`, version 1.
pub mod seal_1;
/// What several contracts say in the same way.
pub mod shared;
/// A stored event: `nucifraga.stored_event`, version 1.
pub mod stored_event_1;
/// The start of a stream: `nucifraga.stream_start`, version 1.
pub mod stream_start_1;
/// What is done by one replica at a time: `nucifraga.work`, version 1.
pub mod work_1;
