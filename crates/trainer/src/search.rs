//! Finds Openings in the register from what the player types.

use serde::Serialize;

use crate::{Line, Opening};

/// An Opening that matches a search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    /// The id of the Opening.
    pub opening: String,
    /// The index of the Line that matches. `None` if the Opening itself does.
    pub line: Option<usize>,
}

/// Openings that match by their own name or ECO code come first, then those
/// with a Line that matches by its name or first moves.
pub(crate) fn search(openings: &[Opening], query: &str) -> Vec<SearchResult> {
    let moves: Vec<_> = query.split_whitespace().filter_map(plain_move).collect();
    // Move numbers alone say nothing.
    if moves.is_empty() {
        return vec![];
    }
    let query = words(query);
    let mut results: Vec<_> = openings
        .iter()
        .filter_map(|opening| {
            let result = |line| SearchResult {
                opening: opening.id.clone(),
                line,
            };
            let own = format!("{} {}", opening.name, opening.eco);
            if has_words(&own, &query) {
                return Some(result(None));
            }
            let has_name = |line: &Line| has_words(&format!("{own} {}", line.name), &query);
            let mut lines = opening.lines.iter();
            let line = lines
                .position(has_name)
                .or_else(|| (opening.lines.iter()).position(|l| starts_with(opening, l, &moves)))?;
            Some(result(Some(line)))
        })
        .collect();
    results.sort_by_key(|result| result.line.is_some());
    results
}

/// Lower case words without punctuation. Apostrophes are left out, so that
/// "queens" finds "Queen's".
fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace(['\'', '’'], "");
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether every word in the query begins a word in the text.
fn has_words(text: &str, query: &[String]) -> bool {
    let text = words(text);
    !query.is_empty()
        && query
            .iter()
            .all(|part| text.iter().any(|word| word.starts_with(part)))
}

/// A move in lower case without its number and signs. `None` if nothing is left.
fn plain_move(word: &str) -> Option<String> {
    let after_number = word.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let word = match after_number.strip_prefix('.') {
        Some(rest) => rest.trim_start_matches('.'),
        None => word,
    };
    let plain = word.trim_matches(['+', '#', '!', '?', '.']).to_lowercase();
    let plain = if plain.starts_with("0-0") {
        plain.replace('0', "o")
    } else {
        plain
    };
    (!plain.is_empty()).then_some(plain)
}

/// Whether a Line begins with the moves. The last one may be half typed.
fn starts_with(opening: &Opening, line: &Line, moves: &[String]) -> bool {
    let Some((last, whole)) = moves.split_last() else {
        return false;
    };
    let played = |step: usize| {
        let node = *line.path.get(step + 1)?;
        plain_move(opening.san(node))
    };
    whole
        .iter()
        .enumerate()
        .all(|(step, san)| played(step).as_ref() == Some(san))
        && played(whole.len()).is_some_and(|san| san.starts_with(last.as_str()))
}
