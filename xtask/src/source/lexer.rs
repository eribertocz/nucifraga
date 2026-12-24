//! Words and signs of a text in Rust. It does not judge whether the text compiles: the compiler does.

/// What a token is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    /// A name, a keyword or a lifetime.
    Word,
    /// What was between quotes, without them.
    Text,
    Number,
    Sign,
}

/// A word, text, number or sign, with its line and whether it belongs to a test.
#[derive(Clone, Debug)]
pub(crate) struct Token {
    pub(crate) kind: Kind,
    pub(crate) text: String,
    pub(crate) line: usize,
    pub(crate) test: bool,
}

/// Signs of two characters that are read as one.
const DOUBLE_SIGNS: [[char; 2]; 3] = [[':', ':'], ['-', '>'], ['=', '>']];

pub(crate) fn read(content: &str) -> Vec<Token> {
    let mut reader = Reader {
        characters: content.chars().collect(),
        at: 0,
        line: 1,
        tokens: Vec::new(),
    };
    while let Some(character) = reader.peek(0) {
        reader.step(character);
    }
    reader.tokens
}

struct Reader {
    characters: Vec<char>,
    at: usize,
    line: usize,
    tokens: Vec<Token>,
}

impl Reader {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.characters.get(self.at.saturating_add(ahead)).copied()
    }

    fn next(&mut self) -> Option<char> {
        let character = self.peek(0)?;
        self.at = self.at.saturating_add(1);
        if character == '\n' {
            self.line = self.line.saturating_add(1);
        }
        Some(character)
    }

    fn skip(&mut self, count: usize) {
        for _ in 0..count {
            self.next();
        }
    }

    fn push(&mut self, kind: Kind, text: String, line: usize) {
        self.tokens.push(Token {
            kind,
            text,
            line,
            test: false,
        });
    }

    fn step(&mut self, character: char) {
        match (character, self.peek(1)) {
            ('/', Some('/')) => self.line_comment(),
            ('/', Some('*')) => self.block_comment(),
            ('"', _) => self.quoted('"'),
            ('\'', _) => self.quote(),
            _ if character.is_whitespace() => self.skip(1),
            _ if character.is_alphabetic() || character == '_' => self.word(),
            _ if character.is_ascii_digit() => {
                let line = self.line;
                let text = self.while_word();
                self.push(Kind::Number, text, line);
            }
            (first, Some(second)) if DOUBLE_SIGNS.contains(&[first, second]) => {
                let line = self.line;
                self.skip(2);
                self.push(Kind::Sign, String::from_iter([first, second]), line);
            }
            _ => {
                let line = self.line;
                self.skip(1);
                self.push(Kind::Sign, character.to_string(), line);
            }
        }
    }

    fn line_comment(&mut self) {
        while self.peek(0).is_some_and(|character| character != '\n') {
            self.next();
        }
    }

    /// A comment of this kind may hold others inside.
    fn block_comment(&mut self) {
        let mut depth: usize = 0;
        loop {
            match (self.peek(0), self.peek(1)) {
                (Some('/'), Some('*')) => {
                    self.skip(2);
                    depth = depth.saturating_add(1);
                }
                (Some('*'), Some('/')) => {
                    self.skip(2);
                    depth = depth.saturating_sub(1);
                }
                (Some(_), _) => self.skip(1),
                (None, _) => return,
            }
            if depth == 0 {
                return;
            }
        }
    }

    fn while_word(&mut self) -> String {
        let mut text = String::new();
        while let Some(character) = self.peek(0) {
            if !(character.is_alphanumeric() || character == '_') {
                break;
            }
            text.push(character);
            self.next();
        }
        text
    }

    /// A word, or the letters that go before a text, as in `br#"…"#`.
    fn word(&mut self) {
        let line = self.line;
        let word = self.while_word();
        let hashes = (0..)
            .take_while(|ahead| self.peek(*ahead) == Some('#'))
            .count();
        let raw = matches!(word.as_str(), "r" | "br" | "cr");
        if raw && self.peek(hashes) == Some('"') {
            self.raw_text(hashes);
        } else if matches!(word.as_str(), "b" | "c") && self.peek(0) == Some('"') {
            self.quoted('"');
        } else if word == "b" && self.peek(0) == Some('\'') {
            self.quoted('\'');
        } else if raw && hashes == 1 {
            // A raw name, `r#type`: the next turn reads the name.
            self.skip(1);
        } else {
            self.push(Kind::Word, word, line);
        }
    }

    fn raw_text(&mut self, hashes: usize) {
        let line = self.line;
        self.skip(hashes.saturating_add(1));
        let mut text = String::new();
        while let Some(character) = self.next() {
            if character == '"' && (0..hashes).all(|ahead| self.peek(ahead) == Some('#')) {
                self.skip(hashes);
                break;
            }
            text.push(character);
        }
        self.push(Kind::Text, text, line);
    }

    fn quoted(&mut self, end: char) {
        let line = self.line;
        self.skip(1);
        let mut text = String::new();
        while let Some(character) = self.next() {
            if character == end {
                break;
            }
            text.push(character);
            if character == '\\' {
                text.extend(self.next());
            }
        }
        self.push(Kind::Text, text, line);
    }

    /// `'a'` is a character and `'a` a lifetime.
    fn quote(&mut self) {
        if self.peek(1) == Some('\\') || self.peek(2) == Some('\'') {
            return self.quoted('\'');
        }
        let line = self.line;
        self.skip(1);
        let name = self.while_word();
        self.push(Kind::Word, format!("'{name}"), line);
    }
}

