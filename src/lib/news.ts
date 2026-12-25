/** What is new in each version, from the changelog that the releases also use. */
import changelog from "../../CHANGELOG.md?raw";

/** The points of a Markdown list with one line for each. */
export const points = (markdown: string) =>
  markdown
    .split(/\r?\n/)
    .filter((line) => line.startsWith("- "))
    .map((line) => line.slice(2));

/** The newest version comes first. */
export const news = changelog
  .split(/^## /m)
  .slice(1)
  .map((entry) => ({ version: entry.split(/\r?\n/, 1)[0].trim(), points: points(entry) }));
