use count_moves::{Counts, count};
use trainer::{Content, Environment, Opening, Trainer};

const BLITZ: &str = "Rated Blitz game";

/// A game as Lichess writes it.
fn game(event: &str, white: &str, black: &str, moves: &str) -> String {
    format!(
        "[Event \"{event}\"]\n[Site \"https://lichess.org/abcdefgh\"]\n[WhiteElo \"{white}\"]\n\
         [BlackElo \"{black}\"]\n[TimeControl \"300+0\"]\n\n{moves}\n\n"
    )
}

/// `times` games between beginners.
fn games(times: usize, moves: &str) -> String {
    game(BLITZ, "900", "900", moves).repeat(times)
}

/// An Opening file where every move has the same explanation.
fn opening_file(side: &str, group: &str, lines: &[&str]) -> String {
    let mut file = format!(
        "id = \"test\"\nname = \"Test\"\neco = \"A00\"\n\
         article = \"https://en.wikipedia.org/wiki/Test\"\n\
         side = \"{side}\"\ngroup = \"{group}\"\nshows = 1\ndescription = \"About.\"\n"
    );
    for line in lines {
        let moves: Vec<_> = line
            .split(' ')
            .map(|san| format!("[\"{san}\", \"Why.\"]"))
            .collect();
        let moves = moves.join(", ");
        file += &format!("[[lines]]\nid = \"{line}\"\nname = \"Test\"\nmoves = [{moves}]\n");
    }
    file
}

fn trainer(file: &str, frequencies: Option<&str>) -> Trainer {
    let environment = Environment {
        clock: Box::new(|| "2026-01-01[UTC]".parse().unwrap()),
        seed: 1,
        database: ":memory:".into(),
    };
    let content = Content {
        openings: &[file],
        frequencies,
        ..Content::default()
    };
    Trainer::with_content(environment, content).unwrap()
}

fn white(lines: &[&str]) -> Opening {
    let trainer = trainer(&opening_file("white", "white", lines), None);
    trainer.opening("test").unwrap().clone()
}

fn count_in(opening: &Opening, pgn: &str) -> Counts {
    count(pgn.as_bytes(), std::slice::from_ref(opening)).unwrap()
}

/// The numbers written for each position and Level, without the lines before them.
fn positions(counts: &Counts) -> String {
    let toml = counts.to_toml("Test");
    let start = toml.find("[positions").unwrap();
    toml[start..].trim_end().to_owned()
}

#[test]
fn counts_replies_at_each_level() {
    let pgn: String = [
        ("1099", "600", "1. e4 e5 2. Nf3 1-0"),
        ("1100", "1499", "1. e4 e5 0-1"),
        ("1499", "1100", "1. e4 c5 2. Nf3 1/2-1/2"),
        ("1999", "1500", "1. e4 c5 1-0"),
        ("1099", "1100", "1. e4 e5 1-0"),
        ("599", "700", "1. e4 e5 1-0"),
        ("2000", "1900", "1. e4 e5 1-0"),
    ]
    .iter()
    .map(|(white, black, moves)| game(BLITZ, white, black, moves))
    .collect();
    let counts = count_in(&white(&["e4 e5 Nf3", "e4 c5 Nf3"]), &pgn);

    assert_eq!(
        counts.to_toml("Some \"games\""),
        r#"# Written by crates/count-moves. Count again instead of changing it by hand.
source = 'Some "games"'
games = { beginner = 1, improving = 2, experienced = 1 }

[positions."e4"]
beginner = { games = 1, moves = { e5 = 1, c5 = 0 } }
improving = { games = 2, moves = { c5 = 1, e5 = 1 } }
experienced = { games = 1, moves = { c5 = 1, e5 = 0 } }
"#
    );
}

#[test]
fn only_positions_where_the_opponent_moves_are_counted() {
    let file = opening_file("black", "black-vs-e4", &["e4 e5 Nf3 Nc6"]);
    let trainer = trainer(&file, None);
    let opening = trainer.opening("test").unwrap();
    // The second game reaches a position in the Line by other moves.
    let pgn = games(1, "1. e4 e5 2. Nf3 Nc6 3. Bb5 1-0") + &games(1, "1. Nf3 e5 2. e4 Nc6 0-1");
    assert_eq!(
        positions(&count_in(opening, &pgn)),
        r#"[positions.""]
beginner = { games = 2, moves = { e4 = 1 } }
improving = { games = 0, moves = { e4 = 0 } }
experienced = { games = 0, moves = { e4 = 0 } }

[positions."e4 e5"]
beginner = { games = 1, moves = { Nf3 = 1 } }
improving = { games = 0, moves = { Nf3 = 0 } }
experienced = { games = 0, moves = { Nf3 = 0 } }"#
    );
}

