//! The Trainer owns every training rule and all content. The UI only
//! sends player actions here and renders what comes back.

mod account;
mod comparison;
mod content;
mod course;
mod dashboard;
mod exchange;
mod exercise;
mod fetching;
mod focus;
mod frequencies;
mod from_games;
mod games;
mod guidance;
mod guide;
mod names;
mod opening_tree;
mod opponent;
mod order;
mod pack;
mod plan;
mod play_on;
mod position;
mod relations;
mod round;
mod schedule;
mod search;
mod selection;
mod session;
mod snapshot;
mod storage;
mod tactics;
mod turning_point;

use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
};

use jiff::{SignedDuration, Timestamp, Zoned, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};

pub use account::{Account, Rating, Site, Speed, Suggestion};
pub use comparison::Change;
pub use content::{ContentError, Line, Opening, RegisterGroup, Side, TreeNode};
pub use course::AgainstE4;
use course::Course;
use dashboard::{AccountGames, Log};
pub use dashboard::{
    Dashboard, GameCharts, Loss, PlannedDay, Played, PlayedDay, Progressed, RatingChange,
    RatingPoint, Share, ShownGames, Split, Trained, TrainedDay, TrainedIn, TrainedStanding,
};
use exchange::ExchangeTasks;
pub use exchange::{Exchange, ExchangeStep, ExchangeTask, Outcome, exchange, exchange_in_order};
use exercise::{Candidates, Exercise, ExerciseSession, ExerciseSet, Standing};
pub use exercise::{
    Example, ExampleStep, ExerciseFile, ExerciseResult, ExerciseView, ExercisesScreen, Motif,
    MotifSummary, PlayedInGame, StepKind,
};
pub use fetching::{Answer, Ask, FetchKind, Fetching};
use fetching::{CHECK_WAIT, KeptMonth, OLDER_WAIT, is_over, month_of, opens_in, zone_of};
use focus::Reasoned;
pub use focus::{
    Focus, FocusChoices, FocusItem, GamesNeeded, InFocus, MOST_CHOSEN, Reason, Recommended,
    TrainNext,
};
use frequencies::Frequencies;
pub use frequencies::{Level, moves_key};
pub use from_games::{FromGames, LeftPosition, PlayedInstead};
use games::Training;
pub use games::{
    Game, GameCounts, GameReport, GameResult, KeptAccount, OpeningAdvice, OpeningInGames, Results,
    UnusedOpening, YourGames,
};
pub use guidance::{Assessment, LearningCurve, Recommendation};
pub use guide::{Guide, LineGuide, Reply};
pub use names::opening_name;
pub use opening_tree::MoveNode;
pub use opponent::{Considered, Help, OpponentHelp, PlayOnHelp, Strength, Weakness, consider};
use pack::{FEW_UNSOLVED, Fetched, LastFetch};
pub use pack::{NextPack, Pack};
use plan::Plan;
pub use plan::{Amount, LineToLearn};
pub use play_on::play_on;
pub use position::{PlacedPiece, PlayedMove, Position, SquareMove};
pub use relations::{Relation, relations};
use round::Round;
use schedule::{Schedule, is_due};
pub use search::SearchResult;
pub use selection::{
    Ending, FetchedGame, GAMES_IN_RUN, LichessAsk, MOST_MONTHS, Selection, lichess_more,
};
use selection::{month_end, month_start};
use session::Session;
pub use session::{Mode, MoveOutcome, MoveResult, Progress, SessionView, Turn};
use snapshot::Snapshot;
use storage::{GoneThrough, Storage};
pub use tactics::tactic;
use turning_point::StoredTurningPoint;
pub use turning_point::{
    Advice, Care, ExerciseKind, Explored, ExploredMove, ExploredStep, Gain, Judge, JudgedLine,
    Judging, Outlook, Score, Stopped, TurningPoint, TurningPointView, TurningPointsScreen,
    Unjudged, Verdict, turning_points,
};

/// The names of the piece set, the board and the themes for dark and for
/// light, and whether the app is dark, light or follows the system. The UI
/// knows which there are. Empty until the player chooses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub pieces: String,
    pub board: String,
    pub dark_theme: String,
    pub light_theme: String,
    pub mode: String,
}

const SHIPPED_CONTENT: &[&str] = &[
    include_str!("../../../content/italian-game.toml"),
    include_str!("../../../content/e4-other-replies.toml"),
    include_str!("../../../content/ruy-lopez.toml"),
    include_str!("../../../content/scotch-game.toml"),
    include_str!("../../../content/vienna-game.toml"),
    include_str!("../../../content/four-knights-game.toml"),
    include_str!("../../../content/bishops-opening.toml"),
    include_str!("../../../content/kings-gambit.toml"),
    include_str!("../../../content/queens-gambit.toml"),
    include_str!("../../../content/london-system.toml"),
    include_str!("../../../content/jobava-london.toml"),
    include_str!("../../../content/stonewall-attack.toml"),
    include_str!("../../../content/english-opening.toml"),
    include_str!("../../../content/englund-gambit.toml"),
    include_str!("../../../content/d4-other-replies.toml"),
    include_str!("../../../content/philidor-defense.toml"),
    include_str!("../../../content/petrovs-defense.toml"),
    include_str!("../../../content/alapin-variation.toml"),
    include_str!("../../../content/kings-pawn-game.toml"),
    include_str!("../../../content/scandinavian-defense.toml"),
    include_str!("../../../content/caro-kann-defense.toml"),
    include_str!("../../../content/french-defense.toml"),
    include_str!("../../../content/pirc-defense.toml"),
    include_str!("../../../content/modern-defense.toml"),
    include_str!("../../../content/hippopotamus-defense.toml"),
    include_str!("../../../content/sicilian-defense.toml"),
    include_str!("../../../content/queens-pawn-game.toml"),
    include_str!("../../../content/slav-defense.toml"),
    include_str!("../../../content/kings-indian-defense.toml"),
    include_str!("../../../content/nimzo-indian-defense.toml"),
    include_str!("../../../content/dutch-defense.toml"),
    include_str!("../../../content/c4-replies.toml"),
    include_str!("../../../content/nf3-replies.toml"),
    include_str!("../../../content/e3-replies.toml"),
    include_str!("../../../content/g3-replies.toml"),
    include_str!("../../../content/b3-replies.toml"),
    include_str!("../../../content/f4-replies.toml"),
    include_str!("../../../content/b4-replies.toml"),
    include_str!("../../../content/nc3-replies.toml"),
    include_str!("../../../content/g4-replies.toml"),
    include_str!("../../../content/d3-replies.toml"),
    include_str!("../../../content/nh3-replies.toml"),
];

/// Written by `crates/count-moves`.
const SHIPPED_FREQUENCIES: &str = include_str!("../../../content/frequencies.toml");

const SHIPPED_COURSE: &str = include_str!("../../../content/course.toml");

const SHIPPED_EXERCISES: &[ExerciseFile] = &[
    ExerciseFile {
        motif: Motif::MateInOne,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/mate-in-one-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::MateInOne,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/mate-in-one-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::MateInOne,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/mate-in-one-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::MateInTwo,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/mate-in-two-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::MateInTwo,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/mate-in-two-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::MateInTwo,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/mate-in-two-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::DefendAgainstMate,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/defend-against-mate-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::DefendAgainstMate,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/defend-against-mate-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::DefendAgainstMate,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/defend-against-mate-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::Fork,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/fork-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::Fork,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/fork-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::Fork,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/fork-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::Pin,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/pin-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::Pin,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/pin-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::Pin,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/pin-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::Skewer,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/skewer-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::Skewer,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/skewer-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::Skewer,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/skewer-experienced.csv"),
    },
    ExerciseFile {
        motif: Motif::DiscoveredAttack,
        level: Level::Beginner,
        rows: include_str!("../../../content/exercises/discovered-attack-beginner.csv"),
    },
    ExerciseFile {
        motif: Motif::DiscoveredAttack,
        level: Level::Improving,
        rows: include_str!("../../../content/exercises/discovered-attack-improving.csv"),
    },
    ExerciseFile {
        motif: Motif::DiscoveredAttack,
        level: Level::Experienced,
        rows: include_str!("../../../content/exercises/discovered-attack-experienced.csv"),
    },
];
const SHIPPED_PACKS: &str = include_str!("../../../content/exercises/packs.csv");
const SHIPPED_EXAMPLES: &str = include_str!("../../../content/exercises/examples.toml");

const SHIPPED_EXCHANGES: &str = include_str!("../../../content/exercises/exchanges.csv");
const SHIPPED_TRADES: &str = include_str!("../../../content/exercises/trades.csv");

/// The content files the Trainer teaches from.
#[derive(Clone, Copy, Default)]
pub struct Content<'a> {
    /// Each file holds one Opening.
    pub openings: &'a [&'a str],
    /// `frequencies.toml`. Without it, no reply has a number.
    pub frequencies: Option<&'a str>,
    /// `course.toml`. Without it, there is no starter course.
    pub course: Option<&'a str>,
    pub exercises: &'a [ExerciseFile<'a>],
    /// `exercises/packs.csv`. Without it, there is nothing to fetch.
    pub packs: Option<&'a str>,
    /// `exercises/examples.toml`. Without it, no Motif has examples.
    pub examples: Option<&'a str>,
    /// `exercises/exchanges.csv`. Without it, the page Attack and defend has no tasks.
    pub exchanges: Option<&'a str>,
    /// `exercises/trades.csv`, for the same page.
    pub trades: Option<&'a str>,
}

