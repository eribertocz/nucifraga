//! The order of the crates and what each layer may do (ARC-2).

mod crates;
mod layers;
mod order;
mod trusted;

pub(crate) use crates::{Member, check_crates, read_members};
pub(crate) use layers::{check_module_names, check_purity};
pub(crate) use order::{Order, SizeException};
pub(crate) use trusted::check_trusted;

#[cfg(test)]
mod tests;
