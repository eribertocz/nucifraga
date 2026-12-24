//! The published vectors of RFC 8785: its section 3.2.3, and the files of `testdata` of its reference implementation.

use crate::{Json, Refusal};

/// A document and its canonical form.
const VECTORS: [(&str, &str); 6] = [
    (
        r#"[
  56,
  {
    "d": true,
    "10": null,
    "1": [ ]
  }
]"#,
        r#"[56,{"1":[],"10":null,"d":true}]"#,
    ),
    (
        "{\n  \"peach\": \"This sorting order\",\n  \"p\u{e9}ch\u{e9}\": \"is wrong according to French\",\n  \"p\u{ea}che\": \"but canonicalization MUST\",\n  \"sin\":   \"ignore locale\"\n}",
        "{\"peach\":\"This sorting order\",\"p\u{e9}ch\u{e9}\":\"is wrong according to French\",\"p\u{ea}che\":\"but canonicalization MUST\",\"sin\":\"ignore locale\"}",
    ),
    (
        r#"{
  "Unnormalized Unicode":"A\u030a"
}"#,
        "{\"Unnormalized Unicode\":\"A\u{30a}\"}",
    ),
    (
        r#"{
  "\u20ac": "Euro Sign",
  "\r": "Carriage Return",
  "\u000a": "Newline",
  "1": "One",
  "\u0080": "Control\u007f",
  "\ud83d\ude02": "Smiley",
  "\u00f6": "Latin Small Letter O With Diaeresis",
  "\ufb33": "Hebrew Letter Dalet With Dagesh",
  "</script>": "Browser Challenge"
}"#,
        "{\"\\n\":\"Newline\",\"\\r\":\"Carriage Return\",\"1\":\"One\",\"</script>\":\"Browser Challenge\",\"\u{80}\":\"Control\u{7f}\",\"\u{f6}\":\"Latin Small Letter O With Diaeresis\",\"\u{20ac}\":\"Euro Sign\",\"\u{1f602}\":\"Smiley\",\"\u{fb33}\":\"Hebrew Letter Dalet With Dagesh\"}",
    ),
    // The two that have numbers with a point or an exponent, without those numbers.
    (
        r#"{
  "1": {"f": {"f": "hi","F": 5} ,"\n": 56},
  "10": { },
  "": "empty",
  "a": { },
  "111": [ {"e": "yes","E": "no" } ],
  "A": { }
}"#,
        r#"{"":"empty","1":{"\n":56,"f":{"F":5,"f":"hi"}},"10":{},"111":[{"E":"no","e":"yes"}],"A":{},"a":{}}"#,
    ),
    (
        r#"{
  "string": "\u20ac$\u000F\u000aA'\u0042\u0022\u005c\\\"\/",
  "literals": [null, true, false]
}"#,
        "{\"literals\":[null,true,false],\"string\":\"\u{20ac}$\\u000f\\nA'B\\\"\\\\\\\\\\\"/\"}",
    ),
];

#[test]
fn fmt_1_1_the_published_vectors_give_their_canonical_form() {
    for (document, canonical) in VECTORS {
        let written = Json::read(document.as_bytes()).unwrap().canonical();
        assert_eq!(String::from_utf8(written).unwrap(), canonical);
        assert_eq!(
            Json::read(canonical.as_bytes()).unwrap().canonical(),
            canonical.as_bytes()
        );
    }
}

/// `structures.json` and `values.json` as they are published.
#[test]
fn fmt_1_2_the_published_vectors_with_a_point_or_an_exponent_are_refused() {
    for document in [
        r#"{"1": {"f": {"f": "hi","F": 5} ,"\n": 56.0}}"#,
        "[333333333.33333329]",
        "[1E30]",
        "[4.50]",
        "[2e-3]",
        "[0.000000000000000000000000001]",
    ] {
        assert_eq!(
            Json::read(document.as_bytes()),
            Err(Refusal::NotJson),
            "{document}"
        );
    }
}
