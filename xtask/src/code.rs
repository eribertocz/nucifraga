//! How the code is written (ENG-1), where the compiler does not look.

mod discards;
mod forms;
mod globals;
mod manifests;
mod parameters;
mod queues;
mod size;

pub(crate) use discards::check_discards;
pub(crate) use forms::check_forms;
pub(crate) use globals::check_globals;
pub(crate) use manifests::check_manifests;
pub(crate) use parameters::check_parameters;
pub(crate) use queues::check_queues;
pub(crate) use size::check_size;

#[cfg(test)]
mod tests;
