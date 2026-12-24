//! Another reader of the canonical form, written apart from RFC 8785 and FMT-1. It shares no code with that of the
//! product: it takes the bytes one by one, and accepts only the canonical form of a document.

/// What it reads.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Tree {
    Null,
    Truth(bool),
    Number(i64),
    Text(String),
    List(Vec<Tree>),
    Object(Vec<(String, Tree)>),
}

/// Nothing, if these bytes are not the canonical form of a document.
pub(super) fn read(bytes: &[u8]) -> Option<Tree> {
    let mut rest = std::str::from_utf8(bytes).ok()?;
    let tree = value(&mut rest)?;
    rest.is_empty().then_some(tree)
}

fn eat(rest: &mut &str, word: &str) -> Option<()> {
    *rest = rest.strip_prefix(word)?;
    Some(())
}

fn value(rest: &mut &str) -> Option<Tree> {
    match rest.chars().next()? {
        'n' => eat(rest, "null").map(|()| Tree::Null),
        't' => eat(rest, "true").map(|()| Tree::Truth(true)),
        'f' => eat(rest, "false").map(|()| Tree::Truth(false)),
        '"' => text(rest).map(Tree::Text),
        '[' => list(rest),
        '{' => object(rest),
        _ => number(rest),
    }
}

fn number(rest: &mut &str) -> Option<Tree> {
    let end = rest
        .find(|one: char| one != '-' && !one.is_ascii_digit())
        .unwrap_or(rest.len());
    let (digits, after) = rest.split_at(end);
    let number: i64 = digits.parse().ok()?;
    let exact = number.abs() < 1 << 53;
    *rest = after;
    // Written again it is the same only if it had no zero before it and was not `-0`.
    (exact && number.to_string() == digits).then_some(Tree::Number(number))
}

fn list(rest: &mut &str) -> Option<Tree> {
    eat(rest, "[")?;
    let mut items = Vec::new();
    while !rest.starts_with(']') {
        if !items.is_empty() {
            eat(rest, ",")?;
        }
        items.push(value(rest)?);
    }
    eat(rest, "]").map(|()| Tree::List(items))
}

fn object(rest: &mut &str) -> Option<Tree> {
    eat(rest, "{")?;
    let mut members: Vec<(String, Tree)> = Vec::new();
    while !rest.starts_with('}') {
        if !members.is_empty() {
            eat(rest, ",")?;
        }
        let name = text(rest)?;
        let units = |name: &str| name.encode_utf16().collect::<Vec<u16>>();
        if members
            .last()
            .is_some_and(|(last, _)| units(last) >= units(&name))
        {
            return None;
        }
        eat(rest, ":")?;
        members.push((name, value(rest)?));
    }
    eat(rest, "}").map(|()| Tree::Object(members))
}

fn text(rest: &mut &str) -> Option<String> {
    eat(rest, "\"")?;
    let mut text = String::new();
    loop {
        let mut characters = rest.chars();
        let character = characters.next()?;
        *rest = characters.as_str();
        match character {
            '"' => return Some(text),
            '\\' => text.push(escaped(rest)?),
            '\0'..='\u{1f}' => return None,
            other => text.push(other),
        }
    }
}

/// The seven that have a letter or a sign, and any other control character by its number in lower case.
fn escaped(rest: &mut &str) -> Option<char> {
    let letters = [
        ("\"", '"'),
        ("\\", '\\'),
        ("b", '\u{8}'),
        ("f", '\u{c}'),
        ("n", '\n'),
        ("r", '\r'),
        ("t", '\t'),
    ];
    for (letter, character) in letters {
        if eat(rest, letter).is_some() {
            return Some(character);
        }
    }
    for number in 0..0x20_u8 {
        let character = char::from(number);
        let has_letter = letters.iter().any(|(_, one)| *one == character);
        if !has_letter && eat(rest, &format!("u00{number:02x}")).is_some() {
            return Some(character);
        }
    }
    None
}

#[test]
fn fmt_1_1_the_separate_reader_accepts_only_the_canonical_form() {
    for canonical in ["{}", "[]", "[0,-1]", r#"{"a":"\u001f\n","b":[null,true]}"#] {
        assert!(read(canonical.as_bytes()).is_some(), "{canonical}");
    }
    for other in [
        "",
        " {}",
        "{} ",
        "[1, 2]",
        "[1,]",
        "[01]",
        "[-0]",
        "[1.0]",
        "[1e3]",
        "[9007199254740992]",
        r#"{"b":1,"a":2}"#,
        r#"{"a":1,"a":2}"#,
        r#"["\/"]"#,
        r#"["\u000a"]"#,
        r#"["\u001F"]"#,
        "[\"\n\"]",
        "{\"\u{fb33}\":1,\"\u{1f602}\":2}",
    ] {
        assert!(read(other.as_bytes()).is_none(), "{other}");
    }
}
