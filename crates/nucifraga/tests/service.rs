//! The service itself, as a process: how it begins, what it answers and how it ends.

#[cfg(test)]
mod service {
    mod beginning;
    mod encrypted;
    mod ending;
    mod process;
    mod restored;
    #[cfg(target_os = "linux")]
    mod watched;
}
