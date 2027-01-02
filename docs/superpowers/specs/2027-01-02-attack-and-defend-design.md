# Attack and defend: seeing what attacks and what defends

**Status: approved by the owner on 2027-01-02.** For #53, the first part of the beginner course (#58). Terms follow `GLOSSARY.md`.

## Changed on 2027-01-02, after the owner tried part 1

**This section wins over the rest.** The first version asked the player to count, but gave the answer of a trade where each side stops when it pays. A rook with two attackers and three defenders was "You win material", since the bishop takes it and the queen stays home. That is another subject. So the page goes in steps, one thing at a time:

1. **Trades: what are they worth?** One piece takes and one takes back, shown with arrows. The player answers Good, Even or Bad for them, sees it played, and goes on, ten in a round. It comes first, since "win" means nothing without the values. After the answer, the player can point at the pieces and drag them, as first designed.
2. **Count: how many are there?** The player clicks the pieces that take part: one side attacks and the other defends, so there is no step between the two. Clicking is better than choosing a number, since it shows which piece was missed. The pieces stand in a queue beside the board, the sides in turn, in the order they were clicked, and each has its number on the board. Order matters: the cheapest goes first. The player can undo the last click, click a piece again, or click a place in the queue to go back to it. Then they say whether they win, trade evenly or lose. All take in that order, to the end, and a click in the queue shows that capture. Only positions where counting gives the right answer are used, both when all take and when both sides do what is best.
3. **Choose who takes part.** Not built yet. The player puts the attackers in a queue, and may leave some out, or all. The opponent answers as well as it can. The goal is the best sum, which is not always 0. Positions like the one above belong here.

4. **Sacrifices.** Not built yet, and a level above step 3, since it goes against what the steps before it teach. The same setup as a bad trade: the player gives more than they get, and the opponent takes back. Then the player finds the mate on the board. The Lichess puzzles have real ones, and the rules of chess prove that it is mate in two whatever the opponent answers, so Stockfish is not needed. 20 are picked on the branch `claude/sacrifices`, at most three with the same pieces. Until then, a bad trade only says that it can be a sacrifice.

**Both ways.** In the first half of each round the player attacks. In the other half the piece is theirs, the opponent takes, and the player finds who attacks it and who defends it. It is the same positions seen from the other side, and all that is won or lost is the player's.

The player looks at the board, so the role is shown there: for two seconds in the middle when it changes, "You attack" or "You defend", and all the time on the piece it is about. **Red with a sword is attack, and blue with a shield is defense**, in frames, arrows and symbols. The frame is seen from the player: red around what they attack, blue around what they defend.

What the pieces are worth stands on them in steps 1 and 2. What is missing when the player loses is no longer told: with counting alone it is always more attackers.

## Why

Beginners look at one piece at a time, and do not see that a piece can be taken for free, or that it is defended. The owner wants them to build pictures of how the pieces hang together, first with the app showing it, then without.