#[derive(Debug, thiserror::Error)]
pub enum TrainerError {
    #[error(transparent)]
    Content(#[from] ContentError),
    #[error("progress could not be read or saved: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("the folder for progress could not be created: {0}")]
    Folder(#[from] std::io::Error),
    #[error("progress was saved by a newer version of the app")]
    NewerProgress,
    #[error("there is no line called {0}")]
    UnknownLine(String),
    #[error("there is no opening called {0}")]
    UnknownOpening(String),
    #[error("no session is in progress")]
    NoSession,
}

/// Everything the Trainer needs from the outside world.
pub struct Environment {
    /// The time in the player's time zone.
    pub clock: Box<dyn Fn() -> jiff::Zoned + Send + Sync>,
    /// Seed for every random choice.
    pub seed: u64,
    /// Where progress is stored.
    pub database: PathBuf,
}

pub struct Trainer {
    environment: Environment,
    openings: Vec<Opening>,
    frequencies: Frequencies,
    course: Course,
    /// Those that ship in the app, and those in the Packs the player has fetched.
    exercise_sets: Vec<ExerciseSet>,
    /// Those made from the Turning Points that are stored.
    game_exercises: Vec<Exercise>,
    packs: Vec<Pack>,
    examples: Vec<Example>,
    trades: ExchangeTasks,
    exchanges: ExchangeTasks,
    storage: Storage,
    random: fastrand::Rng,
    session: Option<Session>,
    /// The Lines that follow in a session with all Due Lines. `None` in any
    /// other session.
    due_queue: Option<VecDeque<DueLine>>,
    /// Whether the current Line returned in the same session after a Wrong Move.
    is_retry: bool,
    /// `None` unless the session has Snapshots.
    snapshots: Option<Round<Snapshot>>,
    /// `None` unless the session has Exercises. There is no `session` then.
    exercises: Option<ExerciseSession>,
}

/// A Line waiting in a session with all Due Lines.
#[derive(Clone)]
struct DueLine {
    id: String,
    is_retry: bool,
}

/// What the player can do today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartScreen {
    pub due_lines: usize,
    /// The missed Exercises at the player's Level that have returned.
    pub due_exercises: usize,
    pub learned_lines: usize,
    /// The days until a Line is Due again, when none are Due today.
    pub next_due_in_days: Option<i32>,
    /// `None` when everything the app suggests at the present Amount is learned.
    pub line_to_learn: Option<LineToLearn>,
    /// Whether Lines are Learned in several Openings, so that Snapshots from
    /// them can be mixed.
    pub mixed_snapshots: bool,
}

/// What the register shows before an Opening is chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningSummary {
    pub id: String,
    pub name: String,
    pub eco: String,
    pub group: RegisterGroup,
    /// The Opening's place in the starter course, counted from 1. Openings may
    /// share a place.
    pub course_number: Option<usize>,
    pub lines: usize,
    /// How many Lines the app suggests at the player's Level and Amount.
    pub suggested_lines: usize,
    /// How many of the suggested Lines are learned.
    pub learned_suggested: usize,
    pub learned_lines: usize,
    pub due_lines: usize,
    /// Whether the page folds the Opening away, since it is for a higher Level.
    pub is_folded: bool,
    /// The lowest Level it suits. `None` for an answer to particular moves,
    /// or if the sources say nothing about it.
    pub suits: Option<Level>,
    /// The moves it answers. `None` for an Opening to choose first.
    pub answers: Option<String>,
}

impl Trainer {
    /// Opens the Trainer with the content that ships in the app.
    pub fn open(environment: Environment) -> Result<Self, TrainerError> {
        let content = Content {
            openings: SHIPPED_CONTENT,
            frequencies: Some(SHIPPED_FREQUENCIES),
            course: Some(SHIPPED_COURSE),
            exercises: SHIPPED_EXERCISES,
            packs: Some(SHIPPED_PACKS),
            examples: Some(SHIPPED_EXAMPLES),
            exchanges: Some(SHIPPED_EXCHANGES),
            trades: Some(SHIPPED_TRADES),
        };
        Self::with_content(environment, content)
    }

    /// Opens the Trainer with other content.
    pub fn with_content(environment: Environment, content: Content) -> Result<Self, TrainerError> {
        let openings = content::load(content.openings)?;
        let storage = Storage::open(&environment.database)?;
        let packs = content.packs.map(Pack::read_all).transpose()?;
        let packs = packs.unwrap_or_default();
        let mut exercise_sets: Vec<_> = content
            .exercises
            .iter()
            .map(ExerciseSet::read)
            .collect::<Result<_, _>>()?;
        for (name, rows) in storage.packs()? {
            // One that cannot be read must not stop the app. It can be fetched again.
            let pack = packs.iter().find(|pack| pack.name() == name);
            exercise_sets.extend(pack.and_then(|pack| read_pack(pack, &rows).ok()));
        }
        let mut trainer = Self {
            course: content
                .course
                .map(|file| Course::read(file, &openings))
                .transpose()?
                .unwrap_or_default(),
            openings,
            frequencies: content
                .frequencies
                .map(Frequencies::read)
                .transpose()?
                .unwrap_or_default(),
            exercise_sets,
            game_exercises: vec![],
            packs,
            examples: content
                .examples
                .map(exercise::read_examples)
                .transpose()?
                .unwrap_or_default(),
            trades: ExchangeTasks::new(exchange::read_tasks(content.trades)?),
            exchanges: ExchangeTasks::new(exchange::read_tasks(content.exchanges)?),
            storage,
            random: fastrand::Rng::with_seed(environment.seed),
            environment,
            session: None,
            due_queue: None,
            is_retry: false,
            snapshots: None,
            exercises: None,
        };
        trainer.storage.begin(trainer.today())?;
        trainer.read_game_exercises()?;
        Ok(trainer)
    }

    /// Every Opening, in the order the page shows them.
    pub fn openings(&self) -> Result<Vec<OpeningSummary>, TrainerError> {
        let plan = self.plan()?;
        let course = self.course()?;
        let due = self.due_lines()?;
        let summary = |opening| {
            let (suggested_lines, learned_suggested) = plan.suggested(opening);
            let lines = opening.lines.iter();
            let learned = lines.filter(|line| plan.learned_to(line).is_some());
            let due = opening.lines.iter().filter(|line| due.contains(&line.id));
            OpeningSummary {
                id: opening.id.clone(),
                name: opening.name.clone(),
                eco: opening.eco.clone(),
                group: opening.group,
                course_number: course.number(&opening.id),
                lines: opening.lines.len(),
                suggested_lines,
                learned_suggested,
                learned_lines: learned.count(),
                due_lines: due.count(),
                is_folded: plan.is_folded(opening),
                suits: if opening.answers.is_none() {
                    guidance::suits(opening)
                } else {
                    None
                },
                answers: opening.answers.clone(),
            }
        };
        Ok(plan.page_order().into_iter().map(summary).collect())
    }

    /// Finds Openings by name, ECO code, the name of a Line or the first moves.
    pub fn search(&self, query: &str) -> Vec<SearchResult> {
        search::search(&self.openings, query)
    }

    pub fn opening(&self, id: &str) -> Option<&Opening> {
        self.openings.iter().find(|opening| opening.id == id)
    }

    /// All Openings for a Side as one tree of moves.
    pub fn opening_tree(&self, side: Side) -> Vec<MoveNode> {
        opening_tree::opening_tree(&self.openings, &self.frequencies, side)
    }

    /// How to show the moves of an Opening to the player.
    pub fn guide(&self, opening_id: &str) -> Result<Guide, TrainerError> {
        let opening = self
            .opening(opening_id)
            .ok_or_else(|| TrainerError::UnknownOpening(opening_id.to_owned()))?;
        Ok(Guide::new(
            opening,
            &self.frequencies,
            self.level()?,
            &self.plan()?,
            &self.due_lines()?,
        ))
    }

    /// The ids of all Learned Lines.
    pub fn learned_lines(&self) -> Result<Vec<String>, TrainerError> {
        self.storage.learned_lines()
    }

    /// The ids of all Learned Lines that are Due today or since before.
    pub fn due_lines(&self) -> Result<Vec<String>, TrainerError> {
        let mut lines = self.days_left()?;
        lines.retain(|&(_, days_left)| is_due(days_left));
        Ok(lines.into_iter().map(|(line_id, _)| line_id).collect())
    }

    pub fn start_screen(&self) -> Result<StartScreen, TrainerError> {
        let days_left = self.days_left()?;
        let due_lines = days_left.iter().filter(|&&(_, days)| is_due(days)).count();
        let next_due = days_left.iter().map(|&(_, days)| days).min();
        let plan = self.plan()?;
        let started = self.openings.iter().filter(|o| plan.is_started(o));
        Ok(StartScreen {
            mixed_snapshots: started.count() > 1,
            due_lines,
            due_exercises: self.due_exercises()?.iter().map(Vec::len).sum(),
            learned_lines: days_left.len(),
            next_due_in_days: next_due.filter(|_| due_lines == 0),
            line_to_learn: self.line_to_learn(&plan)?,
        })
    }

    /// From the Focus first, and never from what is turned down.
    fn line_to_learn(&self, plan: &Plan<'_>) -> Result<Option<LineToLearn>, TrainerError> {
        let focus = self.focus()?;
        let mut chosen = focus.chosen.iter().filter_map(TrainedIn::opening_id);
        let in_focus = chosen.find_map(|id| plan.next_line(self.opening(id)?));
        Ok(in_focus.or_else(|| {
            let turned_down = focus.turned_down.iter().filter_map(TrainedIn::opening_id);
            plan.line_to_learn_without(&turned_down.collect::<Vec<_>>())
        }))
    }

