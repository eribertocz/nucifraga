use crate::form::Free;
use crate::{DistinctList, Json, List, Refusal, Shape, Text, Whole};

type Word = Text<Free, 0, 9>;

fn refusal<T: Shape>(document: &str) -> Option<(String, &'static str)> {
    match T::read(document.as_bytes()) {
        Ok(_) => None,
        Err(Refusal::OutOfSchema { at, keyword }) => Some((at, keyword)),
        Err(Refusal::NotJson) => panic!("{document}"),
    }
}

fn at(place: &str, keyword: &'static str) -> Option<(String, &'static str)> {
    Some((place.to_owned(), keyword))
}

#[test]
fn con_1_5_a_number_stays_within_its_limits() {
    type Small = Whole<1, 6>;
    assert_eq!(refusal::<Small>("1"), None);
    assert_eq!(refusal::<Small>("6"), None);
    assert_eq!(refusal::<Small>("0"), at("", "minimum"));
    assert_eq!(refusal::<Small>("7"), at("", "maximum"));
    assert_eq!(refusal::<Small>("\"1\""), at("", "type"));
    assert_eq!(Small::new(3).unwrap().get(), 3);
}

#[test]
fn con_1_5_a_text_is_measured_in_characters() {
    assert_eq!(
        refusal::<Word>("\"\u{1f602}\u{1f602}\u{1f602}\u{1f602}\""),
        None
    );
    assert_eq!(refusal::<Word>("\"1234567890\""), at("", "maxLength"));
    assert_eq!(refusal::<Word>("1"), at("", "type"));
}

#[test]
fn con_1_5_a_list_stays_within_its_limits_and_its_items_say_where_they_fail() {
    type Words = List<Word, 1, 2>;
    assert_eq!(refusal::<Words>(r#"["a", "a"]"#), None);
    assert_eq!(refusal::<Words>("[]"), at("", "minItems"));
    assert_eq!(refusal::<Words>(r#"["a", "b", "c"]"#), at("", "maxItems"));
    assert_eq!(refusal::<Words>(r#"["a", 1]"#), at("/1", "type"));
    assert_eq!(refusal::<Words>("{}"), at("", "type"));
    let words = Words::read(br#"["a", "b"]"#).unwrap();
    assert_eq!(words.items().len(), 2);
    assert_eq!(words.to_json().canonical(), br#"["a","b"]"#);
}

#[test]
fn con_1_5_a_distinct_list_has_nothing_twice() {
    type Words = DistinctList<Word, 0, 3>;
    assert_eq!(refusal::<Words>(r#"["b", "a"]"#), None);
    assert_eq!(
        refusal::<Words>(r#"["b", "a", "b"]"#),
        at("", "uniqueItems")
    );
    assert_eq!(
        refusal::<Words>(r#"["a", "b", "c", "d"]"#),
        at("", "maxItems")
    );
    let words = Words::new(vec![Word::ours("b").unwrap(), Word::ours("a").unwrap()]).unwrap();
    assert_eq!(words.items()[0].as_str(), "b");
    assert_eq!(words.to_json().canonical(), br#"["b","a"]"#);
}

#[test]
fn con_1_1_a_value_or_null_says_nothing_else() {
    type Maybe = Option<Whole<1, 6>>;
    assert_eq!(Maybe::read(b"null"), Ok(None));
    assert_eq!(Maybe::read(b"2"), Ok(Some(Whole::new(2).unwrap())));
    assert_eq!(refusal::<Maybe>("9"), at("", "oneOf"));
    assert_eq!(None::<Whole<1, 6>>.to_json(), Json::Null);
    assert_eq!(Maybe::read(b"2").unwrap().to_json().canonical(), b"2");
}
