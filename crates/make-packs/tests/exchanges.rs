use make_packs::{pick_exchanges, pick_trades};

const HEADER: &str = "PuzzleId,FEN,Moves,Rating,RatingDeviation,Popularity,NbPlays,Themes,GameUrl";

/// What is told when there are not two of each task, with how many were found.
fn too_few(rows: &[&str]) -> String {
    let rows = rows.iter().enumerate();
    let rows =
        rows.map(|(id, row)| format!("{id},{row},900,80,95,1000,fork,https://lichess.org\n"));
    let csv = format!("{HEADER}\n{}", rows.collect::<String>());
    pick_exchanges(csv.as_bytes(), 2).unwrap_err().to_string()
}

fn found(rows: &[&str]) -> Vec<String> {
    let message = too_few(rows);
    let groups = message.strip_prefix("Too few tasks: ").unwrap().split(", ");
    let found = groups.filter(|group| !group.ends_with(" 0"));
    found.map(str::to_owned).collect()
}

/// The knight comes to e5, where the other knight can take it.
const KNIGHT: &str = "6k1/5ppp/2n5/8/2n5/5N2/5PPP/6K1 b - - 0 1,c4e5 f3e5";

#[test]
fn picks_from_the_position_after_the_move() {
    assert_eq!(found(&[KNIGHT]), ["1 Even: 1"]);
}

#[test]
fn a_puzzle_gives_one_task() {
    // The pawn on b7 can be taken too, for free.
    let two = "6k1/1p3ppp/2n5/8/2n5/1R3N2/5PPP/6K1 b - - 0 1,c4e5 f3e5";
    assert_eq!(found(&[two]), ["1 Even: 1"]);
    assert_eq!(found(&[two, two]), ["1 Even: 2"]);
}

#[test]
fn an_unknown_file_is_refused() {
    assert!(pick_exchanges("Id,Position\n".as_bytes(), 1).is_err());
}

#[test]
fn trades_are_not_all_alike() {
    let rows = |count: usize| -> String {
        let rows = (0..count).map(|id| format!("{id},{KNIGHT},900,80,95,1000,fork,x\n"));
        rows.collect()
    };
    let too_few = |count, alike| {
        let csv = format!("{HEADER}\n{}", rows(count));
        pick_trades(csv.as_bytes(), 5, alike)
            .unwrap_err()
            .to_string()
    };
    assert!(too_few(4, 9).contains("1 Even: 4"));
    assert!(too_few(4, 2).contains("1 Even: 2"));
}
