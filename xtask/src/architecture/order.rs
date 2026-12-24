//! `architecture/order.toml`.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::problem::Problem;
use crate::repository::Repository;

pub(crate) const PATH: &str = "architecture/order.toml";

/// The order of the crates and its lists.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Order {
    layer: Vec<Layer>,
    pub(super) shared: Vec<Shared>,
    #[serde(default)]
    pub(super) library: Vec<Library>,
    pub(super) trusted: TrustedCrates,
    pub(super) marked: MarkedFiles,
    two_reviews: TwoReviews,
    #[serde(default)]
    pub(crate) exception: Vec<SizeException>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    number: u8,
    crates: Vec<String>,
}

/// A library that several crates may name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Shared {
    pub(super) library: String,
    /// Every crate of this layer or of a higher one.
    from_layer: Option<u8>,
    #[serde(default)]
    crates: Vec<String>,
    /// The only module of the library that a crate may name.
    #[serde(default)]
    pub(super) only: BTreeMap<String, String>,
}

/// A library with the only crate that names it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Library {
    pub(super) name: String,
    #[serde(rename = "crate")]
    owner: String,
}

/// Crates that are trusted whole.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TrustedCrates {
    pub(super) crates: Vec<String>,
    pub(super) maximum: usize,
}

/// Files of other crates that are trusted.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MarkedFiles {
    pub(super) files: Vec<String>,
    pub(super) maximum: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TwoReviews {
    crates: Vec<String>,
    libraries: Vec<String>,
}

/// A file or a function that the maintainer accepted beyond its limit of lines.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SizeException {
    pub(crate) file: String,
    pub(crate) function: Option<String>,
    pub(crate) reason: String,
}

impl Order {
    /// It fails, naming the file, if the order is not there or has another shape.
    pub(crate) fn read(repository: &Repository) -> Result<Self, Problem> {
        repository.read_toml(PATH)
    }

    /// The order that an earlier commit had. It fails if its text has another shape.
    pub(crate) fn of_text(text: &str) -> Result<Self, Problem> {
        toml::from_str(text).map_err(|error| Problem::new(PATH, error))
    }

    pub(crate) fn layer_of(&self, name: &str) -> Option<u8> {
        self.layer
            .iter()
            .find(|layer| layer.crates.iter().any(|one| one == name))
            .map(|layer| layer.number)
    }

    /// Every crate with its layer.
    pub(super) fn crates(&self) -> impl Iterator<Item = (u8, &str)> {
        let layers = self.layer.iter();
        layers.flat_map(|layer| {
            layer
                .crates
                .iter()
                .map(|name| (layer.number, name.as_str()))
        })
    }

    /// Whether a crate may name a library in what it delivers (ARC-2.3).
    pub(super) fn lets(&self, name: &str, layer: u8, library: &str) -> bool {
        let shared = self.shared.iter().find(|one| one.library == library);
        shared.is_some_and(|shared| shared.admits(name, layer))
            || self
                .library
                .iter()
                .any(|one| one.name == library && one.owner == name)
    }

    /// Whether a file is trusted by itself, and not with its whole crate (ARC-2.5).
    pub(crate) fn marks(&self, path: &str) -> bool {
        self.marked.files.iter().any(|file| file == path)
    }

    /// Whether a changed file asks for two reviews by its place (FLU-1.3).
    pub(crate) fn asks_for_two_reviews(&self, path: &str) -> bool {
        self.marks(path)
            || is_of_crates(path, &self.trusted.crates)
            || is_of_crates(path, &self.two_reviews.crates)
    }

    /// The libraries of cryptography, as the code names them.
    pub(crate) fn cryptography(&self) -> Vec<String> {
        let names = self.two_reviews.libraries.iter();
        names.map(|name| name.replace('-', "_")).collect()
    }
}

impl Shared {
    pub(super) fn admits(&self, name: &str, layer: u8) -> bool {
        self.from_layer.is_some_and(|first| layer >= first)
            || self.crates.iter().any(|one| one == name)
    }
}

fn is_of_crates(path: &str, crates: &[String]) -> bool {
    let owner = path
        .strip_prefix("crates/")
        .and_then(|rest| rest.split('/').next());
    owner.is_some_and(|owner| crates.iter().any(|one| one == owner))
}
