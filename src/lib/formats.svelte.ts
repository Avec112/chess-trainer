/** The formats that every text in the app uses. */
import { formatsFor, type Formats } from "./locale";

export const inUse = $state<{ formats: Formats }>({ formats: formatsFor(null) });

export function useRegion(region: string | null) {
  inUse.formats = formatsFor(region);
}
