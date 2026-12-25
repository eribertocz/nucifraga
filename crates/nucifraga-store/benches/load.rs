//! How long a backup, its verification, its restore and the next start take with much kept (OPS-3.2, PRF-1.8). It does
//! nothing without arguments: `cargo bench --bench load -- <objects> <folder>`. With a million objects it is the state of the rule, 10 GB.

/// Their files are in the folder of this one.
mod load {
    pub(crate) mod measure;
    pub(crate) mod state;
}

use std::error::Error;
use std::path::Path;

type Outcome<T> = Result<T, Box<dyn Error>>;

fn main() -> Outcome<()> {
    let arguments = std::env::args().skip(1).filter(|one| one != "--bench");
    let arguments: Vec<String> = arguments.collect();
    if arguments.is_empty() {
        return Ok(());
    }
    let [objects, folder] = arguments.as_slice() else {
        return Err("give how many objects and a folder that does not exist".into());
    };
    load::measure::measure(Path::new(folder), objects.parse()?)
}
