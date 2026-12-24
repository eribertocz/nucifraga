//! The part of YAML with which the workflows are written: maps and lists by their spaces, lists between brackets of one
//! line, texts in blocks, quotes and comments. Anything else is refused with its line, never guessed.

/// A value of a workflow.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Node {
    Text(String),
    List(Vec<Node>),
    Map(Vec<(String, Node)>),
}

impl Node {
    pub(super) fn get(&self, key: &str) -> Option<&Self> {
        self.entries()
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }

    pub(super) fn entries(&self) -> &[(String, Self)] {
        match self {
            Self::Map(entries) => entries,
            _ => &[],
        }
    }

    pub(super) fn items(&self) -> &[Self] {
        match self {
            Self::List(items) => items,
            _ => &[],
        }
    }

    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Whether it is this word, or a list or a map that has it.
    pub(super) fn has(&self, word: &str) -> bool {
        match self {
            Self::Text(text) => text == word,
            Self::List(items) => items.iter().any(|item| item.has(word)),
            Self::Map(_) => self.get(word).is_some(),
        }
    }

    /// The words of a list, the keys of a map, or the only word.
    pub(super) fn names(&self) -> Vec<&str> {
        match self {
            Self::Text(text) => vec![text],
            Self::List(items) => items.iter().filter_map(Self::text).collect(),
            Self::Map(entries) => entries.iter().map(|(key, _)| key.as_str()).collect(),
        }
    }

    /// Every key, at any depth.
    pub(super) fn keys(&self) -> Vec<&str> {
        match self {
            Self::Text(_) => Vec::new(),
            Self::List(items) => items.iter().flat_map(Self::keys).collect(),
            Self::Map(entries) => entries
                .iter()
                .flat_map(|(key, value)| std::iter::once(key.as_str()).chain(value.keys()))
                .collect(),
        }
    }

    /// Every text that is inside, with the key that has it.
    pub(super) fn texts(&self) -> Vec<(&str, &str)> {
        match self {
            Self::Text(text) => vec![("", text)],
            Self::List(items) => items.iter().flat_map(Self::texts).collect(),
            Self::Map(entries) => entries
                .iter()
                .flat_map(|(key, value)| {
                    let inside = value.texts().into_iter();
                    inside.map(move |(name, text)| {
                        (if name.is_empty() { key.as_str() } else { name }, text)
                    })
                })
                .collect(),
        }
    }
}

/// A line that says something, with the spaces before it.
#[derive(Clone)]
struct Line<'a> {
    number: usize,
    indent: usize,
    text: &'a str,
}

/// It fails, with the line, if the text uses another part of YAML.
pub(super) fn read(content: &str) -> Result<Node, String> {
    let mut reader = Reader {
        lines: content
            .lines()
            .zip(1..)
            .map(|(line, number)| Line {
                number,
                indent: line.chars().take_while(|one| *one == ' ').count(),
                text: line.trim_start_matches(' ').trim_end(),
            })
            .collect(),
        at: 0,
    };
    let node = reader.node(0)?;
    match reader.peek() {
        Some(line) => Err(refused(&line, "it does not continue what is above")),
        None => Ok(node),
    }
}

fn refused(line: &Line<'_>, reason: &str) -> String {
    format!("line {}: {reason}: `{}`", line.number, line.text)
}