- Strong players look more at the relations between pieces than at the pieces ([Reingold et al. 2001](https://www.cs.umb.edu/~marc/pubs/reingold_et_al_psysci2001.pdf)).
- Help that is always there can lead to poor results when it is gone ([a study of movement](https://informahealthcare.com/doi/abs/10.1080/00222890009601379), and the evidence as a whole is mixed). So the page takes the help away.
- We found no study showing that training this makes beginners better. That is an assumption. All were read as summaries only.

## What the player sees

Two parts, built in this order. Each is useful by itself.

1. **The page**, with examples and tasks.
2. **The switch**, which shows the same on boards elsewhere.

### The symbols, the same in both

Taken from the owner's earlier prototype, and drawn anew for the app:

- **Point at a piece, or click it:** a large, faint **sword** on each enemy piece it attacks, and a **shield** on each own piece it defends. A click keeps them until the next click.
- **Small numbers in the corners of the pieces:** a sword with how many attack it, and a shield with how many defend it. Nothing where the number is 0, except a piece that is attacked and has no defender: it is marked, since that is what the player must notice.
- **While a piece is dragged over a square it can go to**, all of it shows how things would be after the move. This is the best part of the prototype: the player sees what a move does before playing it.

The prototype had four numbers on the player's pieces: also how many the piece attacks and defends. These are left out, since pointing at it shows the same on the board.

Sword and shield differ in form, not only in color. With the keyboard, the player goes between the pieces with Tab, and the symbols and a line of text follow: "Knight on e5. Attacked by 2, defended by 1."

### 1. The page

**Attack and defend**, under Exercises in the menu. It is open to all Levels.

**See.** Three examples made by hand, one for each answer below, where the player points at the pieces. The rule is told beside them:

> Count first. More attackers than defenders: you win something. As many: an even trade. Fewer: wait, or add pressure.
> Then look at what they are worth. A pawn that takes a defended knight wins, however many defend it. A queen that takes a defended pawn loses.

"More, as many, fewer" holds only when the pieces are worth the same, and the text says so.

**Count and judge.** Ten tasks in a row, without symbols. One piece of the opponent is pointed out:

    ┌──────────────┐  The knight on e5
    │              │  How many of yours attack it?     0 1 2 3 4
    │    board     │  How many of theirs defend it?    0 1 2 3 4
    │              │  What happens if you take it?
    └──────────────┘  [ You win material ] [ Even trade ] [ You lose material ]

Then the symbols come on, and the captures are played on the board, one by one, with the sum:

    Nxe5 +3   dxe5 −3   Rxe5 +1   = +1 for you

- The question is always what taking **on this square** leads to, never what the best move is. Another move may be better, and the page says so.
- When the answer is that you lose material, it tells what is missing: one more attacker, or a cheaper piece to take with.
- The tasks begin with one attacker, and go on to two and three.
- After ten, it tells how many were right of each kind, and offers ten more. Nothing is stored in this version. How it is remembered and repeated belongs to the course (#58).

### 2. The switch

**Show attacks and defenses**, a button beside the board, where the owner wants it:

| Where | What turning it on means |
|---|---|
| Learn, Practice and Snapshots | The Line or Snapshot does not count as completed: nothing is learned, and the day it returns does not change |
| Exercises from Turning Points | The Exercise does not count as solved, and comes back as if it had not been tried |
| Playing on, also against Maia-3, and trying moves at a Turning Point | Nothing counts there, so it is free |

- It is off when a Line, Snapshot or Exercise begins. Otherwise a player who forgot it would train without anything ever counting.
- The button tells what it costs before it is pressed: "This one will not count." Once it has been on, turning it off does not make it count.
- A Wrong Move made before it was turned on is kept, as today.
- After a Line or an Exercise is complete it has counted already, and the switch is free.
- While playing on, it stays on until it is turned off or the app is closed.
- Whole games against Maia-3 (#52) get it when they are made.

It is not offered in the Exercises for mate and tactics: the owner did not ask for it there, and the symbols come near to giving the answer.

## Must not happen

- Something counts as learned or solved with the symbols on.
- The symbols come on by themselves where the player is training.
- The page says "you win material" where the legal moves say otherwise.
- The boards become slower, or look different, when the symbols are off.

## How it is worked out

**The answer comes from playing the legal captures on the square**, each Side taking with what is best for it, or stopping. Values are those on Basics: 1, 3, 3, 5, 9. So pins and the king are right by themselves, without Stockfish.

**Counting is simple, so the tasks are chosen where simple is true:** none of the pieces that count is pinned or a king, and none stands behind another. These three are what makes counting hard, and can be a later, harder step.

On boards with the switch, the numbers count what attacks the square by the way the pieces move. A pinned piece counts, and one behind another does not. The help text says so.

### What we measured

Checked on 2027-01-02 on the 420 exercises that come with the app, in the position before and after the first move, with the demands above:

- About 920 squares could be used: 318 win material, 116 are even, and 483 lose material.
- **Most have one attacker and at most one defender. Only 34 have two or more of both**, too few to train counting.
- **Counting alone gives the wrong answer on 385 of the squares with a defender**, more than half. So the values cannot be left for later.

The first is why the tasks do not come from the exercises the app already has, as first proposed.

## Approaches

**Where the tasks come from**

- **Chosen from the Lichess puzzles by `crates/make-packs`, and put in the app (chosen, a change from what was agreed).** Real positions, as the owner wanted, and enough with two and three attackers. About 100 tasks is a few kB. Nothing is fetched.
- **From the exercises in the app.** What was agreed, but too few where counting matters.
- **Made by hand.** Tidy, but so few that the answers are remembered. Used for the three examples only.

**Where attacks are worked out**

- **In the Trainer, from the pieces on the board (chosen).** One set of rules, as decided for playing on. `Position` has the pieces, and that is enough to tell what attacks what, so it works on every board without giving the UI the FEN before a Line is complete.
- **In the UI.** Faster while dragging, but a second set of rules to keep alike.

## For the builder

- `attacks` in `crates/trainer/src/tactics.rs` finds the squares a piece attacks. It needs a `Board`, and the switch has only the pieces, so take out the part that needs no more than the occupied squares.
- The exchange on a square needs the FEN, and is used for the tasks only. `make-packs` must use the same function to choose them, so that the two cannot disagree. A test goes through every task in the app.
- As many tasks of each answer, or the player learns to guess. At least a third should be those where counting alone is wrong.
- `Board.svelte` draws the symbols over the pieces, and gets them as a prop. Without it, nothing is drawn and nothing is asked for.
- Draw the sword and the shield as SVG of our own. Where the prototype's pictures come from is not known.
- For part 2, the Trainer keeps that the round does not count, not the UI. Look at how Show the move works in Exercises. Check also what Learn, Practice and the dashboard store, so that nothing is counted by another way.
- New terms for `GLOSSARY.md`: Attacker, Defender and Exchange.
- Part 1 needs no change to the database. Part 2 should not need one either.

### Tests

In the Trainer: attacks for each kind of piece and through pieces; exchanges with more, as many and fewer attackers, with a cheap and an expensive piece, with a pin and with a king; every task has the answer it says. For part 2: a Line, a Snapshot and an Exercise with the symbols on leave the progress as it was, also when they are turned off before the end. By hand in the app: pointing, clicking, dragging, the keyboard, both colors at the bottom, and the smallest window.

## Left out

- Empty squares and who controls them. The prototype marked those under threat.
- Pins, kings and pieces behind each other in the tasks.
- Finding the free piece yourself (#55), and longer trades (#34). Both build on this.
- Storing results, and repetition.

## Our own choices, to check

1. Two numbers on each piece instead of the prototype's four.
2. Exercises for mate and tactics do not get the switch.
3. Nothing is stored from the page in this version.
4. The switch is off for each new Line, Snapshot and Exercise.
