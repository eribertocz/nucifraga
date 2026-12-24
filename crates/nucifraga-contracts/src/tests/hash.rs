use crate::{Contract, Hash, Json, Refusal, Shape, hash};

/// Any document, with the contract that a test gives it.
struct Invented<const MAJOR: u64>(Json);
struct Other(Json);

impl<const MAJOR: u64> Shape for Invented<MAJOR> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        Ok(Self(json))
    }
    fn to_json(&self) -> Json {
        self.0.clone()
    }
}

impl<const MAJOR: u64> Contract for Invented<MAJOR> {
    const NAME: &'static str = "invented.one";
    const MAJOR: u64 = MAJOR;
}

impl Shape for Other {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        Ok(Self(json))
    }
    fn to_json(&self) -> Json {
        self.0.clone()
    }
}

impl Contract for Other {
    const NAME: &'static str = "invented.other";
    const MAJOR: u64 = 1;
}

fn hash_of<T: Contract>(document: &str) -> String {
    hash(&T::read(document.as_bytes()).unwrap())
        .as_str()
        .to_owned()
}

/// The expected one was calculated apart: `printf 'invented.one\0001\000{"a":1,"b":"x"}' | sha256sum`.
#[test]
fn fmt_2_1_the_hash_is_that_of_the_contract_its_major_version_and_the_canonical_form() {
    assert_eq!(
        hash_of::<Invented<1>>(r#"{"b": "x", "a": 1}"#),
        "2a6bbb477c7f4970b234a2f8093bedf28ce051ed87dfd19c33b2c42ac6ecb2fe"
    );
}

#[test]
fn fmt_2_1_the_same_content_in_two_contracts_has_two_hashes() {
    let one = hash_of::<Invented<1>>("{}");
    assert_ne!(one, hash_of::<Other>("{}"));
    assert_ne!(one, hash_of::<Invented<2>>("{}"));
    assert_ne!(one, hash_of::<Invented<1>>(r#"{"a": 1}"#));
}

#[test]
fn fmt_2_1_the_signatures_do_not_change_the_hash() {
    let without = hash_of::<Invented<1>>(r#"{"a": 1}"#);
    assert_eq!(
        without,
        hash_of::<Invented<1>>(r#"{"a": 1, "signatures": [{"kid": "k"}]}"#)
    );
    // Only its own member: one inside it is part of what it says.
    assert_ne!(
        hash_of::<Invented<1>>(r#"{"a": {}}"#),
        hash_of::<Invented<1>>(r#"{"a": {"signatures": []}}"#)
    );
}

/// The vectors of FIPS 180-2.
#[test]
fn fmt_2_1_the_hash_of_bytes_is_their_sha_256_in_lower_case_digits() {
    for (bytes, digits) in [
        (
            &b""[..],
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
    ] {
        assert_eq!(Hash::of_bytes(bytes).as_str(), digits);
    }
}
