//! Runs Maia-3, a model that tells how likely people with a rating are to play
//! each move (ADR 0006). The app does not contain the model: this reads the file
//! its makers publish, `maia3-5m.pt`.
//!
//! The model is a transformer with the 64 squares as its words, described in
//! "Chessformer: A Unified Architecture for Chess Modeling"
//! (<https://arxiv.org/abs/2605.19091>). The squares are seen from the side to
//! move, which always plays up the board.

mod maths;

use cozy_chess::{Board, Color, File, Move, Piece, Rank, Square, util};

use maths::{dot, gelu, multiply, normalize, normalize_root, softmax};

/// How many bytes the file has.
pub const BYTES: u64 = 20_968_049;
/// Of the one file whose numbers are where this expects them.
pub const SHA256: &str = "ba14208b2992d85502f5fb501934abf6aaaeb355e9f3fdf90e326911f562524f";

const SQUARES: usize = 64;
/// How many numbers describe a square inside the model.
const WIDTH: usize = 256;
const HEADS: usize = 8;
const HEAD_WIDTH: usize = WIDTH / HEADS;
const LAYERS: usize = 8;
/// In the middle of the second half of a layer.
const INNER: usize = 512;
/// How many patterns of squares that look at each other are mixed for a head.
const PATTERNS: usize = 64;
/// One for each kind of piece of each side.
const PIECES: usize = 12;
/// The position, and the ones before it. We repeat the one we have, as the
/// makers' own program does when it is given one position.
const POSITIONS: usize = 8;
const RATING_WIDTH: usize = 128;
const INPUT: usize = PIECES * POSITIONS + 2 * RATING_WIDTH;
const HIGHEST_RATING: f32 = 5000.0;
const PROMOTIONS: [Piece; 4] = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];

/// Where numbers start in the file, in bytes, and how many there are.
#[derive(Clone, Copy)]
struct Place(usize, usize);

const SQUARE_PATTERNS: Place = Place(18_880, SQUARES * SQUARES * PATTERNS);
const HIGH_RATING: Place = Place(1_067_584, RATING_WIDTH);
const LOW_RATING: Place = Place(1_068_224, RATING_WIDTH);
const INPUT_WEIGHTS: Place = Place(1_068_864, INPUT * WIDTH);
const INPUT_BIAS: Place = Place(1_429_440, WIDTH);
const LAST_NORM: [Place; 2] = [Place(19_893_312, WIDTH), Place(19_894_464, WIDTH)];
const FROM: Place = Place(20_429_376, WIDTH * WIDTH);
const TO: Place = Place(20_691_648, WIDTH * WIDTH);
const PROMOTION: Place = Place(20_953_920, PROMOTIONS.len() * WIDTH);

/// In the first layer. The others follow, `LAYER_BYTES` apart.
const LAYER_BYTES: usize = 2_307_840;
const ATTENTION: Place = Place(1_430_592, 3 * WIDTH * WIDTH);
const ATTENTION_OUT: Place = Place(2_217_152, WIDTH * WIDTH);
const MIX_IN: [Place; 2] = [Place(2_479_424, WIDTH * 64), Place(2_545_088, 64)];
const MIX_IN_NORM: [Place; 2] = [Place(2_545_472, 64), Place(2_545_856, 64)];
const MIX_OUT: [Place; 2] = [
    Place(2_546_240, 64 * HEADS * PATTERNS),
    Place(2_677_440, HEADS * PATTERNS),
];
const MIX_OUT_NORM: [Place; 2] = [
    Place(2_679_616, HEADS * PATTERNS),
    Place(2_681_792, HEADS * PATTERNS),
];
const INNER_IN: [Place; 2] = [Place(2_683_968, WIDTH * INNER), Place(3_208_384, INNER)];
const INNER_OUT: [Place; 2] = [Place(3_210_560, INNER * WIDTH), Place(3_734_976, WIDTH)];
const NORMS: [Place; 2] = [Place(3_736_128, WIDTH), Place(3_737_280, WIDTH)];

/// The model, with all of the file in memory.
pub struct Maia {
    numbers: Vec<f32>,
}

