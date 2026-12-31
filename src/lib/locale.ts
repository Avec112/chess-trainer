/** How a region writes dates, times and numbers, and which day its week begins on. The words are English. */

/** A day is `2026-01-30`, a month `2026-01`, and a time `18:30`. */
export interface Formats {
  /** `30 January` */
  day: (day: string) => string;
  /** `30 January 2026` */
  dayAndYear: (day: string) => string;
  /** `January 2026` */
  monthAndYear: (month: string) => string;
  /** `30 Jan` */
  shortDay: (day: string) => string;
  /** `30 Jan 2026` */
  shortDayAndYear: (day: string) => string;
  /** `Jan 2026` */
  shortMonth: (month: string) => string;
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
  /** Three letters for every month, where British English has "Sept". */
  const short = (options: Intl.DateTimeFormatOptions) => {
    const write = written(options);
    return (date: string) => write(date).replace("Sept", "Sep");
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
    shortDay: short({ day: "numeric", month: "short" }),
    shortDayAndYear: short({ day: "numeric", month: "short", year: "numeric" }),
    shortMonth: short({ month: "short", year: "numeric" }),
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

const names = new Intl.DisplayNames("en", { type: "region", fallback: "none" });

/** `undefined` if the region has no name. */
export const regionName = (code: string) => names.of(code);

/** Retired codes, which WebKitGTK names too and would show Germany twice, and then those that are no countries. */
const LEFT_OUT = "AN BU CS DD DY FX HV NH RH SU TP UK VD YD YU ZR EU EZ QO UN XA XB ZZ".split(" ");

/** The regions to choose from, by name. */
export function regions(): { code: string; name: string }[] {
  const letters = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
  return letters
    .flatMap((first) => letters.map((second) => first + second))
    .filter((code) => !LEFT_OUT.includes(code))
    .flatMap((code) => {
      const name = regionName(code);
      return name ? { code, name } : [];
    })
    .sort((a, b) => a.name.localeCompare(b.name, "en"));
}
