use super::{notices, without_marks};
use crate::dependencies::Delivered;
use crate::tests::invented::Invented;

/// A library whose files are in this folder of the repository.
fn library(invented: &Invented, name: &str) -> Delivered {
    Delivered {
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        license: "MIT".to_owned(),
        folder: invented.repository.root().join(name),
    }
}

#[test]
fn del_1_4_the_text_of_each_licence_goes_once_with_everything_that_has_it() {
    let invented = Invented::new(&[
        ("a/LICENSE-MIT", "Permission is granted.\r\n"),
        ("a/README.md", "Not this."),
        ("b/license.txt", "Permission is granted.\n\n"),
        ("b/NOTICE", "Made by b."),
    ]);
    let libraries = [library(&invented, "a"), library(&invented, "b")];
    let others = [("musl", "Of musl.\n".to_owned())];
    let notices = notices("The list.\n", &libraries, &others).unwrap();
    let line = super::LINE;
    let expected = format!(
        "The list.\n{line}a 1.0.0, b 1.0.0:\n\nPermission is granted.\n{line}b 1.0.0:\n\nMade by b.\n{line}musl:\n\nOf musl.\n"
    );
    assert_eq!(notices, expected);
}

#[test]
fn del_1_4_a_library_without_the_text_of_its_licence_is_not_delivered() {
    let invented = Invented::new(&[("a/README.md", "MIT")]);
    let refused = notices("", &[library(&invented, "a")], &[]).unwrap_err();
    assert!(refused.to_string().starts_with("a 1.0.0: "), "{refused}");
}

#[test]
fn del_1_4_a_page_is_written_as_text() {
    let page =
        "<html>\n<p>One &#60;one@example.com&#62;</p>\n\n<b>two</b> &amp;#34; &#34;three&#34;\n";
    assert_eq!(
        without_marks(page),
        "One <one@example.com>\ntwo &#34; \"three\"\n"
    );
}
