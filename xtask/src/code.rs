//! How the code is written (ENG-1), where the compiler does not look.

mod discards;
mod globals;
mod inheritance;
mod parameters;
mod queues;
mod size;

pub(crate) use discards::check_discards;
pub(crate) use globals::check_globals;
pub(crate) use inheritance::{check_inheritance, check_silenced};
pub(crate) use parameters::check_parameters;
pub(crate) use queues::check_queues;
pub(crate) use size::check_size;

#[cfg(test)]
mod tests;
