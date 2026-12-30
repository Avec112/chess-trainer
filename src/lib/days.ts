/** For a day written `2026-01-30`. By UTC, so that summer time moves nothing. */
export const timeOf = (day: string) =>
  Date.UTC(Number(day.slice(0, 4)), Number(day.slice(5, 7)) - 1, Number(day.slice(8)));

export const DAY = 24 * 60 * 60 * 1000;

export const dayAt = (time: number) => new Date(time).toISOString().slice(0, 10);