    /// Every Learned Line with the days until it is Due.
    fn days_left(&self) -> Result<Vec<(String, i32)>, TrainerError> {
        let today = self.today();
        let mut days_left = vec![];
        for line in self.openings.iter().flat_map(|opening| &opening.lines) {
            if let Some(schedule) = self.storage.schedule(&line.id)? {
                days_left.push((line.id.clone(), schedule.days_left(today)));
            }
        }
        Ok(days_left)
    }

    /// All Wrong Moves the player has ever made in a Line. 0 if it is not learned.
    pub fn wrong_moves(&self, line_id: &str) -> Result<u32, TrainerError> {
        self.storage.wrong_moves(line_id)
    }

    /// Whether the player wants to hear sounds. On until they turn it off.
    pub fn sound_on(&self) -> Result<bool, TrainerError> {
        self.storage.sound_on()
    }

    pub fn set_sound_on(&mut self, on: bool) -> Result<(), TrainerError> {
        self.storage.set_sound_on(on)
    }

    /// How the player wants the board to look.
    pub fn look(&self) -> Result<Look, TrainerError> {
        self.storage.look()
    }

    pub fn set_look(&mut self, look: &Look) -> Result<(), TrainerError> {
        self.storage.set_look(look)
    }

    /// Such as `NO`. Empty until the player chooses one, and then again if they follow the computer.
    pub fn chosen_region(&self) -> Result<String, TrainerError> {
        self.storage.chosen_region()
    }

    pub fn set_chosen_region(&mut self, region: &str) -> Result<(), TrainerError> {
        self.storage.set_chosen_region(region)
    }

    /// The version whose news the player read last. Empty if they have read none.
    pub fn news_read(&self) -> Result<String, TrainerError> {
        self.storage.news_read()
    }

    pub fn set_news_read(&mut self, version: &str) -> Result<(), TrainerError> {
        self.storage.set_news_read(version)
    }

    /// Whether the app may look for newer versions of itself. On until the
    /// player turns it off.
    pub fn update_checks_on(&self) -> Result<bool, TrainerError> {
        self.storage.update_checks_on()
    }

    pub fn set_update_checks_on(&mut self, on: bool) -> Result<(), TrainerError> {
        self.storage.set_update_checks_on(on)
    }

    /// The strength of the player's opponents. Beginner until the player
    /// changes it.
    pub fn level(&self) -> Result<Level, TrainerError> {
        self.storage.level()
    }

    pub fn set_level(&mut self, level: Level) -> Result<(), TrainerError> {
        self.storage.set_level(level)
    }

    /// How many cores the player lets the Engine use. `None` until they choose.
    pub fn engine_cores(&self) -> Result<Option<u32>, TrainerError> {
        self.storage.engine_cores()
    }

    pub fn set_engine_cores(&mut self, cores: u32) -> Result<(), TrainerError> {
        self.storage.set_engine_cores(cores)
    }

    /// The help the player wants when they play on.
    pub fn play_on_help(&self) -> Result<PlayOnHelp, TrainerError> {
        self.storage.play_on_help()
    }

    pub fn set_play_on_help(&mut self, help: &PlayOnHelp) -> Result<(), TrainerError> {
        self.storage.set_play_on_help(help)
    }

    /// A beginner is shown only the Turning Points that name what was there.
    fn shows_unnamed(&self) -> Result<bool, TrainerError> {
        Ok(self.level()? != Level::Beginner)
    }

    /// How many of these Turning Points the page shows at the player's Level.
    pub fn shown(&self, found: &[TurningPoint]) -> Result<usize, TrainerError> {
        let shows_unnamed = self.shows_unnamed()?;
        let shown = found.iter();
        Ok(shown
            .filter(|point| shows_unnamed || point.gain.is_some())
            .count())
    }

    /// How much the player wants to learn. Follows the Level until the player
    /// changes it.
    pub fn amount(&self) -> Result<Amount, TrainerError> {
        self.storage.amount()
    }

    pub fn set_amount(&mut self, amount: Amount) -> Result<(), TrainerError> {
        self.storage.set_amount(amount)
    }

    /// Which Opening the course has against 1. e4.
    pub fn against_e4(&self) -> Result<AgainstE4, TrainerError> {
        self.storage.against_e4()
    }

    /// Nothing the player has learned in the other one is lost.
    pub fn set_against_e4(&mut self, opening: AgainstE4) -> Result<(), TrainerError> {
        self.storage.set_against_e4(opening)
    }

    /// The player's Accounts, in the order they were added.
    pub fn accounts(&self) -> Result<Vec<Account>, TrainerError> {
        self.storage.accounts()
    }

    /// Changes nothing if the player has the Account already. The first one is
    /// kept up to date until the player says otherwise, and later ones are not.
    pub fn add_account(&mut self, account: &Account) -> Result<(), TrainerError> {
        self.storage.add_account(account)
    }

    pub fn set_kept_up_to_date(&mut self, account: &Account, on: bool) -> Result<(), TrainerError> {
        self.storage.set_kept_up_to_date(account, on)?;
        self.storage.set_checks_answered()
    }

    /// The question to those who have been told that the app asks the sites only
    /// when they press: each Account, and whether it is ticked beforehand. `None`
    /// when it is answered.
    pub fn check_question(&self) -> Result<Option<Vec<(Account, bool)>>, TrainerError> {
        let accounts = self.accounts()?;
        if accounts.is_empty() || self.storage.checks_answered()? {
            return Ok(None);
        }
        let is_ticked = accounts.len() == 1;
        let question = accounts.into_iter().map(|account| (account, is_ticked));
        Ok(Some(question.collect()))
    }

    pub fn answer_check_question(&mut self, ticked: &[Account]) -> Result<(), TrainerError> {
        for account in ticked {
            self.storage.set_kept_up_to_date(account, true)?;
        }
        self.storage.set_checks_answered()
    }

    /// The Accounts to look for new games of without being asked: those that are
    /// ticked and not tried today, where the player is.
    pub fn accounts_to_check(&self) -> Result<Vec<Account>, TrainerError> {
        if !self.storage.checks_answered()? {
            return Ok(vec![]);
        }
        let now = (self.environment.clock)();
        let mut due = vec![];
        for account in self.accounts()? {
            let known = self.storage.known(&account)?;
            // A time in the future is from a clock that was wrong.
            let is_tried_today = |at: Timestamp| {
                at <= now.timestamp() && at.to_zoned(now.time_zone().clone()).date() == now.date()
            };
            if known
                .is_some_and(|it| it.is_kept_up_to_date && !it.tried_at.is_some_and(is_tried_today))
            {
                due.push(account);
            }
        }
        Ok(due)
    }

    /// Begins to fetch games of an Account, and notes the time. `None` if it is
    /// too early, there is nothing older to fetch, or the player has removed the
    /// Account.
    pub fn start_game_fetch(
        &mut self,
        account: &Account,
        kind: FetchKind,
    ) -> Result<Option<Fetching>, TrainerError> {
        let now = (self.environment.clock)();
        let Some(known) = self.storage.known(account)? else {
            return Ok(None);
        };
        let minutes = match kind {
            FetchKind::Check => opens_in(known.tried_at, CHECK_WAIT, now.timestamp()),
            FetchKind::Older => opens_in(known.older_at, OLDER_WAIT, now.timestamp()),
        };
        let is_needed = kind == FetchKind::Check || known.has_older(account.site(), &now);
        if minutes > 0 || !is_needed {
            return Ok(None);
        }
        let months = self.kept_months(account)?;
        self.storage.set_asked(account, kind, now.timestamp())?;
        Ok(Fetching::new(account, kind, &known, months, &now))
    }

    /// Stores what is complete of an answer to `Fetching::next`, which then has
    /// what to ask next.
    pub fn take_answer(
        &mut self,
        fetching: &mut Fetching,
        answer: Answer,
    ) -> Result<(), TrainerError> {
        let now = (self.environment.clock)().timestamp();
        let taken = fetching.take(answer);
        if !self.storage.save_taken(fetching, &taken, now)? {
            fetching.stop();
        }
        Ok(())
    }

    /// The months of Chess.com that are kept for an Account.
    fn kept_months(&self, account: &Account) -> Result<Vec<KeptMonth>, TrainerError> {
        let now = (self.environment.clock)().timestamp();
        let mut months = self.storage.kept_months(account)?;
        for month in &mut months {
            // The clock may have been ahead when it was kept.
            month.for_good &= is_over(&month.month, now);
        }
        Ok(months)
    }

    /// The games the player has chosen for Your Games and Turning Points.
    pub fn selection(&self) -> Result<Selection, TrainerError> {
        self.storage.selection()
    }

    /// `false`, and nothing changes, if the period makes no sense. Accounts the
    /// player has not added are left out.
    pub fn set_selection(&mut self, selection: &Selection) -> Result<bool, TrainerError> {
        if !selection.has_valid_period() {
            return Ok(false);
        }
        self.storage.set_selection(selection)?;
        // A session may have Exercises from games that are no longer chosen.
        self.exercises = None;
        self.read_game_exercises()?;
        Ok(true)
    }

    /// The month of the first game of an Account, written `2024-03`.
    pub fn set_first_month(&mut self, account: &Account, month: &str) -> Result<(), TrainerError> {
        self.storage.set_first_month(account, month)
    }

    /// `None` until it is known.
    pub fn first_month(&self, account: &Account) -> Result<Option<String>, TrainerError> {
        self.storage.first_month(account)
    }

    /// Removes also what is stored about the games of the Account.
    pub fn remove_account(&mut self, account: &Account) -> Result<(), TrainerError> {
        self.storage.remove_account(account)?;
        // A session may have Exercises from those games.
        self.exercises = None;
        self.read_game_exercises()
    }

