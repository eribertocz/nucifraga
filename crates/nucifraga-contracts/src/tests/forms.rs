use crate::form::{Base64url, Figure, Form, Free, Moment};
use crate::{Json, Refusal, Shape, Text};

type Sentence = Text<Free, 1, 5>;
type Binary = Text<Base64url, 0, 100>;

#[test]
fn fmt_1_2_a_figure_is_a_text_with_the_decimals_that_its_module_gave() {
    for figure in [
        "0",
        "7",
        "-7",
        "1.5",
        "1.50",
        "0.0",
        "0.10",
        "-0.5",
        "-10.01",
        "99999999999999999999999999999999999999",
    ] {
        assert!(Figure::admits(figure), "{figure}");
    }
    for other in [
        "", "-", "-0.0", "-0", "-0.00", "1e3", "+1", "01", "-01", "01.5", ".5", "5.", "1.5.0",
        "1,5", " 1", "--1", "\u{661}",
    ] {
        assert!(!Figure::admits(other), "{other}");
    }
    let figure = |text: &str| Text::<Figure, 1, 41>::as_it_came(text.to_owned()).unwrap();
    assert!(figure("1.5") != figure("1.50"));
    assert_eq!(figure("1.50").to_json().canonical(), b"\"1.50\"");
}

#[test]
fn fmt_1_3_a_text_of_ours_is_normalized_and_one_of_a_module_is_not() {
    let (composed, apart) = ("n\u{e3}o", "na\u{303}o");
    assert_eq!(Sentence::ours(apart).unwrap().as_str(), composed);
    assert_eq!(Sentence::ours(composed).unwrap().as_str(), composed);
    let of_module = Sentence::as_it_came(apart.to_owned()).unwrap();
    assert_eq!(of_module.as_str(), apart);
    let read = Sentence::read(&of_module.to_json().canonical()).unwrap();
    assert_eq!(read.as_str(), apart);
}

/// The length that counts is that of the text which is kept.
#[test]
fn fmt_1_3_a_text_of_ours_is_measured_after_normalizing() {
    let apart = "a\u{303}".repeat(5);
    assert!(Sentence::ours(&apart).is_ok());
    assert_eq!(Sentence::as_it_came(apart), Err(Refusal::here("maxLength")));
    assert_eq!(Sentence::ours(""), Err(Refusal::here("minLength")));
}

#[test]
fn fmt_1_4_an_instant_has_milliseconds_and_is_in_utc() {
    for instant in [
        "2026-12-23T10:00:00.000Z",
        "0000-01-01T00:00:00.000Z",
        "9999-12-31T23:59:59.999Z",
        "2024-02-29T00:00:00.000Z",
        "2000-02-29T00:00:00.000Z",
    ] {
        assert!(Moment::admits(instant), "{instant}");
    }
    for other in [
        "",
        "2026-12-23T10:00:00Z",
        "2026-12-23T10:00:00.00Z",
        "2026-12-23T10:00:00.0000Z",
        "2026-12-23T10:00:00.000",
        "2026-12-23T10:00:00.000+00:00",
        "2026-12-23T10:00:00.000-05:00",
        "2026-12-23 10:00:00.000Z",
        "2026-12-23t10:00:00.000z",
        "2026-00-23T10:00:00.000Z",
        "2026-13-23T10:00:00.000Z",
        "2026-12-00T10:00:00.000Z",
        "2026-12-32T10:00:00.000Z",
        "2026-12-23T24:00:00.000Z",
        "2026-12-23T10:60:00.000Z",
        "2026-12-23T10:00:60.000Z",
        "+026-12-23T10:00:00.000Z",
        "2026-+1-23T10:00:00.000Z",
        "2026-02-30T00:00:00.000Z",
        "2024-02-30T00:00:00.000Z",
        "2027-02-29T00:00:00.000Z",
        "1900-02-29T00:00:00.000Z",
        "2026-04-31T00:00:00.000Z",
        "2026-06-31T00:00:00.000Z",
        "2026-09-31T00:00:00.000Z",
        "2026-11-31T00:00:00.000Z",
        "\u{e9}26-12-23T10:00:00.000Z",
    ] {
        assert!(!Moment::admits(other), "{other}");
    }
}

/// The vectors of RFC 4648, section 10, without filling, and the two digits that are not of the common base64.
#[test]
fn fmt_1_4_binary_values_go_in_base64url_without_filling() {
    for (bytes, text) in [
        (&b"f"[..], "Zg"),
        (b"fo", "Zm8"),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg"),
        (b"fooba", "Zm9vYmE"),
        (b"foobar", "Zm9vYmFy"),
        (b"\xfb\xff\xfe", "-__-"),
    ] {
        assert_eq!(Binary::of_bytes(bytes).unwrap().as_str(), text);
        let read = Binary::as_it_came(text.to_owned()).unwrap();
        assert_eq!(read.bytes(), bytes);
    }
    for other in ["Zg==", "Zm8=", "", "+//+", "Zm 9v", "Zm9v\n"] {
        assert!(Binary::as_it_came(other.to_owned()).is_err(), "{other}");
    }
    // Bits left over: they are not how any bytes are written.
    for other in ["A", "Zm9vY", "Zh", "Zm9"] {
        assert!(Binary::as_it_came(other.to_owned()).is_err(), "{other}");
    }
    assert_eq!(Binary::of_bytes(b""), Err(Refusal::here("pattern")));
}

#[test]
fn eng_1_13_a_text_is_not_printed() {
    let text = Sentence::ours("Ana").unwrap();
    assert!(!format!("{text:?}").contains("Ana"));
    assert!(
        !format!(
            "{:?}",
            Sentence::from_json(Json::Text("Ana Ana".to_owned()))
        )
        .contains("Ana")
    );
}