#[test]
fn positions_where_the_player_chooses_between_our_lines_are_counted() {
    let openings = [white(&["e4 e5 Nf3 Nc6 Bb5"]), white(&["e4 e5 Nf3 Nc6 Bc4"])];
    let pgn = games(2, "1. e4 e5 2. Nf3 Nc6 3. Bb5 1-0")
        + &games(1, "1. e4 e5 2. Nf3 Nc6 3. Bc4 1-0")
        + &games(1, "1. e4 e5 2. Nf3 Nc6 3. d4 1-0");
    let counts = count(pgn.as_bytes(), &openings).unwrap();
    let positions = positions(&counts);
    assert!(positions.contains(
        "[positions.\"e4 e5 Nf3 Nc6\"]\nbeginner = { games = 4, moves = { Bb5 = 2, Bc4 = 1 } }"
    ));
    // The player has only one move here.
    assert!(!positions.contains("[positions.\"\"]"));
    assert!(!positions.contains("[positions.\"e4 e5\"]"));
}

/// The part of the file about beginners after 1. e4.
fn beginners(counts: &Counts) -> String {
    let positions = positions(counts);
    let mut lines = positions.lines();
    let line = lines.find(|line| line.starts_with("beginner"));
    line.unwrap().to_owned()
}

#[test]
fn bullet_is_left_out() {
    let pgn: String = [
        "Rated Bullet game",
        "Rated UltraBullet game",
        "Rated Bullet tournament https://lichess.org/tournament/abc",
        "Rated Blitz game",
        "Rated Rapid tournament https://lichess.org/tournament/abc",
    ]
    .iter()
    .map(|event| game(event, "900", "900", "1. e4 e5 1-0"))
    .collect();
    let counts = count_in(&white(&["e4 e5 Nf3"]), &pgn);
    assert_eq!(
        beginners(&counts),
        "beginner = { games = 2, moves = { e5 = 2 } }"
    );
}

#[test]
fn odd_games_do_not_stop_the_count() {
    let opening = white(&["e4 e5 Nf3"]);
    let no_rating = games(1, "1. e4 e5 1-0").replace("[WhiteElo \"900\"]\n", "");
    let unknown_rating = game(BLITZ, "?", "900", "1. e4 e5 1-0");
    let clocks = "1. e4 { [%clk 0:03:00] } 1... e5 { [%eval 0.2] [%clk 0:03:00] } 2. Nf3?! 1-0";
    let judged = "1. e4! e5?? 2. Qh5 $4 Nc6 1-0";
    let cut_off_in_tags = "[Event \"Rated Blitz game\"]\n[WhiteElo \"900\"]\n[BlackE";
    let cut_off_in_moves = games(1, "1. e4 c5 2. Nf3 d6");
    let not_text = b"[White \"\xff\"]\n";

    let mut pgn = Vec::new();
    // A normal game first, so a missing rating cannot be borrowed unnoticed.
    pgn.extend(games(1, "1. e4 e5 1-0").bytes());
    pgn.extend(no_rating.bytes());
    pgn.extend(unknown_rating.bytes());
    pgn.extend(not_text);
    pgn.extend(games(1, clocks).bytes());
    pgn.extend(games(1, judged).bytes());
    pgn.extend(games(1, "1. e4 e5 0-1").bytes());
    pgn.extend(games(1, "1. e4 1-0").bytes());
    pgn.extend(games(1, "1-0").bytes());
    for end in [cut_off_in_tags, cut_off_in_moves.trim_end()] {
        let pgn = [&pgn, end.as_bytes()].concat();
        let counts = count(pgn.as_slice(), std::slice::from_ref(&opening)).unwrap();
        assert_eq!(
            beginners(&counts),
            "beginner = { games = 4, moves = { e5 = 4 } }"
        );
    }
}

