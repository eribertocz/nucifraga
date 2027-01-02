//! The order of the crates and what each layer may do (ARC-2).

mod crates;
mod layers;
mod libraries;
mod order;
mod table;
mod trusted;
mod verifier;

pub(crate) use crates::{Member, check_crates, check_folders, read_members};
pub(crate) use layers::{check_module_names, check_pure_crates, check_purity};
pub(crate) use libraries::check_libraries;
pub(crate) use order::{Order, PATH as ORDER, SizeException};
pub(crate) use table::compare_crates;
pub(crate) use trusted::check_trusted;
pub(crate) use verifier::{FOLDER as VERIFIER_FOLDER, NAME as VERIFIER};

#[cfg(test)]
pub(crate) use layers::PURE;

#[cfg(test)]
mod tests;
