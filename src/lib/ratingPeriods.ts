/** What the rating chart shows of a period. No imports, so that Node can test it. */

/** A game. `time` is the wall clock where the player is, read as UTC, so that summer time moves nothing. */
export interface Rated {
  time: number;
  rating: number;
}

export type Period =
  | "today"
  | "week"
  | "month"
  | "threeMonths"
  | "sixMonths"
  | "thisYear"
  | "year"
  | "threeYears"
  | "fiveYears"
  | "max";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
/** After a longer time without a game, the line is flat until the next. */
const BREAK = 7 * DAY;

/** For `2026-12-31T12:30`. */
export const clockTime = (at: string) => Date.parse(`${at}Z`);

const yearOf = (time: number) => new Date(time).getUTCFullYear();
const monthOf = (time: number) => new Date(time).getUTCMonth();

function monthsBefore(time: number, months: number) {
  const date = new Date(time);
  const day = date.getUTCDate();
  date.setUTCMonth(date.getUTCMonth() - months);
  // A day that is not in the month has gone on into the next.
  if (date.getUTCDate() !== day) date.setUTCDate(0);
  return date.getTime();
}

/** Each game with its own change, `null` for the first. */
export const withChanges = <Game extends Rated>(games: Game[]) =>
  games.map((game, index) => ({ ...game, change: index === 0 ? null : game.rating - games[index - 1].rating }));

/** The change in each period up to now. `games` has the oldest first, and at least one. */
export function periodsOf(games: Rated[], now: number): { period: Period; from: number; change: number }[] {
  const first = games[0].time;
  const from: [Period, number][] = [
    ["today", now - (now % DAY)],
    ["week", now - 7 * DAY],
    ["month", monthsBefore(now, 1)],
    ["threeMonths", monthsBefore(now, 3)],
    ["sixMonths", monthsBefore(now, 6)],
    ["thisYear", Date.UTC(yearOf(now), 0)],
    ["year", monthsBefore(now, 12)],
    ["threeYears", monthsBefore(now, 36)],
    ["fiveYears", monthsBefore(now, 60)],
    ["max", first],
  ];
  const always: Period[] = ["today", "thisYear", "max"];
  return from
    .filter(([period, from]) => always.includes(period) || from > first)
    .map(([period, from]) => ({ period, from, change: changeIn(games, from, now) }));
}

/** From the last rating before the period, or the first in it, to the last. */
export function changeIn(games: Rated[], from: number, to: number) {
  const until = games.filter(({ time }) => time <= to);
  if (until.length === 0) return 0;
  const before = until.findLast(({ time }) => time < from) ?? until[0];
  return until[until.length - 1].rating - before.rating;
}

/**
 * `points` are the games to point at: the last in each of `room` equal parts of the
 * period. `line` goes through them, from the rating before the period to its end.
 */
export function drawn<Game extends Rated>(
  games: Game[],
  from: number,
  to: number,
  room: number,
): { points: Game[]; line: Rated[] } {
  const partOf = ({ time }: Rated) => Math.min(Math.floor(((time - from) / (to - from || 1)) * room), room - 1);
  const within = games.filter(({ time }) => time >= from && time <= to);
  let last = games.findLast(({ time }) => time < from);
  const points: Game[] = [];
  const line: Rated[] = last ? [{ time: from, rating: last.rating }] : [];
  within.forEach((game, index) => {
    const isFirstInPart = index === 0 || partOf(within[index - 1]) !== partOf(game);
    if (last && isFirstInPart && game.time - last.time > BREAK) line.push({ time: game.time, rating: last.rating });
    last = game;
    if (index < within.length - 1 && partOf(within[index + 1]) === partOf(game)) return;
    points.push(game);
    line.push(game);
  });
  if (last) line.push({ time: to, rating: last.rating });
  return { points, line };
}

export type Unit = "hour" | "day" | "month" | "year";

const STEPS: [Unit, number[]][] = [
  ["hour", [1, 2, 3, 6, 12]],
  ["day", [1, 2, 7, 14]],
  ["month", [1, 3, 6]],
  ["year", [1, 2, 5, 10]],
];

/** Stops when there is one too many. */
function marksEvery(unit: Unit, step: number, from: number, to: number, most: number) {
  const midnight = Math.ceil(from / DAY) * DAY;
  const year = yearOf(from);
  const timeOf = {
    hour: (at: number) => (Math.floor(from / DAY) * 24 + at * step) * HOUR,
    day: (at: number) => midnight + at * step * DAY,
    month: (at: number) => Date.UTC(year, Math.floor(monthOf(from) / step) * step + at * step),
    year: (at: number) => Date.UTC((Math.floor(year / step) + at) * step, 0),
  }[unit];
  // Over more than a day, midnight is written as the day it begins.
  const unitOf = (time: number) => (unit === "hour" && to - from > DAY && time % DAY === 0 ? "day" : unit);
  const marks = [];
  for (let at = 0; timeOf(at) <= to && marks.length <= most; at++) if (timeOf(at) >= from) marks.push({ time: timeOf(at), unit: unitOf(timeOf(at)) });
  return marks;
}

/** Round times to write below the chart: those of the smallest step that gives at most `most`. */
export function marks(from: number, to: number, most: number): { time: number; unit: Unit }[] {
  for (const [unit, steps] of STEPS)
    for (const step of steps) {
      const found = marksEvery(unit, step, from, to, most);
      if (found.length <= most) return found;
    }
  return [];
}