#[test]
fn the_most_common_move_is_kept_even_if_it_is_not_in_our_lines() {
    let pgn = games(3, "1. e4 c5 1-0") + &games(2, "1. e4 e6 1-0") + &games(1, "1. e4 e5 1-0");
    assert_eq!(
        beginners(&count_in(&white(&["e4 e5 Nf3"]), &pgn)),
        "beginner = { games = 6, moves = { c5 = 3, e5 = 1 } }"
    );
}

#[test]
fn check_and_promotion_are_written_so_the_trainer_can_read_them() {
    let line = "e4 d5 exd5 c6 dxc6 Nf6 cxb7 Bd7 bxa8=Q Bc6";
    let file = opening_file("black", "black-vs-e4", &[line]);
    let opening = trainer(&file, None).opening("test").unwrap().clone();
    let pgn = games(
        1,
        "1. e4 d5 2. exd5 c6 3. dxc6 Nf6 4. cxb7 Bd7 5. bxa8=Q 1-0",
    );
    let counts = count_in(&opening, &pgn);
    assert!(positions(&counts).contains("moves = { \"bxa8=Q\" = 1 }"));
    trainer(&file, Some(&counts.to_toml("Test")));

    let opening = white(&["e4 e5 Bc4 Nc6 Bxf7+ Kxf7 Qf3+ Qf6 Nc3"]);
    let pgn = games(1, "1. e4 e5 2. Bc4 Nc6 3. Bxf7+ Kxf7 4. Qf3+ Qf6 1-0");
    assert!(positions(&count_in(&opening, &pgn)).contains(
        "[positions.\"e4 e5 Bc4 Nc6 Bxf7 Kxf7 Qf3\"]\nbeginner = { games = 1, moves = { Qf6 = 1 } }"
    ));
}

/// The gaps with their percentages as whole numbers.
fn gaps(opening: &Opening, pgn: &str) -> Vec<(String, u32)> {
    let gaps = count_in(opening, pgn).gaps(opening);
    gaps.into_iter()
        .map(|gap| (gap.moves, gap.percent.round() as u32))
        .collect()
}

#[test]
fn gaps_are_listed_by_how_often_a_player_meets_them() {
    let opening = white(&["e4 e5 Nf3", "e4 c5 Nf3 d6 d4"]);
    let pgn = [
        games(4, "1. e4 e5 1-0"),
        games(1, "1. e4 c5 2. Nf3 d6 1-0"),
        games(3, "1. e4 c5 2. Nf3 Nc6 1-0"),
        games(2, "1. e4 d5 1-0"),
        // Only beginners count.
        game(BLITZ, "1200", "1200", "1. e4 e6 1-0"),
    ]
    .concat();
    // 40% play c5, and 75% of them go on with Nc6.
    let expected = [("e4 c5 Nf3 Nc6", 30), ("e4 d5", 20)];
    let expected = expected.map(|(moves, percent)| (moves.to_owned(), percent));
    assert_eq!(gaps(&opening, &pgn), expected);
}

#[test]
fn at_most_15_gaps_are_listed() {
    let replies = [
        "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6", "a5", "b5", "c5", "d5", "f5", "g5", "h5",
        "Nf6", "Nc6",
    ];
    let pgn: String = replies
        .iter()
        .map(|reply| games(1, &format!("1. e4 {reply} 1-0")))
        .collect();
    let opening = white(&["e4 e5 Nf3"]);
    assert_eq!(
        gaps(&opening, &(pgn + &games(5, "1. e4 Nh6 1-0"))).len(),
        15
    );
}

#[test]
fn the_trainer_reads_what_the_tool_writes() {
    let file = opening_file("white", "white", &["e4 c5 Nf3", "e4 e5 Nf3"]);
    let opening = trainer(&file, None).opening("test").unwrap().clone();
    let pgn = games(80, "1. e4 e5 1-0") + &games(20, "1. e4 c5 1-0");
    let toml = count_in(&opening, &pgn).to_toml("It's \"quoted\" \\ here");

    let guide = trainer(&file, Some(&toml)).guide("test").unwrap();
    let lines: Vec<_> = guide.lines.iter().map(|line| &line.id).collect();
    assert_eq!(lines, ["e4 e5 Nf3", "e4 c5 Nf3"]);
    assert!(guide.replies[0].most_common);
}
