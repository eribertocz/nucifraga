//! The service itself, as a process: how it begins, what it answers and how it ends.

#[cfg(test)]
#[path = "service"]
mod tests {
    mod beginning;
    mod encrypted;
    mod ending;
    mod process;
    #[cfg(target_os = "linux")]
    mod watched;
}
