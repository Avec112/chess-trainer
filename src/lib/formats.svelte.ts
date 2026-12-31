/** The formats that every text in the app uses. */
import { formatsFor, regions, type Formats } from "./locale";

/** `chosen` is empty while the player follows `system`, the region of the computer. */
export const inUse = $state<{ formats: Formats; system: string | null; chosen: string }>({
  formats: formatsFor(null),
  system: null,
  chosen: "",
});

/** A chosen region this version does not know counts as not chosen. */
export function useRegion(system: string | null, chosen: string) {
  inUse.system = system;
  inUse.chosen = regions().some(({ code }) => code === chosen) ? chosen : "";
  inUse.formats = formatsFor(inUse.chosen || system);
}