impl Maia {
    /// Reads the file. `None` if it has the wrong size. Whoever calls this checks
    /// `SHA256`: with other numbers the answers mean nothing.
    pub fn read(file: &[u8]) -> Option<Self> {
        if file.len() as u64 != BYTES {
            return None;
        }
        // Everything in the file starts at a multiple of 64 bytes, so what is not
        // a number does no harm.
        let (numbers, _) = file.as_chunks::<4>();
        Some(Self {
            numbers: numbers.iter().map(|&it| f32::from_le_bytes(it)).collect(),
        })
    }

    /// How likely players with `rating` are to play each legal move in a position
    /// in FEN, against one with the same rating. The moves are written as `e2e4`,
    /// and `e1g1` for castling. Empty when the game is over. `None` if the
    /// position is not legal.
    pub fn chances(&self, position: &str, rating: u32) -> Option<Vec<(String, f64)>> {
        let board = Board::from_fen(position, false).ok()?;
        let mut moves = vec![];
        board.generate_moves(|from_one| {
            moves.extend(from_one.into_iter().map(|one| uci(&board, one)));
            false
        });
        if moves.is_empty() {
            return Some(vec![]);
        }
        let squares = self.think(&board, rating as f32);
        let from = multiply(self.at(FROM), None, &squares, WIDTH);
        let to = multiply(self.at(TO), None, &squares, WIDTH);
        let root = (WIDTH as f32).sqrt();
        let mut scores: Vec<f32> = moves
            .iter()
            .map(|(one, _)| {
                let [start, end] = [one.from, one.to].map(|square| seen(square, &board) * WIDTH);
                let to = &to[end..][..WIDTH];
                let promotion = PROMOTIONS
                    .iter()
                    .position(|&piece| one.promotion == Some(piece));
                let promotion = promotion.map_or(0.0, |piece| {
                    dot(&self.at(PROMOTION)[piece * WIDTH..][..WIDTH], to) * root
                });
                dot(&from[start..][..WIDTH], to) / root + promotion
            })
            .collect();
        softmax(&mut scores);
        let chances = moves.into_iter().zip(scores);
        Some(
            chances
                .map(|((_, uci), chance)| (uci, f64::from(chance)))
                .collect(),
        )
    }

    fn at(&self, Place(start, count): Place) -> &[f32] {
        &self.numbers[start / 4..][..count]
    }

    /// What the model makes of each square: `WIDTH` numbers for each.
    fn think(&self, board: &Board, rating: f32) -> Vec<f32> {
        let weight = rating.min(HIGHEST_RATING) / HIGHEST_RATING;
        let ratings = self.at(HIGH_RATING).iter().zip(self.at(LOW_RATING));
        let rating: Vec<_> = ratings
            .map(|(high, low)| weight * high + (1.0 - weight) * low)
            .collect();
        let mut input = vec![0.0; SQUARES * INPUT];
        for square in Square::ALL {
            let input = &mut input[seen(square, board) * INPUT..][..INPUT];
            if let (Some(piece), Some(color)) = (board.piece_on(square), board.color_on(square)) {
                let side = if color == board.side_to_move() { 0 } else { 6 };
                for position in 0..POSITIONS {
                    input[position * PIECES + side + piece as usize] = 1.0;
                }
            }
            let (own, other) = input[PIECES * POSITIONS..].split_at_mut(RATING_WIDTH);
            own.copy_from_slice(&rating);
            other.copy_from_slice(&rating);
        }
        let bias = Some(self.at(INPUT_BIAS));
        let mut squares = multiply(self.at(INPUT_WEIGHTS), bias, &input, INPUT);
        for layer in 0..LAYERS {
            self.add_layer(layer, &mut squares);
        }
        let [scale, bias] = LAST_NORM.map(|place| self.at(place));
        for square in squares.as_chunks_mut::<WIDTH>().0 {
            normalize(square, scale, bias);
        }
        squares
    }