    /// Stores that a game is gone through, with the Turning Points in it.
    /// Changes nothing if the player has removed the Account, or the game is
    /// stored already.
    pub fn save_gone_through(
        &mut self,
        account: &Account,
        ended_at: Timestamp,
        speed: Speed,
        turning_points: &[TurningPoint],
    ) -> Result<(), TrainerError> {
        self.storage
            .add_gone_through(account, ended_at, speed, turning_points)?;
        self.read_game_exercises()
    }

    /// Whether a run must ask the site for games from before the unbroken period:
    /// too few of those in it are new, and the Selection and the Account go
    /// further back. Also when there is no such period yet.
    pub fn reaches_further(
        &self,
        account: &Account,
        selection: &Selection,
    ) -> Result<bool, TrainerError> {
        let now = (self.environment.clock)();
        let Some(known) = self.storage.known(account)? else {
            return Ok(false);
        };
        let Some(kept_from) = known.kept_from(now.timestamp()) else {
            return Ok(true);
        };
        let zone = zone_of(account.site(), now.time_zone());
        let from = selection.from_month.as_deref();
        let from = from.and_then(|month| month_start(month, &zone));
        if from.is_some_and(|from| kept_from <= from) || !known.has_older(account.site(), &now) {
            return Ok(false);
        }
        // Those a run kept further back may have newer ones between them.
        let mut kept = self.storage.kept_games(account, None)?;
        kept.retain(|game| kept_from <= game.ended_at);
        Ok(self.new_games(account, selection, kept)?.len() < GAMES_IN_RUN)
    }

    /// What to ask Lichess for in a run: games from before those that are kept.
    pub fn lichess_ask(
        &self,
        account: &Account,
        selection: &Selection,
    ) -> Result<LichessAsk, TrainerError> {
        let now = (self.environment.clock)();
        let zone = now.time_zone();
        // Those of this Account that ended inside the period.
        let of_account = Selection {
            accounts: vec![account.clone()],
            ..selection.clone()
        };
        let known = self.storage.known(account)?;
        let kept_from = known.and_then(|known| known.kept_from(now.timestamp()));
        let mut gone_through = self.storage.games_gone_through()?;
        gone_through.retain(|game| {
            of_account.holds(&game.account, game.speed, game.ended_at, zone)
                && kept_from.is_none_or(|from| game.ended_at < from)
        });
        let since = selection.from_month.as_deref();
        let until = selection.to_month.as_deref();
        let until = until.and_then(|month| month_end(month, zone));
        // shortcut: an answer is at most 4 MB (`games::SIZE_LIMIT`), about 4000 games, so an Account with that many gone through in the period fails every run; page through them by time (`until`) when a player comes close
        Ok(LichessAsk {
            speeds: selection.speeds.clone(),
            since: since.and_then(|month| month_start(month, zone)),
            until: until
                .into_iter()
                .chain(kept_from)
                .min()
                .map(|end| end - SignedDuration::from_millis(1)),
            most_games: GAMES_IN_RUN + gone_through.len(),
        })
    }

    /// The games that a run goes through, of those that are kept and `fetched`:
    /// the newest in the Selection that are not gone through.
    pub fn to_go_through(
        &self,
        account: &Account,
        selection: &Selection,
        fetched: Vec<FetchedGame>,
    ) -> Result<Vec<FetchedGame>, TrainerError> {
        let mut games = self.storage.kept_games(account, None)?;
        games.extend(fetched);
        let mut addresses = HashSet::new();
        games.retain(|game| addresses.insert(game.address.clone()));
        let mut games = self.new_games(account, selection, games)?;
        games.truncate(GAMES_IN_RUN);
        Ok(games)
    }

    /// Those in the Selection that are not gone through, the newest first. Two
    /// that ended in the same instant are one, see `Storage::add_gone_through`.
    fn new_games(
        &self,
        account: &Account,
        selection: &Selection,
        mut games: Vec<FetchedGame>,
    ) -> Result<Vec<FetchedGame>, TrainerError> {
        let zone = (self.environment.clock)().time_zone().clone();
        let gone_through = self.storage.times_gone_through(account)?;
        games.retain(|game| {
            selection.holds(account, game.speed, game.ended_at, &zone)
                && !gone_through.contains(&game.ended_at.as_millisecond())
        });
        games.sort_by_key(|game| std::cmp::Reverse(game.ended_at));
        games.dedup_by_key(|game| game.ended_at);
        Ok(games)
    }

    /// The month to fetch next from Chess.com, the newest first, or `None` when
    /// the run has what it takes. `months` are all that Chess.com lists, and
    /// `fetched` those fetched so far in this run. Those of the unbroken period
    /// are not fetched again.
    pub fn next_month(
        &self,
        account: &Account,
        selection: &Selection,
        months: &[String],
        fetched: &[String],
    ) -> Result<Option<String>, TrainerError> {
        // Chess.com has every Speed but Classical.
        let has_speed = selection
            .speeds
            .iter()
            .any(|&speed| speed != Speed::Classical);
        let Some(known) = self.storage.known(account)?.filter(|_| has_speed) else {
            return Ok(None);
        };
        let kept_from = known.kept_from((self.environment.clock)().timestamp());
        let kept_from = kept_from.map(|from| month_of(from, &TimeZone::UTC));
        let mut months: Vec<_> = months
            .iter()
            .filter(|month| selection.has_month(month))
            .collect();
        months.sort_by(|a, b| b.cmp(a));
        let kept = self.kept_months(account)?;
        let is_kept = |month: &String| {
            kept_from.as_ref().is_some_and(|from| from <= month)
                || kept
                    .iter()
                    .any(|kept| kept.for_good && kept.month == *month)
        };
        let mut enough = 0;
        for month in months {
            if is_kept(month) || fetched.contains(month) {
                let games = self.storage.kept_games(account, Some(month))?;
                enough += self.new_games(account, selection, games)?.len();
                if enough >= GAMES_IN_RUN {
                    break;
                }
            } else {
                return Ok((fetched.len() < MOST_MONTHS).then(|| month.clone()));
            }
        }
        Ok(None)
    }

    /// Keeps the games of a month of Chess.com in place of those kept before.
    pub fn keep_month(
        &mut self,
        account: &Account,
        month: &str,
        games: &[FetchedGame],
    ) -> Result<(), TrainerError> {
        let now = (self.environment.clock)().timestamp();
        self.storage
            .keep_month(account, month, is_over(month, now), games)
    }

    /// The games kept for an Account that a run goes through.
    pub fn kept_to_go_through(
        &self,
        account: &Account,
        selection: &Selection,
    ) -> Result<Vec<FetchedGame>, TrainerError> {
        self.to_go_through(account, selection, vec![])
    }

    /// The games gone through that are in the Selection, the newest first, and
    /// the Turning Points in them.
    fn chosen(
        &self,
        zone: &TimeZone,
    ) -> Result<(Vec<GoneThrough>, Vec<StoredTurningPoint>), TrainerError> {
        let selection = self.storage.selection()?;
        let mut games = self.storage.games_gone_through()?;
        games.retain(|game| selection.holds(&game.account, game.speed, game.ended_at, zone));
        let ids: HashSet<_> = games.iter().map(|game| game.id).collect();
        let mut points = self.storage.turning_points()?;
        points.retain(|point| ids.contains(&point.game_id));
        Ok((games, points))
    }

    fn read_game_exercises(&mut self) -> Result<(), TrainerError> {
        let zone = (self.environment.clock)().time_zone().clone();
        let (_, stored) = self.chosen(&zone)?;
        let exercises = stored.iter();
        self.game_exercises = exercises
            .filter_map(|stored| turning_point::exercise(stored, &zone))
            .collect();
        Ok(())
    }

    /// What the Engine has found in the games of the Selection.
    pub fn turning_points(&self) -> Result<TurningPointsScreen, TrainerError> {
        let now = (self.environment.clock)();
        let zone = now.time_zone();
        let (games, stored) = self.chosen(zone)?;
        let day =
            |game: Option<&GoneThrough>| game.map(|game| turning_point::day(game.ended_at, zone));
        let ids: Vec<_> = games.iter().map(|game| game.id).collect();
        let views = stored.iter();
        Ok(TurningPointsScreen {
            selection: self.storage.selection()?,
            first_month: self.storage.earliest_first_month()?,
            this_month: now.strftime("%Y-%m").to_string(),
            games: games.len(),
            first_day: day(games.last()),
            last_day: day(games.first()),
            advice: turning_point::advice(&ids, &stored),
            turning_points: views
                .filter_map(|stored| TurningPointView::new(stored, zone))
                .collect(),
            shows_unnamed: self.shows_unnamed()?,
            exercises: self.motif_summary(Motif::YourGames)?,
        })
    }

    /// Where the player comes by trying moves from a Turning Point, written as
    /// `e2e4` for both sides in turn, and what is left for the Engine to judge.
    /// A pawn that reaches the last rank becomes a queen unless the move says
    /// otherwise. Nothing is stored. `None` if there is no such Turning Point,
    /// or a move is not legal.
    pub fn explore_turning_point(
        &self,
        id: i64,
        moves: &[String],
    ) -> Result<Option<(Explored, Option<Unjudged>)>, TrainerError> {
        let stored = self.storage.turning_points()?;
        let stored = stored.iter().find(|stored| stored.id == id);
        Ok(stored.and_then(|stored| turning_point::explore(&stored.point, moves)))
    }

    /// The moves an opponent at the player's Level considers in a position that
    /// `play_on` leads to, and the one it plays. `lines` are the Engine's, for
    /// `Care::Shallow`. Nothing is stored. `None` if none of them is legal.
    pub fn opponent_moves(
        &mut self,
        unjudged: &Unjudged,
        lines: &[JudgedLine],
    ) -> Result<Option<Considered>, TrainerError> {
        let level = self.level()?;
        Ok(opponent::consider(
            unjudged,
            lines,
            Weakness::of(level),
            &mut self.random,
        ))
    }

