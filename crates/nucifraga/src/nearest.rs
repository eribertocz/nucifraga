//! What somebody probably meant to write (TXT-1.5).

/// The name that is the most alike by letters: the one with the fewest letters to change, if they are a third at most.
/// Of two equally alike, the first one.
pub fn nearest<'a>(written: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let written: Vec<char> = written.chars().collect();
    let alike = names.into_iter().filter_map(|name| {
        let name_length = name.chars().count();
        let most = written.len().max(name_length) / 3;
        // So many letters more are already so many changes: nothing long is compared letter by letter.
        if written.len().abs_diff(name_length) > most {
            return None;
        }
        let changes = changes(&written, name);
        (changes <= most).then_some((changes, name))
    });
    alike
        .min_by_key(|(changes, _)| *changes)
        .map(|(_, name)| name)
}

/// How many letters are put, taken away or changed to go from one to the other: the distance of Levenshtein.
fn changes(written: &[char], name: &str) -> usize {
    let mut row: Vec<usize> = (0..=written.len()).collect();
    for (at, letter) in name.chars().enumerate() {
        let mut left = at.saturating_add(1);
        let mut next = vec![left];
        for (other, above) in written.iter().zip(row.windows(2)) {
            let [diagonal, above] = above else { continue };
            let changed = diagonal.saturating_add(usize::from(*other != letter));
            left = changed
                .min(above.saturating_add(1))
                .min(left.saturating_add(1));
            next.push(left);
        }
        row = next;
    }
    row.last().copied().unwrap_or_default()
}