/// Marks what exists only in tests: each `#[test]` and each `#[cfg(test)]`, with the item that follows it.
pub(crate) fn mark_tests(tokens: &mut [Token]) {
    let mut from = 0;
    while from < tokens.len() {
        let end = attribute_end(tokens, from);
        let of_test = tokens.get(from..end).is_some_and(is_of_test);
        if !of_test {
            from = end.max(from.saturating_add(1));
            continue;
        }
        let end = item_end(tokens, end);
        if let Some(item) = tokens.get_mut(from..end) {
            item.iter_mut().for_each(|token| token.test = true);
        }
        from = end;
    }
}

/// The position after the attribute that begins here, or this same position if none does.
fn attribute_end(tokens: &[Token], from: usize) -> usize {
    let begins = tokens.get(from).is_some_and(|token| is_sign(token, "#"));
    let opens = from.saturating_add(1);
    if begins && tokens.get(opens).is_some_and(|token| is_sign(token, "[")) {
        closing(tokens, opens)
    } else {
        from
    }
}

fn is_of_test(attribute: &[Token]) -> bool {
    let words: Vec<&str> = attribute
        .iter()
        .filter(|token| token.kind == Kind::Word)
        .map(|token| token.text.as_str())
        .collect();
    match words.split_first() {
        Some((&"cfg", rest)) => rest.contains(&"test") && !rest.contains(&"not"),
        Some((_, _)) => words.last() == Some(&"test"),
        None => false,
    }
}

/// The position after the item that begins here: its other attributes, and up to its `;` or the end of its braces.
fn item_end(tokens: &[Token], mut from: usize) -> usize {
    while let Some(token) = tokens.get(from) {
        if is_sign(token, ";") {
            return from.saturating_add(1);
        }
        if is_sign(token, "{") {
            return closing(tokens, from);
        }
        from = if is_sign(token, "(") || is_sign(token, "[") {
            closing(tokens, from)
        } else {
            from.saturating_add(1)
        };
    }
    tokens.len()
}

/// The position after the sign that closes the one that opens here.
pub(crate) fn closing(tokens: &[Token], opens: usize) -> usize {
    let mut depth: usize = 0;
    for (at, token) in tokens.iter().enumerate().skip(opens) {
        if token.kind != Kind::Sign {
            continue;
        }
        match token.text.as_str() {
            "(" | "[" | "{" => depth = depth.saturating_add(1),
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => continue,
        }
        if depth == 0 {
            return at.saturating_add(1);
        }
    }
    tokens.len()
}

pub(crate) fn is_sign(token: &Token, sign: &str) -> bool {
    token.kind == Kind::Sign && token.text == sign
}