    fn add_layer(&self, layer: usize, squares: &mut [f32]) {
        let at = |Place(start, count)| self.at(Place(start + layer * LAYER_BYTES, count));
        let add = |squares: &mut [f32], more: &[f32], norm| {
            let (squares, more) = (
                squares.as_chunks_mut::<WIDTH>().0,
                more.as_chunks::<WIDTH>().0,
            );
            for (square, more) in squares.iter_mut().zip(more) {
                square
                    .iter_mut()
                    .zip(more)
                    .for_each(|(one, more)| *one += more);
                normalize_root(square, at(norm));
            }
        };
        let linear = |[weights, bias]: [Place; 2], input: &[f32], width| {
            multiply(at(weights), Some(at(bias)), input, width)
        };

        let looked = self.look(
            &multiply(at(ATTENTION), None, squares, WIDTH),
            &self.patterns(squares, &linear, &at),
        );
        add(
            squares,
            &multiply(at(ATTENTION_OUT), None, &looked, WIDTH),
            NORMS[0],
        );

        let mut inner = linear(INNER_IN, squares, WIDTH);
        gelu(&mut inner);
        add(squares, &linear(INNER_OUT, &inner, INNER), NORMS[1]);
    }

    /// How much the patterns count for each head, by what is on the board.
    fn patterns<'a>(
        &self,
        squares: &[f32],
        linear: &impl Fn([Place; 2], &[f32], usize) -> Vec<f32>,
        at: &impl Fn(Place) -> &'a [f32],
    ) -> Vec<f32> {
        let mut average = vec![0.0; WIDTH];
        for square in squares.as_chunks::<WIDTH>().0 {
            let sums = average.iter_mut().zip(square);
            sums.for_each(|(sum, one)| *sum += one / SQUARES as f32);
        }
        let mut mixed = linear(MIX_IN, &average, WIDTH);
        gelu(&mut mixed);
        normalize(&mut mixed, at(MIX_IN_NORM[0]), at(MIX_IN_NORM[1]));
        let mut mixed = linear(MIX_OUT, &mixed, 64);
        gelu(&mut mixed);
        normalize(&mut mixed, at(MIX_OUT_NORM[0]), at(MIX_OUT_NORM[1]));
        mixed
    }

    /// Lets each square take in what it looks for in the others. `asked` has what
    /// each square looks for, what it has to show, and what it then gives.
    fn look(&self, asked: &[f32], patterns: &[f32]) -> Vec<f32> {
        let mut taken = vec![0.0; SQUARES * WIDTH];
        let square_patterns = self.at(SQUARE_PATTERNS);
        for head in 0..HEADS {
            let part = |square: usize, part: usize| {
                let start = square * 3 * WIDTH + part * WIDTH + head * HEAD_WIDTH;
                &asked[start..][..HEAD_WIDTH]
            };
            let patterns = &patterns[head * PATTERNS..][..PATTERNS];
            for square in 0..SQUARES {
                let mut weights: [f32; SQUARES] = std::array::from_fn(|other| {
                    let pattern = (square * SQUARES + other) * PATTERNS;
                    dot(part(square, 0), part(other, 1)) / (HEAD_WIDTH as f32).sqrt()
                        + dot(patterns, &square_patterns[pattern..][..PATTERNS])
                });
                softmax(&mut weights);
                let taken = &mut taken[square * WIDTH + head * HEAD_WIDTH..][..HEAD_WIDTH];
                for (other, weight) in weights.into_iter().enumerate() {
                    let given = taken.iter_mut().zip(part(other, 2));
                    given.for_each(|(sum, one)| *sum += weight * one);
                }
            }
        }
        taken
    }
}

/// The move between the squares as people see it, where castling moves the king
/// two squares, and how it is written.
fn uci(board: &Board, played: Move) -> (Move, String) {
    let mut shown = played;
    if board.color_on(played.to) == Some(board.side_to_move()) {
        let file = if played.to.file() > played.from.file() {
            File::G
        } else {
            File::C
        };
        shown.to = Square::new(file, played.from.rank());
    }
    (shown, util::display_uci_move(board, played).to_string())
}

/// The place of a square, seen from the side to move.
fn seen(square: Square, board: &Board) -> usize {
    match board.side_to_move() {
        Color::White => square as usize,
        Color::Black => {
            let rank = Rank::index(7 - square.rank() as usize);
            Square::new(square.file(), rank) as usize
        }
    }
}
