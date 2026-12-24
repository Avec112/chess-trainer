//! Reads Opening files.

use std::collections::{HashMap, HashSet};

use cozy_chess::{Board, Color, Piece, Rank, Square, util};
use serde::{Deserialize, Serialize};

use crate::{PlayedMove, Position};

/// The app opens articles in the player's browser, so they all come from one
/// trusted site.
const ARTICLE_SITE: &str = "https://en.wikipedia.org/wiki/";

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("malformed content file: {0}")]
    Malformed(#[from] toml::de::Error),
    #[error("line {line}: {san} is not a legal move")]
    IllegalMove { line: String, san: String },
    #[error("line {line}: {san} has no explanation")]
    MissingExplanation { line: String, san: String },
    #[error("line {line}: must end on a move by the player")]
    EndsOnOpponentMove { line: String },
    #[error("line {line}: plays {san} where another line in the opening plays {other}")]
    ConflictingMove {
        line: String,
        san: String,
        other: String,
    },
    #[error("opening {opening}: its side does not match its register group")]
    SideMismatch { opening: String },
    #[error("line {line}: {san} already has another explanation")]
    ConflictingExplanation { line: String, san: String },
    #[error("line {line}: starts with another move than the rest of the opening")]
    DifferentFirstMove { line: String },
    #[error("line {line}: is contained in another line")]
    ContainedLine { line: String },
    #[error("line {line}: this id is used more than once")]
    DuplicateLine { line: String },
    #[error("opening {opening}: its article is not on Wikipedia")]
    UnknownArticleSite { opening: String },
    #[error("opening {opening}: has no lines")]
    NoLines { opening: String },
    #[error("opening {opening}: shows a position that is not in its first line")]
    UnknownPosition { opening: String },
    #[error("opening {opening}: this id is used more than once")]
    DuplicateOpening { opening: String },
    #[error("course: there is no opening called {opening}")]
    UnknownCourseOpening { opening: String },
    #[error("course: place {place} has no openings")]
    EmptyCoursePlace { place: usize },
    #[error("course: {opening} is listed more than once")]
    DuplicateCourseOpening { opening: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    White,
    Black,
}

impl Side {
    pub(crate) fn is_to_move(self, board: &Board) -> bool {
        match board.side_to_move() {
            Color::White => self == Side::White,
            Color::Black => self == Side::Black,
        }
    }

    /// Whether this Side makes the next move after `moves` moves by White and
    /// Black from the starting position.
    pub fn plays_after(self, moves: usize) -> bool {
        match self {
            Self::White => moves.is_multiple_of(2),
            Self::Black => !moves.is_multiple_of(2),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegisterGroup {
    White,
    BlackVsE4,
    BlackVsD4,
}

impl RegisterGroup {
    fn side(self) -> Side {
        match self {
            Self::White => Side::White,
            Self::BlackVsE4 | Self::BlackVsD4 => Side::Black,
        }
    }
}

/// An Opening exactly as written in its file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningFile {
    id: String,
    name: String,
    eco: String,
    article: String,
    side: Side,
    group: RegisterGroup,
    shows: usize,
    lines: Vec<LineFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineFile {
    id: String,
    name: String,
    moves: Vec<MoveFile>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum MoveFile {
    /// Notation and explanation.
    Explained(String, String),
    /// Only notation, for a move an earlier Line has explained at the same point.
    Shared(String),
}

/// An Opening that has passed every content rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opening {
    pub id: String,
    pub name: String,
    pub eco: String,
    /// The address of an article on Wikipedia for players who want to read more.
    pub article: String,
    pub side: Side,
    pub group: RegisterGroup,
    /// Where in the path of the first Line the Opening's typical position is.
    pub shows: usize,
    /// Every move in the Opening once. The first node is the starting position.
    pub tree: Vec<TreeNode>,
    pub lines: Vec<Line>,
    #[serde(skip)]
    correct_moves: CorrectMoves,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub position: Position,
    /// Indexes in the tree of the moves that can follow.
    pub children: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub id: String,
    pub name: String,
    /// Indexes in the tree, from the starting position to the end of the Line.
    pub path: Vec<usize>,
}

impl Line {
    /// How many moves by White and Black the whole Line has.
    pub(crate) fn end(&self) -> usize {
        self.path.len() - 1
    }
}

/// The player's one correct move in each position of an Opening.
type CorrectMoves = HashMap<u64, String>;

/// Identifies a position. The library's own hash notes en passant after every
/// double pawn push, which would hide transpositions, so it only counts here
/// when the capture is legal.
fn position_key(board: &Board) -> u64 {
    let mut can_capture = false;
    if let Some(file) = board.en_passant() {
        let target = Square::new(file, Rank::Sixth.relative_to(board.side_to_move()));
        board.generate_moves_for(board.pieces(Piece::Pawn), |moves| {
            can_capture |= moves.to.has(target);
            can_capture
        });
    }
    if can_capture {
        board.hash()
    } else {
        board.hash_without_ep()
    }
}

/// Merges the Lines of one Opening into a tree while checking them.
struct TreeBuilder {
    side: Side,
    tree: Vec<TreeNode>,
    correct_moves: CorrectMoves,
}

impl TreeBuilder {
    fn new(side: Side) -> Self {
        let start = Position::new(&Board::default(), None);
        Self {
            side,
            tree: vec![TreeNode {
                position: start,
                children: vec![],
            }],
            correct_moves: CorrectMoves::new(),
        }
    }

    fn add(&mut self, file: LineFile) -> Result<Line, ContentError> {
        let LineFile { id, name, moves } = file;
        let mut board = Board::default();
        let mut path = vec![0];
        for entry in moves {
            let (san, explanation) = match entry {
                MoveFile::Explained(san, explanation) => (san, Some(explanation)),
                MoveFile::Shared(san) => (san, None),
            };
            let Ok(played) = util::parse_san_move(&board, &san) else {
                return Err(ContentError::IllegalMove { line: id, san });
            };
            // The file may use loose notation, so compare the standard form.
            let standard_san = util::display_san_move(&board, played).to_string();
            if self.side.is_to_move(&board) {
                let correct = self
                    .correct_moves
                    .entry(position_key(&board))
                    .or_insert_with(|| standard_san.clone());
                if *correct != standard_san {
                    let other = correct.clone();
                    return Err(ContentError::ConflictingMove {
                        line: id,
                        san,
                        other,
                    });
                }
            }
            let parent = path[path.len() - 1];
            let node = match (self.child(parent, &standard_san), explanation) {
                (Some((node, _)), None) => node,
                (Some((node, known)), Some(explanation)) if known == explanation => node,
                (Some(_), Some(_)) => {
                    return Err(ContentError::ConflictingExplanation { line: id, san });
                }
                (None, Some(explanation)) if !explanation.trim().is_empty() => {
                    let last_move = PlayedMove::new(&board, played, standard_san, explanation);
                    let mut next = board.clone();
                    next.play(played);
                    self.insert(parent, Position::new(&next, Some(last_move)))
                }
                (None, _) => return Err(ContentError::MissingExplanation { line: id, san }),
            };
            board.play(played);
            path.push(node);
        }
        if path.len() == 1 || self.side.is_to_move(&board) {
            return Err(ContentError::EndsOnOpponentMove { line: id });
        }
        Ok(Line { id, name, path })
    }

    /// The node reached from `parent` by a move, and that move's explanation.
    fn child(&self, parent: usize, san: &str) -> Option<(usize, &str)> {
        self.tree[parent].children.iter().find_map(|&node| {
            let last_move = self.tree[node].position.last_move.as_ref()?;
            (last_move.san == san).then_some((node, last_move.explanation.as_str()))
        })
    }

    fn insert(&mut self, parent: usize, position: Position) -> usize {
        let node = self.tree.len();
        self.tree.push(TreeNode {
            position,
            children: vec![],
        });
        self.tree[parent].children.push(node);
        node
    }
}

impl Opening {
    fn check(file: OpeningFile) -> Result<Self, ContentError> {
        if file.side != file.group.side() {
            return Err(ContentError::SideMismatch { opening: file.name });
        }
        let page = file.article.strip_prefix(ARTICLE_SITE);
        if page.is_none_or(str::is_empty) {
            return Err(ContentError::UnknownArticleSite { opening: file.id });
        }
        if file.lines.is_empty() {
            return Err(ContentError::NoLines { opening: file.id });
        }
        let mut builder = TreeBuilder::new(file.side);
        let lines = file
            .lines
            .into_iter()
            .map(|line| builder.add(line))
            .collect::<Result<Vec<_>, _>>()?;
        if !(1..lines[0].path.len()).contains(&file.shows) {
            return Err(ContentError::UnknownPosition { opening: file.id });
        }
        let mut ends = HashSet::new();
        for line in &lines {
            if line.path[1] != lines[0].path[1] {
                return Err(ContentError::DifferentFirstMove {
                    line: line.id.clone(),
                });
            }
            let end = line.path[line.path.len() - 1];
            if !builder.tree[end].children.is_empty() || !ends.insert(end) {
                return Err(ContentError::ContainedLine {
                    line: line.id.clone(),
                });
            }
        }
        Ok(Self {
            id: file.id,
            name: file.name,
            eco: file.eco,
            article: file.article,
            side: file.side,
            group: file.group,
            shows: file.shows,
            tree: builder.tree,
            lines,
            correct_moves: builder.correct_moves,
        })
    }

    /// The move that leads to a node in the tree. Empty for the starting position.
    pub fn san(&self, node: usize) -> &str {
        let last_move = self.tree[node].position.last_move.as_ref();
        last_move.map_or("", |last_move| &last_move.san)
    }

    /// Whether `san` is the player's correct move in this position. Always
    /// false when the other Side is to move.
    pub(crate) fn calls_for(&self, board: &Board, san: &str) -> bool {
        self.correct_moves
            .get(&position_key(board))
            .is_some_and(|correct| correct == san)
    }
}

pub(crate) fn load(files: &[&str]) -> Result<Vec<Opening>, ContentError> {
    let openings = files
        .iter()
        .map(|file| Opening::check(toml::from_str(file)?))
        .collect::<Result<Vec<_>, _>>()?;
    let mut opening_ids = HashSet::new();
    for opening in &openings {
        if !opening_ids.insert(&opening.id) {
            return Err(ContentError::DuplicateOpening {
                opening: opening.id.clone(),
            });
        }
    }
    let mut line_ids = HashSet::new();
    for line in openings.iter().flat_map(|opening| &opening.lines) {
        if !line_ids.insert(&line.id) {
            return Err(ContentError::DuplicateLine {
                line: line.id.clone(),
            });
        }
    }
    Ok(openings)
}
