//! Reads Opening files.

use std::collections::{HashMap, HashSet};

use cozy_chess::{Board, Color, Piece, Rank, Square, util};
use serde::{Deserialize, Serialize};

use crate::{
    Assessment, PlayedMove, Position, Recommendation,
    guidance::{is_page_on, recommendations},
};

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
    #[error("exercise {id}: its moves are not legal, or do not solve it")]
    InvalidExercise { id: String },
    #[error("the list of packs has a row that cannot be read: {row}")]
    InvalidPack { row: String },
    #[error("example {name}: must explain each of its steps")]
    UnexplainedExample { name: String },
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
    #[error("opening {opening}: has no description")]
    MissingDescription { opening: String },
    #[error("opening {opening}: its assessment is not from Take Take Take")]
    UnknownAssessmentSite { opening: String },
    #[error("opening {opening}: its assessment has no author")]
    MissingAuthor { opening: String },
    #[error("opening {opening}: its ratings do not go from low to high")]
    UnorderedRatings { opening: String },
    #[error("opening {opening}: recommended by an unknown site: {page}")]
    UnknownRecommendationSite { opening: String, page: String },
    #[error("opening {opening}: {name} recommends it more than once")]
    DuplicateRecommendation { opening: String, name: &'static str },
    #[error("opening {opening}: recommended under another name, but by nobody")]
    NameWithoutRecommendation { opening: String },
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
    pub(crate) fn to_move(board: &Board) -> Self {
        match board.side_to_move() {
            Color::White => Self::White,
            Color::Black => Self::Black,
        }
    }

    pub(crate) fn is_to_move(self, board: &Board) -> bool {
        self == Self::to_move(board)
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

/// In the order the page shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegisterGroup {
    White,
    BlackVsE4,
    BlackVsD4,
    /// Black against every other first move.
    BlackVsOther,
}

impl RegisterGroup {
    fn side(self) -> Side {
        match self {
            Self::White => Side::White,
            Self::BlackVsE4 | Self::BlackVsD4 | Self::BlackVsOther => Side::Black,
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
    answers: Option<String>,
    description: String,
    assessment: Option<Assessment>,
    /// The addresses of the recommendations.
    #[serde(default)]
    recommended_by: Vec<String>,
    recommended_as: Option<String>,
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
    /// The moves it answers, if it is an answer to particular moves and not an
    /// Opening to choose first.
    #[serde(skip)]
    pub answers: Option<String>,
    /// What the Opening is about.
    pub description: String,
    pub assessment: Option<Assessment>,
    /// The sources that recommend the Opening for beginners.
    pub recommendations: Vec<Recommendation>,
    /// The name those sources use, when it says something else than ours.
    pub recommended_as: Option<String>,
    /// Every move in the Opening once. The first node is the starting position.
    pub tree: Vec<TreeNode>,
    pub lines: Vec<Line>,
    /// Without the moves before the opponent has chosen the Opening, which say
    /// nothing about it.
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
pub(crate) fn position_key(board: &Board) -> u64 {
    if can_capture_en_passant(board) {
        board.hash()
    } else {
        board.hash_without_ep()
    }
}

/// The position as text, to store. The same for the positions that
/// `position_key` sees as the same, and in every version of the library.
pub(crate) fn position_text(board: &Board) -> String {
    let fen = board.to_string();
    // The fields are pieces, side to move, castling, en passant and two counters.
    let fields = if can_capture_en_passant(board) { 4 } else { 3 };
    fen.split(' ').take(fields).collect::<Vec<_>>().join(" ")
}

fn can_capture_en_passant(board: &Board) -> bool {
    let mut can_capture = false;
    if let Some(file) = board.en_passant() {
        let target = Square::new(file, Rank::Sixth.relative_to(board.side_to_move()));
        board.generate_moves_for(board.pieces(Piece::Pawn), |moves| {
            can_capture |= moves.to.has(target);
            can_capture
        });
    }
    can_capture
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
        if !is_page_on(ARTICLE_SITE, &file.article) {
            return Err(ContentError::UnknownArticleSite { opening: file.id });
        }
        if file.description.trim().is_empty() {
            return Err(ContentError::MissingDescription { opening: file.id });
        }
        let assessment = file
            .assessment
            .map(|assessment| assessment.check(&file.id))
            .transpose()?;
        let recommendations = recommendations(file.recommended_by, &file.id)?;
        if file.recommended_as.is_some() && recommendations.is_empty() {
            return Err(ContentError::NameWithoutRecommendation { opening: file.id });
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
        if !file.side.plays_after(file.shows - 1) {
            let mut board = Board::default();
            for &node in &lines[0].path[1..=file.shows] {
                builder.correct_moves.remove(&position_key(&board));
                let last_move = builder.tree[node].position.last_move.as_ref();
                let san = &last_move.expect("only the first node has no move").san;
                board.play(util::parse_san_move(&board, san).expect("the move was just checked"));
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
            answers: file.answers,
            description: file.description,
            assessment,
            recommendations,
            recommended_as: file.recommended_as,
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

    /// Every page the app links to from this Opening.
    pub fn pages(&self) -> impl Iterator<Item = &str> {
        let assessment = self.assessment.iter().map(|it| &it.page);
        let recommendations = self.recommendations.iter().map(|by| &by.page);
        std::iter::once(&self.article)
            .chain(assessment)
            .chain(recommendations)
            .map(String::as_str)
    }

    /// Whether `san` is the player's correct move in this position. Always
    /// false when the other Side is to move, and until the opponent has chosen
    /// the Opening if it is named after their reply.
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
