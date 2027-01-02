# Chess Trainer

A desktop trainer that helps beginners memorise common chess openings, as White and as Black, through repetition. It also trains finding the right move in other positions, such as mate and tactics.

## Language

### Opening content

**Opening**:
A named way to start the game, studied from one **Side**, such as the Italian Game as White or the Caro-Kann as Black. It groups one or more **Lines**.
_Avoid_: Defense (as a separate concept), system

**Line**:
One fixed sequence of moves from the starting position until the idea of the **Line** is complete. It never stops just to be short. **Lines** in the same **Opening** share moves until the opponent's reply differs.
_Avoid_: Variation, branch

**Side**:
The colour the player trains as: White or Black.
_Avoid_: Player colour, team

**Register**:
The browsable collection of all **Openings**, grouped as White, Black vs 1. e4, Black vs 1. d4 and Black vs other moves. In each group, the most played at the player's **Level** come first, and answers to particular moves last. **Openings** for a higher **Level** are folded together, one click away, unless the player has started them.
_Avoid_: Library, catalogue, repertoire

**Opening Tree**:
All **Openings** for one **Side** as one tree of moves, with one move in each node. It is for looking around, not for training, and never says that a move is missing.
_Avoid_: Explorer, move tree

**Course**:
The **Openings** the app recommends learning first, in a fixed order. **Openings** that are learned side by side share a place. Against 1. e4, the player chooses between two. The page shows them first, and not again in their group.
_Avoid_: Curriculum, path, programme

**Learning Curve**:
How hard an **Opening** is to learn, as assessed by the author we name and link to. Never our own grade.
_Avoid_: Difficulty, Level

### Training

**Learn**:
Being shown a **Line** move by move, with arrows pointing out each move to play.
_Avoid_: Study, tutorial, demo

**Practice**:
Playing the player's own moves in a **Line** from memory, without arrows. Only **Learned Lines** are practised.
_Avoid_: Drill, quiz, test

**Snapshot**:
A position in the middle of a **Learned Line**, shown without the moves before it. The player plays the one move the **Line** calls for. It does not change when the **Line** is **Due**.
_Avoid_: Puzzle, flashcard

**Wrong Move**:
A legal move made in **Practice** or in a **Snapshot** that is not the move the **Line** calls for, or in an **Exercise** that is not part of a solution. It is announced and taken back so the player can try again.
_Avoid_: Mistake, blunder, error

**Exercise**:
A position from outside the **Openings**, with a solution the player finds on the board, such as mate or winning a piece. For mate, the rules of chess tell whether a move is right. For tactics, an engine did when the **Exercise** was made, and for a **Turning Point**, the **Engine** on the player's computer did. Any mate is right. A **Wrong Move** makes it return at the end of the session, and then after 1, 3 and 7 days. It is done when it is right on the first try, or each time it returns.
_Avoid_: Puzzle, problem, tactic

**Motif**:
What an **Exercise** trains: mate in one, mate in two, defending against mate, **Fork**, **Pin**, **Skewer**, **Discovered Attack**, or the player's own **Turning Points**, called Turning points from your games. The player chooses one to train, and sees two solved examples the first time, except for their own games. For tactics, a short introduction comes before them. A mixed session has all those started, and names the **Motif** only when the **Exercise** is solved.
_Avoid_: Theme, category, type

**Fork**:
One piece attacks two at once, and then takes one of them.
_Avoid_: Double attack

**Pin**:
A piece is attacked and cannot get away, because its king is behind it. Pins to other pieces are not trained.
_Avoid_: Absolute pin

**Skewer**:
A valuable piece is attacked and moves away, and the one behind it is taken.
_Avoid_: X-ray

**Discovered Attack**:
A piece moves out of the way, and the one behind it gets something to attack, such as the king.
_Avoid_: Discovery, discovered check

**Attacker**:
A piece that could take an enemy piece by the way it moves, also if it is pinned. One behind another piece does not count.
_Avoid_: Threat

**Defender**:
A piece that could take back on the square of a piece of its own side, by the way it moves. A king defends, but is never defended.
_Avoid_: Guard, protector

**Exchange**:
The captures on one square, where the sides take in turn. When the player counts, all that can take do so. What is best for both sides may be to stop before that. It never tells whether taking there is the best move.
_Avoid_: Trade (except to the player), capture sequence

**Pack**:
Up to 1000 more **Exercises** with one **Motif** at one **Level**, which the player fetches when they want more. It is stored, and never fetched again.
_Avoid_: Bundle, set, download