struct Reader<'a> {
    lines: Vec<Line<'a>>,
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next line that is not empty nor a comment.
    fn peek(&mut self) -> Option<Line<'a>> {
        while let Some(line) = self.lines.get(self.at) {
            if !line.text.is_empty() && !line.text.starts_with('#') {
                return Some(line.clone());
            }
            self.advance();
        }
        None
    }

    fn advance(&mut self) {
        self.at = self.at.saturating_add(1);
    }

    /// The map or the list that begins in the next line, which has at least these spaces.
    fn node(&mut self, least: usize) -> Result<Node, String> {
        match self.peek() {
            Some(line) if line.indent >= least && is_item(line.text) => self.list(line.indent),
            Some(line) if line.indent >= least => self.map(line.indent),
            _ => Ok(Node::Text(String::new())),
        }
    }

    fn list(&mut self, indent: usize) -> Result<Node, String> {
        let mut items = Vec::new();
        while let Some(line) = self
            .peek()
            .filter(|line| line.indent == indent && is_item(line.text))
        {
            let rest = line.text.trim_start_matches('-').trim_start();
            if rest.is_empty() {
                self.advance();
                items.push(self.node(indent.saturating_add(1))?);
            } else if split_key(rest).is_some() {
                // The first key of a map, in the line of its hyphen: it is read as if the hyphen were a space.
                let inner = indent
                    .saturating_add(line.text.len())
                    .saturating_sub(rest.len());
                if let Some(first) = self.lines.get_mut(self.at) {
                    *first = Line {
                        indent: inner,
                        text: rest,
                        ..line
                    };
                }
                items.push(self.map(inner)?);
            } else {
                self.advance();
                items.push(scalar(&line, rest)?);
            }
        }
        Ok(Node::List(items))
    }

    fn map(&mut self, indent: usize) -> Result<Node, String> {
        let mut entries: Vec<(String, Node)> = Vec::new();
        while let Some(line) = self
            .peek()
            .filter(|line| line.indent == indent && !is_item(line.text))
        {
            let (key, value) =
                split_key(line.text).ok_or_else(|| refused(&line, "it is not a key"))?;
            if entries.iter().any(|(name, _)| name == key) {
                return Err(refused(&line, "this key is repeated"));
            }
            self.advance();
            let value = match without_comment(value) {
                "" => self.inner(indent)?,
                "|" | "|-" | ">" | ">-" => Node::Text(self.block(indent)),
                value => scalar(&line, value)?,
            };
            entries.push((key.to_owned(), value));
        }
        Ok(Node::Map(entries))
    }

    /// What a key without a value has below: a list may begin in the same column as its key.
    fn inner(&mut self, indent: usize) -> Result<Node, String> {
        match self.peek() {
            Some(line) if line.indent == indent && is_item(line.text) => self.list(indent),
            _ => self.node(indent.saturating_add(1)),
        }
    }

    /// The lines of a text in a block, each one without the spaces of its left.
    fn block(&mut self, indent: usize) -> String {
        let mut text = String::new();
        while let Some(line) = self.lines.get(self.at) {
            if line.indent <= indent && !line.text.is_empty() {
                break;
            }
            text.push_str(line.text);
            text.push('\n');
            self.advance();
        }
        text
    }
}

fn is_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

/// `key: value`, or `key:` alone.
fn split_key(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text
        .split_once(": ")
        .or_else(|| Some((text.strip_suffix(':')?, "")))?;
    let simple = key
        .chars()
        .all(|one| one.is_alphanumeric() || "-_".contains(one));
    (simple && !key.is_empty()).then(|| (key, value.trim()))
}

fn without_comment(value: &str) -> &str {
    if value.starts_with('#') {
        return "";
    }
    if value.starts_with(['"', '\'']) {
        return value;
    }
    value
        .split_once(" #")
        .map_or(value, |(value, _)| value.trim_end())
}

fn scalar(line: &Line<'_>, value: &str) -> Result<Node, String> {
    let value = without_comment(value);
    if let Some(inside) = value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let items = inside
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty());
        return items
            .map(|item| scalar(line, item))
            .collect::<Result<_, _>>()
            .map(Node::List);
    }
    if value == "{}" {
        return Ok(Node::Map(Vec::new()));
    }
    for quote in ['"', '\''] {
        if let Some(rest) = value.strip_prefix(quote) {
            let inside = rest
                .strip_suffix(quote)
                .filter(|text| !text.contains([quote, '\\']));
            return inside
                .map(|text| Node::Text(text.to_owned()))
                .ok_or_else(|| refused(line, "a quoted text that this reader does not know"));
        }
    }
    if value.starts_with(['&', '*', '!', '{', '[', '|', '>', '%', '@', '`']) {
        return Err(refused(
            line,
            "a part of YAML that the workflows do not use",
        ));
    }
    Ok(Node::Text(value.to_owned()))
}
