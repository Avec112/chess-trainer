/** For a day written `2026-01-30`. By UTC, so that summer time moves nothing. */
export const timeOf = (day: string) =>
  Date.UTC(Number(day.slice(0, 4)), Number(day.slice(5, 7)) - 1, Number(day.slice(8)));

export const DAY = 24 * 60 * 60 * 1000;

export const dayAt = (time: number) => new Date(time).toISOString().slice(0, 10);

/** The first day of the week that `time` is in. A weekday is 1 for Monday to 7 for Sunday. */
export const weekStart = (time: number, firstWeekday: number) =>
  time - ((new Date(time).getUTCDay() - firstWeekday + 7) % 7) * DAY;

/** How many of the days are in the week with today, up to today. */
export function sessionsThisWeek(trainedDays: { day: string }[], today: string, firstWeekday: number) {
  const start = dayAt(weekStart(timeOf(today), firstWeekday));
  return trainedDays.filter(({ day }) => day >= start && day <= today).length;
}