**Learned Line**:
A **Line** the player has completed in **Learn** at least once. If the **Line** becomes longer in a later version, **Practice** goes as far as the player has learned it, until they learn the rest.
_Avoid_: Known line, unlocked line, mastered line

**Due**:
Said of a **Learned Line** whose next scheduled **Practice** date has arrived, or of a missed **Exercise** whose day to return has arrived.
_Avoid_: Overdue, pending

**Level**:
The strength of the opponents the player expects, as a range of Lichess ratings: Beginner (below 1100), Improving (1100 to 1499) or Experienced (1500 and up). An **Opening** has the lowest **Level** it suits, by our own rule: what published sources recommend for beginners, and the **Learning Curve**. It has none if they say nothing about it. A **Level** looks the same everywhere: one, two or three filled steps, its name and its color. The app explains all three under "What do the levels mean?".
_Avoid_: Rating, difficulty

**Account**:
A name the player uses on Lichess or Chess.com. The player can add several, also on the same site, to find their **Level** and see **Your Games**. Each can be ticked in the **Selection**. Each can also be kept up to date: then the app looks for new games by itself, at most once a day.
_Avoid_: User, profile, login

**Speed**:
The kind of game by how long the players have to think: Bullet, Blitz, Rapid, Classical or Daily, as the site names it.
_Avoid_: Time control, game type

**Selection**:
The games the player has chosen for **Your Games** and **Turning Points**: which **Accounts**, which **Speeds**, and which period.
_Avoid_: Filter

**Engine**:
The chess program Stockfish, which the player may download from inside the app. The app runs it as a program of its own to judge the positions of the player's games, and to play the **Opponent** when the player plays on. Nothing else needs it, and it is never used during a game on a chess site.
_Avoid_: Computer, AI, analysis

**Opponent**:
Who the player meets when they play on from a position: after a **Line**, a **Snapshot** or an **Exercise**, at a **Turning Point**, or from an **Opening**. The player chooses whether the app shows its moves, plays them too, or leaves them to the player. It plays the best moves of the **Engine**, or moves that suit the player's **Level**: what people at that **Level** would play, mistakes included, if the player has downloaded Maia-3, and otherwise moves of the **Engine** that may be somewhat worse. Nothing that is played is stored.
_Avoid_: Bot, computer

**Turning Point**:
A position in one of the player's own games where the move they played left them a much lower chance of winning than the best move, as judged by the **Engine**. Either the move cost something, or the player missed a chance the opponent had given them. It names what was there when the rules of chess can tell: mate, a **Motif**, or material that could be taken. When one move is clearly best, it is also an **Exercise**. Small differences are never **Turning Points**. Only games in the **Selection** are gone through and shown.
_Avoid_: Mistake, blunder, inaccuracy, error

**Your Games**:
The report on which openings the player plays and meets, made from the games in the **Selection** that are kept on their computer. It includes the positions where the player leaves the **Lines**, shown with each **Opening**. Also openings the app lacks are in it.
_Avoid_: Statistics, analysis, game review

**Dashboard**:
The page called Today: what is **Due**, whether the player does better since they began, what to focus on, and the **Weekly Plan**. It shows one **Account** and one **Speed** at a time, and never says that training was the cause.
_Avoid_: Statistics, home, profile

**Focus**:
Up to three **Openings** or **Motifs** the player has chosen to train now. The app never puts anything in it by itself. All other training stays open.
_Avoid_: Goal, plan, favorites

**Weekly Plan**:
The days of the week the player has chosen to train, with a time for each if they like. It counts the days with any training this week, planned or not, and never says that one was missed.
_Avoid_: Schedule, streak, goal

**Recommendation**:
An **Opening** or a **Motif** the app suggests for the **Focus**, with the reason in one sentence. The player can add it, or turn it down with Not for me until they want it recommended again.
_Avoid_: Advice, tip, task

**Amount**:
How much the player wants to learn: how many **Lines** the app suggests in each **Opening**. Every **Line** is taught to its end. **Openings** that share a place in the **Course** share that number too. The page counts what is learned against it. It follows the **Level** unless the player chooses otherwise.
_Avoid_: Depth, limit

**Frequency**:
How often players at a **Level** play a move in a position. It is known for the opponent's replies, and where the player chooses between **Openings**. For an **Opening**, how many of the counted games at the **Level** reach its typical position.
_Avoid_: Popularity