    /// The rating that makes Maia-3 err as players at the player's Level do.
    pub fn maia_rating(&self) -> Result<u32, TrainerError> {
        Ok(opponent::maia_rating(self.level()?))
    }

    /// The same as `opponent_moves`, from how likely people are to play each move.
    /// `None` if none of them is legal.
    pub fn opponent_moves_like_people(
        &mut self,
        unjudged: &Unjudged,
        chances: &[(String, f64)],
    ) -> Option<Considered> {
        opponent::consider_like_people(unjudged, chances, &mut self.random)
    }

    /// Counts how games relate to the Openings. Games that cannot be read are
    /// left out.
    pub fn count_games<'a>(&self, games: impl IntoIterator<Item = Game<'a>>) -> GameCounts {
        GameCounts::count(&self.openings, games)
    }

    /// What the player's games tell them.
    pub fn game_report(&self, counts: &GameCounts) -> Result<GameReport, TrainerError> {
        let plan = self.plan()?;
        let training = |opening: &Opening| Training {
            is_started: plan.is_started(opening),
            first_line: plan.first_line(opening).id.clone(),
        };
        Ok(GameReport::new(&self.openings, counts, training))
    }

    /// Where the player's games leave the Lines of an Opening.
    pub fn from_games(&self, opening_id: &str) -> Result<FromGames, TrainerError> {
        let opening = self
            .opening(opening_id)
            .ok_or_else(|| TrainerError::UnknownOpening(opening_id.to_owned()))?;
        let (accounts, counts) = self.count_kept_games()?;
        let selection = self.selection()?;
        let ticked = accounts
            .iter()
            .filter(|it| selection.accounts.contains(&it.account));
        Ok(FromGames {
            looked_up_days_ago: ticked.filter_map(|it| it.checked_days_ago).max(),
            positions: from_games::positions(
                opening,
                &self.plan()?,
                &self.storage.learned_on()?,
                counts.departures,
            ),
        })
    }

    /// Starts a session with Snapshots of the Learned positions that
    /// `from_games` shows. `None` if there are none.
    pub fn start_snapshots_from_games(
        &mut self,
        opening_id: &str,
    ) -> Result<Option<SessionView>, TrainerError> {
        let positions = self.from_games(opening_id)?.positions;
        let mut snapshots: Vec<_> = positions
            .into_iter()
            .filter(|position| position.learned)
            .map(|position| Snapshot {
                opening_id: opening_id.to_owned(),
                line_id: position.line,
                step: position.step,
                position: position.position,
            })
            .collect();
        self.random.shuffle(&mut snapshots);
        self.start_snapshot(Round::new(snapshots, false))
    }

    /// What the kept games of the Selection tell the player.
    pub fn your_games(&self) -> Result<YourGames, TrainerError> {
        let (accounts, counts) = self.count_kept_games()?;
        Ok(YourGames {
            accounts,
            selection: self.selection()?,
            first_month: self.storage.earliest_first_month()?,
            this_month: (self.environment.clock)().strftime("%Y-%m").to_string(),
            report: self.game_report(&counts)?,
        })
    }

    /// Whether the player has become better since they began to train.
    pub fn dashboard(&self) -> Result<Dashboard, TrainerError> {
        let now = (self.environment.clock)();
        let kept = self.games_of_accounts(&now)?;
        let began_on = self.storage.began_on()?;
        let games = kept.iter().flat_map(|(_, games)| games);
        let games = games.map(|game| Game::new(game, now.time_zone()));
        let sorted = games::sort(&self.openings, games);
        let chosen = self.storage.shown()?;
        let log = Log {
            lines: self.storage.line_tries()?,
            snapshots: self.storage.snapshot_tries()?,
            exercises: self.storage.exercise_tries()?,
        };
        let learned_on = self.storage.learned_on()?;
        let today = now.date();
        let plan = self.plan()?;
        let focus = self.focus()?;
        let first_tries = self.first_tries(&log)?;
        let (shown, openings) =
            ShownGames::new(&self.openings, &kept, &sorted, chosen, began_on, &now).unzip();
        let often_left = focus::often_left(shown.as_ref(), &openings.unwrap_or_default());
        let comes_back = self.comes_back(now.time_zone())?;
        let by_share = focus::by_share(&first_tries);
        let reasoned = || {
            let by_share = by_share.0.iter().chain(&by_share.1);
            often_left.iter().chain(&comes_back).chain(by_share)
        };
        let in_focus = focus.chosen.iter().map(|what| {
            let reason = reasoned().find(|(it, _)| it == what);
            let reason = reason.map(|(_, reason)| reason.clone());
            self.in_focus(&plan, what.clone(), reason)
        });
        let in_focus = in_focus.collect::<Result<_, _>>()?;
        let mut trained = dashboard::trained(
            &self.openings,
            plan.page_order(),
            &first_tries,
            &learned_on,
            &sorted,
            &log,
            today,
        );
        // Stable, so the rest stay as they were.
        trained.sort_by_key(|row| {
            let place = focus.chosen.iter().position(|it| *it == row.what);
            place.unwrap_or(focus.chosen.len())
        });
        Ok(Dashboard {
            began_on: began_on.to_string(),
            today: today.to_string(),
            trained,
            trained_days: dashboard::trained_days(&log, &learned_on),
            played: Played::new(&kept, &now),
            split: Split::new(&log, today),
            accounts: kept.into_iter().map(|(account, _)| account).collect(),
            focus: Focus {
                chosen: in_focus,
                recommended: self.recommended(&plan, &focus, often_left, comes_back, by_share)?,
                games_needed: GamesNeeded::new(shown.as_ref()),
            },
            shown,
            planned_days: self.storage.planned_days()?,
        })
    }

    /// Replaces the whole plan. No days is no plan.
    pub fn set_planned_days(&mut self, days: &[PlannedDay]) -> Result<(), TrainerError> {
        self.storage.set_planned_days(days)
    }

    /// The Motifs with Exercises for what returns in Turning Points.
    fn comes_back(&self, zone: &TimeZone) -> Result<Vec<Reasoned>, TrainerError> {
        let (games, stored) = self.chosen(zone)?;
        let ids: Vec<_> = games.iter().map(|game| game.id).collect();
        let mut comes_back = vec![];
        for advice in turning_point::advice(&ids, &stored) {
            if !self.exercises(advice.train)?.is_empty() {
                comes_back.push(focus::comes_back(advice));
            }
        }
        Ok(comes_back)
    }

    fn recommended<'a>(
        &'a self,
        plan: &Plan<'a>,
        choices: &FocusChoices,
        often_left: Vec<Reasoned>,
        comes_back: Vec<Reasoned>,
        by_share: (Vec<Reasoned>, Vec<Reasoned>),
    ) -> Result<Vec<Recommended>, TrainerError> {
        let next_line = |without: &[&str]| {
            let opening = self.opening(&plan.line_to_learn_without(without)?.opening)?;
            let reason = if plan.is_in_course(opening) {
                Reason::Course
            } else {
                Reason::NextOpening
            };
            Some((TrainedIn::opening(opening), reason))
        };
        focus::recommend(choices, often_left, comes_back, by_share, next_line)
            .into_iter()
            .map(|(what, reason)| {
                let InFocus { what, next, .. } = self.in_focus(plan, what, None)?;
                Ok(Recommended { what, next, reason })
            })
            .collect()
    }

    fn in_focus<'a>(
        &'a self,
        plan: &Plan<'a>,
        what: TrainedIn,
        reason: Option<Reason>,
    ) -> Result<InFocus, TrainerError> {
        let (done, of, next) = match &what {
            TrainedIn::Opening { id, .. } => {
                let opening = self
                    .opening(id)
                    .ok_or_else(|| TrainerError::UnknownOpening(id.clone()))?;
                let (of, done) = plan.suggested(opening);
                let next = match plan.next_line(opening) {
                    Some(line) => TrainNext::Learn { line_id: line.line },
                    None => TrainNext::Practice,
                };
                (done, of, next)
            }
            &TrainedIn::Motif { motif } => {
                let summary = self.motif_summary(motif)?;
                let next = if summary.total == 0 {
                    TrainNext::NoExercises
                } else if let Some(days) = summary.returns_in_days {
                    let in_days = days.unsigned_abs();
                    TrainNext::Returns { in_days }
                } else {
                    TrainNext::Exercises {
                        is_started: summary.is_started,
                    }
                };
                (summary.solved, summary.total, next)
            }
        };
        Ok(InFocus {
            what,
            done,
            of,
            next,
            reason,
        })
    }

    /// The `first_tries` at each Motif but Turning points from your games, whose
    /// Exercises are not of even difficulty.
    fn first_tries(&self, log: &Log) -> Result<Vec<(Motif, Vec<bool>)>, TrainerError> {
        let motifs = Motif::ALL.into_iter().filter(|&it| it != Motif::YourGames);
        motifs
            .map(|motif| {
                let exercises = self.exercises(motif)?.into_iter();
                let at_level = exercises.map(|it| it.id.as_str()).collect();
                Ok((motif, dashboard::first_tries(log, motif, &at_level)))
            })
            .collect()
    }

    pub fn focus(&self) -> Result<FocusChoices, TrainerError> {
        let mut focus = FocusChoices {
            chosen: vec![],
            turned_down: vec![],
        };
        for (item, is_turned_down) in self.storage.focus()? {
            // An Opening that the app no longer has.
            let Ok(what) = self.trained_in(&item) else {
                continue;
            };
            if is_turned_down {
                focus.turned_down.push(what);
            } else {
                focus.chosen.push(what);
            }
        }
        Ok(focus)
    }

    /// `false`, and nothing is changed, when three others are chosen.
    pub fn choose_focus(&mut self, item: &FocusItem) -> Result<bool, TrainerError> {
        let what = self.trained_in(item)?;
        let chosen = self.focus()?.chosen;
        if chosen.len() >= MOST_CHOSEN && !chosen.contains(&what) {
            return Ok(false);
        }
        self.storage.set_focus(item, false)?;
        Ok(true)
    }

    /// Also takes it out of what is chosen.
    pub fn turn_down(&mut self, item: &FocusItem) -> Result<(), TrainerError> {
        self.trained_in(item)?;
        self.storage.set_focus(item, true)
    }

    /// Neither chosen nor turned down.
    pub fn forget_focus(&mut self, item: &FocusItem) -> Result<(), TrainerError> {
        self.trained_in(item)?;
        self.storage.remove_focus(item)
    }

    fn trained_in(&self, item: &FocusItem) -> Result<TrainedIn, TrainerError> {
        match item {
            FocusItem::Opening { id } => {
                let opening = self
                    .opening(id)
                    .ok_or_else(|| TrainerError::UnknownOpening(id.clone()))?;
                Ok(TrainedIn::opening(opening))
            }
            &FocusItem::Motif { motif } => Ok(TrainedIn::Motif { motif }),
        }
    }

    /// Remembers what the player chose to see. Without a Speed, the one with the
    /// most games. Changes nothing if there is no such Account.
    pub fn set_shown(
        &mut self,
        account: &Account,
        speed: Option<Speed>,
    ) -> Result<(), TrainerError> {
        self.storage.set_shown(account, speed)
    }

    /// What is kept of each Account, and the counts of the games that are in the
    /// Selection.
    fn count_kept_games(&self) -> Result<(Vec<KeptAccount>, GameCounts), TrainerError> {
        let now = (self.environment.clock)();
        let zone = now.time_zone();
        let selection = self.selection()?;
        let mut accounts = vec![];
        let mut chosen = vec![];
        for (kept, mut games) in self.games_of_accounts(&now)? {
            games.retain(|game| selection.holds(&kept.account, game.speed, game.ended_at, zone));
            chosen.extend(games);
            accounts.push(kept);
        }
        let counts = self.count_games(chosen.iter().map(|game| Game::new(game, zone)));
        Ok((accounts, counts))
    }

    /// Every Account with its kept games. Only those of the unbroken periods,
    /// since there may be games missing before them.
    fn games_of_accounts(&self, now: &Zoned) -> Result<Vec<AccountGames>, TrainerError> {
        let mut kept = vec![];
        for account in self.accounts()? {
            let Some(known) = self.storage.known(&account)? else {
                continue;
            };
            let mut games = vec![];
            if let Some(kept_from) = known.kept_from(now.timestamp()) {
                games = self.storage.kept_games(&account, None)?;
                games.retain(|game| kept_from <= game.ended_at);
            }
            let account = KeptAccount::new(account, &known, games.len(), now);
            kept.push((account, games));
        }
        Ok(kept)
    }

    /// Forgets every Learned Line with its schedule and Wrong Moves, every
    /// Snapshot and Exercise tried and the log of Lines, and ends any session in
    /// progress. The player begins again today. Settings, the focus and the plan
    /// are kept.
    pub fn reset_progress(&mut self) -> Result<(), TrainerError> {
        self.storage.remove_progress(self.today())?;
        self.end_session();
        Ok(())
    }

    fn end_session(&mut self) {
        self.session = None;
        self.due_queue = None;
        self.is_retry = false;
        self.snapshots = None;
        self.exercises = None;
    }

    /// Starts Learn from the beginning of a Line, replacing any session in
    /// progress.
    pub fn start_learning(&mut self, line_id: &str) -> Result<SessionView, TrainerError> {
        let session = self.new_session(Mode::Learn, line_id)?;
        self.start(session)
    }

    /// The course as the player has chosen it.
    fn course(&self) -> Result<Course, TrainerError> {
        Ok(self.course.against_e4(self.against_e4()?))
    }

    fn plan(&self) -> Result<Plan<'_>, TrainerError> {
        Ok(Plan::new(
            &self.openings,
            self.course()?,
            self.amount()?,
            self.level()?,
            &self.frequencies,
            self.storage.learned_to()?,
        ))
    }

    /// Starts Practice from the beginning of a Line, replacing any session in
    /// progress. A Line that is not Learned starts in Learn instead.
    pub fn start_practice(&mut self, line_id: &str) -> Result<SessionView, TrainerError> {
        let session = self.new_session(Mode::Practice, line_id)?;
        self.start(session)
    }

    /// Starts Practice of a random Learned Line in an Opening, without telling
    /// which. Common Lines and Lines with Wrong Moves are more likely. An
    /// Opening with no Learned Lines starts Learn with its most common Line.
    pub fn start_opening_practice(
        &mut self,
        opening_id: &str,
    ) -> Result<SessionView, TrainerError> {
        let opening = self
            .opening(opening_id)
            .ok_or_else(|| TrainerError::UnknownOpening(opening_id.to_owned()))?;
        let plan = self.plan()?;
        let first_line = plan.first_line(opening).id.clone();
        let level = self.level()?;
        let mut candidates = vec![];
        for line in &opening.lines {
            let Some(end) = plan.learned_to(line) else {
                continue;
            };
            let path = &line.path[..=end];
            let share = self.frequencies.line_share(level, opening, path);
            candidates.push((line.id.clone(), self.wrong_moves(&line.id)?, share));
        }
        let highest_share = candidates
            .iter()
            .fold(0.0, |highest: f64, &(_, _, share)| highest.max(share));
        let weighted_lines = candidates
            .into_iter()
            .map(|(line_id, wrong_moves, share)| {
                // A Line without Wrong Moves must have a chance too.
                let weight = (1 + wrong_moves) * frequency_factor(share, highest_share);
                (line_id, weight)
            })
            .collect();
        let session = match self.choose_line(weighted_lines) {
            Some(line_id) => self
                .new_session(Mode::Practice, &line_id)?
                .with_secret_line(),
            None => self.new_session(Mode::Learn, &first_line)?,
        };
        self.start(session)
    }

    /// A random Line, where twice the weight is twice as likely.
    fn choose_line(&mut self, weighted_lines: Vec<(String, u32)>) -> Option<String> {
        let total: u32 = weighted_lines.iter().map(|(_, weight)| weight).sum();
        if total == 0 {
            return None;
        }
        let mut target = self.random.u32(..total);
        for (line_id, weight) in weighted_lines {
            if target < weight {
                return Some(line_id);
            }
            target -= weight;
        }
        None
    }

    /// Starts Practice of all Due Lines in random order, without telling which
    /// Line is coming. `None` if nothing is Due.
    pub fn start_due_practice(&mut self) -> Result<Option<SessionView>, TrainerError> {
        let mut due = self.due_lines()?;
        self.random.shuffle(&mut due);
        let queue = due.into_iter().map(|id| DueLine {
            id,
            is_retry: false,
        });
        self.start_next_in(queue.collect())
    }

    /// Goes on to the next Line in a session with all Due Lines. `None` after
    /// the last one. Does nothing until the current Line is complete.
    pub fn next_due_line(&mut self) -> Result<Option<SessionView>, TrainerError> {
        let Some(queue) = self.due_queue.clone() else {
            return Ok(None);
        };
        let session = self.session.as_ref().ok_or(TrainerError::NoSession)?;
        if session.turn() != Turn::Complete {
            return self.view().map(Some);
        }
        self.start_next_in(queue)
    }

    fn start_next_in(
        &mut self,
        mut queue: VecDeque<DueLine>,
    ) -> Result<Option<SessionView>, TrainerError> {
        let Some(line) = queue.pop_front() else {
            return Ok(None);
        };
        let session = self.new_session(Mode::Practice, &line.id)?;
        self.start(session.with_secret_line())?;
        self.is_retry = line.is_retry;
        self.due_queue = Some(queue);
        self.view().map(Some)
    }

    /// Starts a session with Snapshots from the Learned Lines in an Opening, or
    /// from all of them mixed. `None` if there are none.
    pub fn start_snapshots(
        &mut self,
        opening_id: Option<&str>,
    ) -> Result<Option<SessionView>, TrainerError> {
        let plan = self.plan()?;
        let found = match opening_id {
            Some(id) => {
                let opening = self.opening(id);
                let unknown = || TrainerError::UnknownOpening(id.to_owned());
                snapshot::find([opening.ok_or_else(unknown)?], &plan)
            }
            None => snapshot::find(&self.openings, &plan),
        };
        let last_tries = self.storage.last_snapshot_tries()?;
        let last_try = |snapshot: &Snapshot| {
            let key = (snapshot.opening_id.clone(), snapshot.position.clone());
            last_tries.get(&key).copied()
        };
        let chosen = round::choose(found, last_try, &mut self.random);
        self.start_snapshot(Round::new(chosen, opening_id.is_none()))
    }

    /// Goes on to the next Snapshot. `None` after the last one. Does nothing
    /// until the player has found the move in the current one.
    pub fn next_snapshot(&mut self) -> Result<Option<SessionView>, TrainerError> {
        let session = self.session.as_ref().ok_or(TrainerError::NoSession)?;
        if session.mode == Mode::Snapshot && session.turn() != Turn::Complete {
            return self.view().map(Some);
        }
        let next = self.snapshots.take().and_then(Round::next);
        self.start_snapshot(next)
    }

    fn start_snapshot(
        &mut self,
        round: Option<Round<Snapshot>>,
    ) -> Result<Option<SessionView>, TrainerError> {
        let Some(round) = round else {
            return Ok(None);
        };
        let (opening, line) = self.line(&round.current.line_id)?;
        let session = Session::snapshot(opening, line, round.current.step);
        self.start(session)?;
        self.snapshots = Some(round);
        self.view().map(Some)
    }

    /// Replaces any session in progress.
    fn start(&mut self, mut session: Session) -> Result<SessionView, TrainerError> {
        if session.mode != Mode::Snapshot {
            self.storage.set_seen(&session.line_id, self.today())?;
        }
        self.end_session();
        session.add_time((self.environment.clock)().timestamp());
        Ok(self.session.insert(session).view())
    }

    fn line(&self, line_id: &str) -> Result<(&Opening, &Line), TrainerError> {
        self.openings
            .iter()
            .flat_map(|opening| opening.lines.iter().map(move |line| (opening, line)))
            .find(|(_, line)| line.id == line_id)
            .ok_or_else(|| TrainerError::UnknownLine(line_id.to_owned()))
    }

    /// Learn goes to the end of the Line, and Practice as far as the player has
    /// learned it. A Line that is not Learned starts in Learn instead.
    fn new_session(&self, mode: Mode, line_id: &str) -> Result<Session, TrainerError> {
        let (opening, line) = self.line(line_id)?;
        let (mode, end) = match self.plan()?.learned_to(line) {
            Some(end) if mode == Mode::Practice => (mode, end),
            _ => (Mode::Learn, line.end()),
        };
        Ok(Session::new(mode, opening, line, end))
    }

    /// Plays a move for the player. Completing the Line, or a Wrong Move, is
    /// saved at once.
    pub fn play_move(&mut self, from: &str, to: &str) -> Result<MoveResult, TrainerError> {
        if self.snapshots.is_some() {
            return self.play_snapshot_move(from, to, 0);
        }
        let now = (self.environment.clock)();
        let today = now.date();
        let session = self.session.as_mut().ok_or(TrainerError::NoSession)?;
        session.add_time(now.timestamp());
        let outcome = session.play(from, to, &self.openings);
        match outcome {
            MoveOutcome::WrongMove { .. } => self
                .storage
                .add_wrong_move(&session.line_id, Schedule::first(today))?,
            MoveOutcome::Correct if session.turn() == Turn::Complete => {
                self.save_completed_line(today)?;
            }
            _ => {}
        }
        Ok(MoveResult {
            outcome,
            session: self.view()?,
        })
    }

    /// Plays a move in a Snapshot, `millis` after the player saw the position.
    /// The first try is saved at once. The Line's schedule is not changed.
    pub fn play_snapshot_move(
        &mut self,
        from: &str,
        to: &str,
        millis: u32,
    ) -> Result<MoveResult, TrainerError> {
        let session = self.session.as_mut().ok_or(TrainerError::NoSession)?;
        let round = self.snapshots.as_mut().ok_or(TrainerError::NoSession)?;
        let outcome = session.play(from, to, &self.openings);
        let wrong_moves = session.wrong_moves;
        let is_right = outcome == MoveOutcome::Correct;
        let is_first_try = match outcome {
            MoveOutcome::Correct => wrong_moves == 0,
            MoveOutcome::WrongMove { .. } => wrong_moves == 1,
            MoveOutcome::TakenBack { .. } | MoveOutcome::Illegal => false,
        };
        if is_right {
            round.complete(wrong_moves);
        }
        if is_first_try && !round.is_retry() {
            let snapshot = round.current.clone();
            let seen_on = self.last_seen(&snapshot)?;
            self.storage
                .add_snapshot_try(&snapshot, seen_on, self.today(), is_right, millis)?;
        }
        Ok(MoveResult {
            outcome,
            session: self.view()?,
        })
    }

    /// What there is to train besides the Openings, at the player's Level.
    pub fn exercises_screen(&self) -> Result<ExercisesScreen, TrainerError> {
        let motifs = Motif::ALL.into_iter().map(|it| self.motif_summary(it));
        let motifs = motifs.collect::<Result<Vec<_>, TrainerError>>()?;
        let started = || motifs.iter().filter(|it| it.is_started);
        Ok(ExercisesScreen {
            mixed_exercises: started().count() > 1
                && started().any(|it| it.returns_in_days.is_none()),
            motifs,
            fetch_opens_in_minutes: self.fetch_opens_in_minutes(Fetched::Pack)?,
        })
    }

    fn motif_summary(&self, motif: Motif) -> Result<MotifSummary, TrainerError> {
        let today = self.today();
        let level = self.level()?;
        let standings = self.storage.exercise_standings(motif)?;
        let exercises = self.exercises(motif)?;
        let tried = || exercises.iter().map(|it| standings.get(&it.id));
        let days_left = |standing: &Standing| standing.days_left(today).unwrap_or(0);
        let next = tried().map(|it| it.map_or(0, days_left)).min();
        let solved = tried().flatten().filter(|it| it.is_done()).count();
        let fetched = self.sets(motif, level).filter(|set| set.pack.is_some());
        let next_pack = self.next_pack(motif, level).map(|pack| NextPack {
            exercises: pack.exercises,
            bytes: pack.bytes,
            is_recommended: exercises.len() - solved < FEW_UNSOLVED,
        });
        Ok(MotifSummary {
            motif,
            total: exercises.len(),
            fetched: fetched.map(|set| set.exercises.len()).sum(),
            next_pack,
            solved,
            due: tried().flatten().filter(|it| it.is_due(today)).count(),
            returns_in_days: next.filter(|&days| !is_due(days)),
            is_started: !standings.is_empty(),
        })
    }

    /// Every Exercise with a Motif at the player's Level.
    fn exercises(&self, motif: Motif) -> Result<Vec<&Exercise>, TrainerError> {
        // Those from the player's own games are the same at every Level.
        if motif == Motif::YourGames {
            return Ok(self.game_exercises.iter().collect());
        }
        let sets = self.sets(motif, self.level()?);
        Ok(sets.flat_map(|set| &set.exercises).collect())
    }

    fn sets(&self, motif: Motif, level: Level) -> impl Iterator<Item = &ExerciseSet> {
        let sets = self.exercise_sets.iter();
        sets.filter(move |set| set.motif == motif && set.level == level)
    }

    /// The first Pack the player has not fetched.
    fn next_pack(&self, motif: Motif, level: Level) -> Option<&Pack> {
        let mut packs = self.packs.iter();
        packs.find(|pack| {
            let is_fetched = |set: &ExerciseSet| set.pack.as_ref() == Some(&pack.name());
            (pack.motif, pack.level) == (motif, level) && !self.sets(motif, level).any(is_fetched)
        })
    }

    fn fetch_opens_in_minutes(&self, fetched: Fetched) -> Result<Option<u32>, TrainerError> {
        let now = (self.environment.clock)().timestamp();
        let last = self.storage.last_fetch(fetched)?;
        Ok(last.and_then(|last| last.minutes_left(now)))
    }

    /// Returns the Pack to fetch now, at the player's Level. `None` while the
    /// player has to wait, or when all are fetched. It counts as failed until it
    /// is saved, so that closing the app does not end the wait.
    pub fn start_fetch(&mut self, motif: Motif) -> Result<Option<Pack>, TrainerError> {
        if self.fetch_opens_in_minutes(Fetched::Pack)?.is_some() {
            return Ok(None);
        }
        let Some(pack) = self.next_pack(motif, self.level()?).cloned() else {
            return Ok(None);
        };
        self.begin_fetch(Fetched::Pack)?;
        Ok(Some(pack))
    }

    fn begin_fetch(&self, fetched: Fetched) -> Result<(), TrainerError> {
        let last = self.storage.last_fetch(fetched)?;
        let failures = last.map_or(0, |last| last.failures);
        self.set_last_fetch(fetched, failures.saturating_add(1))
    }

    /// Whether the Engine may be fetched now: not while the player has to wait.
    /// It counts as failed until `engine_fetched`, so that closing the app does
    /// not end the wait.
    pub fn start_engine_fetch(&mut self) -> Result<bool, TrainerError> {
        if self.engine_fetch_opens_in_minutes()?.is_some() {
            return Ok(false);
        }
        self.begin_fetch(Fetched::Engine)?;
        Ok(true)
    }

    /// Notes that the Engine was fetched and is in place.
    pub fn engine_fetched(&mut self) -> Result<(), TrainerError> {
        self.set_last_fetch(Fetched::Engine, 0)
    }

    /// How long the player has to wait before fetching the Engine. The wait is
    /// as for Packs, but apart from theirs.
    pub fn engine_fetch_opens_in_minutes(&self) -> Result<Option<u32>, TrainerError> {
        self.fetch_opens_in_minutes(Fetched::Engine)
    }

    /// The same for Maia-3, which has a wait of its own.
    pub fn start_maia_fetch(&mut self) -> Result<bool, TrainerError> {
        if self.maia_fetch_opens_in_minutes()?.is_some() {
            return Ok(false);
        }
        self.begin_fetch(Fetched::Maia)?;
        Ok(true)
    }

    pub fn maia_fetched(&mut self) -> Result<(), TrainerError> {
        self.set_last_fetch(Fetched::Maia, 0)
    }

    pub fn maia_fetch_opens_in_minutes(&self) -> Result<Option<u32>, TrainerError> {
        self.fetch_opens_in_minutes(Fetched::Maia)
    }

    /// Stores a Pack that was fetched, so that it is never fetched again.
    pub fn save_pack(&mut self, pack: &Pack, rows: &str) -> Result<(), TrainerError> {
        let set = read_pack(pack, rows)?;
        self.storage.add_pack(&pack.name(), rows)?;
        self.exercise_sets.push(set);
        self.set_last_fetch(Fetched::Pack, 0)
    }

    fn set_last_fetch(&self, fetched: Fetched, failures: u32) -> Result<(), TrainerError> {
        let last = LastFetch {
            asked_at: (self.environment.clock)().timestamp(),
            failures,
        };
        self.storage.set_last_fetch(fetched, last)
    }

    /// Solved Exercises that show how a Motif works.
    pub fn examples(&self, motif: Motif) -> Vec<&Example> {
        let examples = self.examples.iter();
        examples.filter(|example| example.motif == motif).collect()
    }

    /// Ten tasks where one piece takes and one takes back. The player takes in the
    /// first half, and takes back in the other.
    pub fn trade_tasks(&mut self) -> Vec<ExchangeTask> {
        let round = exchange::TRADE_ROUND;
        self.trades.next_round(round, &mut self.random)
    }

    /// Ten tasks for counting. The player attacks in the first half, and defends in
    /// the other. Each has the fewest Attackers first. None comes again until too few are left. What the player answers is not stored.
    pub fn exchange_tasks(&mut self) -> Vec<ExchangeTask> {
        self.exchanges
            .next_round(exchange::COUNT_ROUND, &mut self.random)
    }

    /// Starts a session with Exercises at the player's Level, replacing any
    /// session in progress. They have one Motif, or without it all the player
    /// has started. `None` if there is nothing to ask today.
    pub fn start_exercises(
        &mut self,
        motif: Option<Motif>,
    ) -> Result<Option<ExerciseView>, TrainerError> {
        let mut found = vec![];
        for candidate in Motif::ALL {
            let standings = self.storage.exercise_standings(candidate)?;
            if motif.map_or(!standings.is_empty(), |motif| motif == candidate) {
                let exercises = self.exercises(candidate)?.into_iter();
                let with_standing = |it: &Exercise| (it.clone(), standings.get(&it.id).copied());
                found.push(exercises.map(with_standing).collect());
            }
        }
        Ok(self.start_exercise_round(found, motif.is_none()))
    }

    /// Starts a session with only the missed Exercises that have returned, from
    /// all Motifs, replacing any other. `None` if there are none.
    pub fn start_due_exercises(&mut self) -> Result<Option<ExerciseView>, TrainerError> {
        let due = self.due_exercises()?;
        Ok(self.start_exercise_round(due, true))
    }

    /// The missed Exercises at the player's Level that have returned, for each Motif.
    fn due_exercises(&self) -> Result<Vec<Candidates>, TrainerError> {
        let today = self.today();
        let due = |motif| {
            let standings = self.storage.exercise_standings(motif)?;
            let exercises = self.exercises(motif)?.into_iter();
            Ok(exercises
                .filter_map(|it| Some((it, *standings.get(&it.id)?)))
                .filter(|(_, standing)| standing.is_due(today))
                .map(|(it, standing)| (it.clone(), Some(standing)))
                .collect())
        };
        Motif::ALL.into_iter().map(due).collect()
    }

    fn start_exercise_round(
        &mut self,
        exercises: Vec<Candidates>,
        is_mixed: bool,
    ) -> Option<ExerciseView> {
        let chosen = exercise::choose(exercises, self.today(), &mut self.random);
        self.end_session();
        self.exercises = Round::new(chosen, is_mixed).map(ExerciseSession::new);
        self.exercises.as_ref().map(ExerciseSession::view)
    }

    /// Goes on to the next Exercise. `None` after the last one. Does nothing
    /// until the player has solved the current one.
    pub fn next_exercise(&mut self) -> Result<Option<ExerciseView>, TrainerError> {
        let mut session = self.exercises.take().ok_or(TrainerError::NoSession)?;
        if session.turn() == Turn::Complete {
            let Some(round) = session.round.next() else {
                return Ok(None);
            };
            session = ExerciseSession::new(round);
        }
        Ok(Some(self.exercises.insert(session).view()))
    }

    /// Plays a move in an Exercise. `millis` is how long the player has thought
    /// about the whole Exercise. The first try is saved once it is wrong or solved.
    pub fn play_exercise_move(
        &mut self,
        from: &str,
        to: &str,
        millis: u32,
    ) -> Result<ExerciseResult, TrainerError> {
        let today = self.today();
        let session = self.exercises.as_mut().ok_or(TrainerError::NoSession)?;
        let (outcome, allowed_mate) = session.play(from, to);
        let is_right = outcome == MoveOutcome::Correct;
        let is_first_try = match outcome {
            MoveOutcome::Correct => session.turn() == Turn::Complete && session.wrong_moves == 0,
            MoveOutcome::WrongMove { .. } => session.wrong_moves == 1,
            MoveOutcome::TakenBack { .. } | MoveOutcome::Illegal => false,
        };
        if is_first_try && !session.round.is_retry() {
            let exercise = &session.round.current;
            self.storage
                .add_exercise_try(exercise, today, is_right, millis)?;
        }
        Ok(ExerciseResult {
            outcome,
            allowed_mate,
            exercise: session.view(),
        })
    }

    /// Points out the move to find at once, when the player asks. It counts as
    /// a Wrong Move, so a move that was shown is not one that was found. Does
    /// nothing unless the player is to move and the arrow is not there.
    pub fn show_exercise_move(&mut self, millis: u32) -> Result<ExerciseView, TrainerError> {
        let today = self.today();
        let session = self.exercises.as_mut().ok_or(TrainerError::NoSession)?;
        let is_first_try = session.show_move() && session.wrong_moves == 1;
        if is_first_try && !session.round.is_retry() {
            let exercise = &session.round.current;
            self.storage
                .add_exercise_try(exercise, today, false, millis)?;
        }
        Ok(session.view())
    }

    /// Plays the opponent's reply in an Exercise. Does nothing on the player's turn.
    pub fn play_exercise_reply(&mut self) -> Result<ExerciseView, TrainerError> {
        let session = self.exercises.as_mut().ok_or(TrainerError::NoSession)?;
        session.play_reply();
        Ok(session.view())
    }

    /// When the player last saw a Learned Line through the position, outside of
    /// Snapshots. `None` if that is not known for all of them.
    fn last_seen(&self, snapshot: &Snapshot) -> Result<Option<Date>, TrainerError> {
        let plan = self.plan()?;
        let mut last = None;
        for line_id in snapshot::lines_through(snapshot, &self.openings, &plan) {
            let Some(seen_on) = self.storage.seen_on(line_id)? else {
                return Ok(None);
            };
            last = last.max(Some(seen_on));
        }
        Ok(last)
    }

    /// Plays the opponent's next move. Does nothing on the player's turn.
    pub fn play_opponent_move(&mut self) -> Result<SessionView, TrainerError> {
        let now = (self.environment.clock)().timestamp();
        let session = self.session.as_mut().ok_or(TrainerError::NoSession)?;
        session.add_time(now);
        session.play_opponent_move();
        self.view()
    }

    fn save_completed_line(&mut self, today: Date) -> Result<(), TrainerError> {
        let session = self.session.as_ref().ok_or(TrainerError::NoSession)?;
        let line_id = &session.line_id;
        self.storage.add_line_try(session, today, self.is_retry)?;
        match session.mode {
            Mode::Learn => self.storage.add_learned_line(
                line_id,
                session.step(),
                today,
                Schedule::first(today),
            ),
            Mode::Practice if session.wrong_moves > 0 => {
                if let Some(queue) = &mut self.due_queue {
                    queue.push_back(DueLine {
                        id: line_id.clone(),
                        is_retry: true,
                    });
                }
                Ok(())
            }
            Mode::Snapshot => Ok(()),
            // Midnight may have made the Line Due again, but a retry never counts.
            Mode::Practice if self.is_retry => Ok(()),
            Mode::Practice => match self.storage.schedule(line_id)? {
                Some(schedule) => self
                    .storage
                    .set_schedule(line_id, schedule.after_flawless_practice(today)),
                None => Ok(()),
            },
        }
    }

    fn view(&self) -> Result<SessionView, TrainerError> {
        let session = self.session.as_ref().ok_or(TrainerError::NoSession)?;
        let mut view = session.view();
        if let Some(queue) = &self.due_queue {
            view.due_lines_left = Some(queue.len());
            view.due_lines_to_repeat = queue.iter().filter(|line| line.is_retry).count();
        }
        if let Some(round) = &self.snapshots {
            view.snapshot = Some(round.progress(view.turn == Turn::Complete));
        } else if view.turn == Turn::Complete {
            let schedule = self.storage.schedule(&session.line_id)?;
            view.returns_this_session = self
                .due_queue
                .as_ref()
                .is_some_and(|queue| queue.iter().any(|line| line.id == session.line_id));
            view.returns_in_days = schedule.map(|schedule| schedule.days_left(self.today()));
            if session.mode == Mode::Learn {
                let plan = self.plan()?;
                let opening = self.opening(&session.opening_id);
                view.next_line = opening.and_then(|opening| plan.next_line(opening));
            }
        }
        Ok(view)
    }

    fn today(&self) -> Date {
        (self.environment.clock)().date()
    }
}

/// How much more likely a Line is in Practice because it is common: from 1 for
/// the rarest to 5 for the most common one that can be chosen.
fn frequency_factor(share: f64, highest_share: f64) -> u32 {
    if highest_share == 0.0 {
        return 1;
    }
    1 + (4.0 * share / highest_share).round() as u32
}

fn read_pack(pack: &Pack, rows: &str) -> Result<ExerciseSet, ContentError> {
    let set = ExerciseSet::read(&ExerciseFile {
        motif: pack.motif,
        level: pack.level,
        rows,
    })?;
    Ok(ExerciseSet {
        pack: Some(pack.name()),
        ..set
    })
}
