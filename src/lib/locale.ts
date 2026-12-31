/** How a region writes dates, times and numbers, and which day its week begins on. The words are English. */

/** A day is `2026-01-30`, a month `2026-01`, and a time `18:30`. */
export interface Formats {
  /** `30 January` */
  day: (day: string) => string;
  /** `30 January 2026` */
  dayAndYear: (day: string) => string;
  /** `January 2026` */
  monthAndYear: (month: string) => string;
  time: (time: string) => string;
  /** Without decimals unless they are asked for. */
  number: (value: number, decimals?: number) => string;
  /** 1 is Monday, and 7 is Sunday. */
  firstWeekday: number;
}

/** Engines have one or the other, and TypeScript knows neither. */
type WithWeek = Intl.Locale & { getWeekInfo?: () => { firstDay: number }; weekInfo?: { firstDay: number } };

/**
 * The region with its own language, such as `nb-NO`. English there would give American
 * formats, since `en-NO` does not exist, and so would naming the script, as in `en-Latn-GB`.
 */
function localeOf(region: string): WithWeek {
  try {
    return new Intl.Locale(`${new Intl.Locale(`und-${region}`).maximize().language}-${region}`);
  } catch {
    return new Intl.Locale("en-GB");
  }
}

export function formatsFor(region: string | null): Formats {
  const locale = localeOf(region ?? "GB");
  const usual = { calendar: "gregory", numberingSystem: "latn", timeZone: "UTC" };

  const order = new Intl.DateTimeFormat(locale, { ...usual, day: "numeric", month: "long" })
    .formatToParts(0)
    .map(({ type }) => type);
  const english = order.indexOf("day") < order.indexOf("month") ? "en-GB" : "en-US";
  const { hour12 } = new Intl.DateTimeFormat(locale, { ...usual, hour: "numeric" }).resolvedOptions();

  const written = (options: Intl.DateTimeFormatOptions) => {
    const format = new Intl.DateTimeFormat(english, { ...usual, ...options });
    // A day or a month alone is read as UTC.
    return (date: string) => format.format(new Date(date));
  };
  const time = written({
    hour: hour12 ? "numeric" : "2-digit",
    minute: "2-digit",
    hourCycle: hour12 ? "h12" : "h23",
  });

  // Kept by their decimals, since long lists write many numbers.
  const numbers: Intl.NumberFormat[] = [];

  return {
    day: written({ day: "numeric", month: "long" }),
    dayAndYear: written({ day: "numeric", month: "long", year: "numeric" }),
    monthAndYear: written({ month: "long", year: "numeric" }),
    time: (clock) => time(`1970-01-01T${clock}Z`),
    number: (value, decimals = 0) =>
      (numbers[decimals] ??= new Intl.NumberFormat(locale, {
        numberingSystem: "latn",
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
      })).format(value),
    firstWeekday: (locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 1,
  };
}
