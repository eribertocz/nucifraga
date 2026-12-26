//! What is delivered, looked at from outside: the files of a version, its guide and what starts it as a service.

mod builds;
mod guide;
mod orders;
mod services;

// Packing uses the programs of Linux, and only a job of Linux packs.
#[cfg(target_os = "linux")]
mod packed;
