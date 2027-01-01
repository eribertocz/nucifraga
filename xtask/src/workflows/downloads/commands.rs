//! The commands of a step, read as the shell does. What may hide another command is refused, never guessed.

/// What goes before a command, in its same line.
const BEFORE: [&str; 6] = ["!", "do", "elif", "else", "if", "then"];
/// What ends something and is no command.
const ENDS: [&str; 4] = ["}", "done", "esac", "fi"];

/// Each command with its words, without their quotes.
pub(super) fn read(text: &str) -> Result<Vec<Vec<String>>, String> {
    for hides in ["`", "$'", "$\""] {
        if text.contains(hides) {
            return Err(format!("`{hides}` in a command is not read by this check"));
        }
    }
    if text.replace("<<<", "").contains("<<") {
        return Err("`<<` in a command is not read by this check".to_owned());
    }
    let mut reader = Reader::default();
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '\'' => reader.quoted(letter, &mut letters)?,
            '"' => reader.quoted(letter, &mut letters)?,
            '\\' => match letters.next() {
                Some('\n') | None => {}
                Some(other) => reader.letter(other),
            },
            '#' if reader.word.is_none() => while letters.next_if(|one| *one != '\n').is_some() {},
            '&' if reader.previous == '>' || letters.peek() == Some(&'>') => reader.letter(letter),
            '\n' | ';' | '|' | '&' => reader.end_command(),
            '(' => {
                reader.end_command();
                reader.open = reader.open.saturating_add(1);
            }
            ')' if reader.open == 0 => {
                // The words of a `case`, which are compared and not run.
                reader.end_word();
                reader.words.clear();
            }
            ')' => {
                reader.end_command();
                reader.open = reader.open.saturating_sub(1);
            }
            letter if letter.is_whitespace() => reader.end_word(),
            letter => reader.letter(letter),
        }
        reader.previous = letter;
    }
    reader.end_command();
    Ok(reader.commands)
}

#[derive(Default)]
struct Reader {
    commands: Vec<Vec<String>>,
    words: Vec<String>,
    word: Option<String>,
    /// How many parentheses are open.
    open: usize,
    previous: char,
}

impl Reader {
    fn letter(&mut self, letter: char) {
        self.word.get_or_insert_default().push(letter);
    }

    /// The text up to the same quote.
    fn quoted(
        &mut self,
        quote: char,
        letters: &mut impl Iterator<Item = char>,
    ) -> Result<(), String> {
        let word = self.word.get_or_insert_default();
        while let Some(letter) = letters.next() {
            match letter {
                letter if letter == quote => {
                    if quote == '"' && word.contains("$(") {
                        return Err(format!("`{word}` holds a command between quotes"));
                    }
                    return Ok(());
                }
                '\\' if quote == '"' => word.extend(letters.next()),
                letter => word.push(letter),
            }
        }
        Err(format!("`{word}` has a quote that does not end"))
    }

    fn end_word(&mut self) {
        self.words.extend(self.word.take());
    }

    fn end_command(&mut self) {
        self.end_word();
        let words = std::mem::take(&mut self.words);
        let mut words = words
            .into_iter()
            .skip_while(|word| BEFORE.contains(&word.as_str()) || word == "{" || gives(word))
            .peekable();
        if words
            .peek()
            .is_some_and(|word| !ENDS.contains(&word.as_str()))
        {
            self.commands.push(words.collect());
        }
    }
}

/// `name=value`, before a command or alone.
fn gives(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|one| one.is_alphanumeric() || one == '_')
    })
}
