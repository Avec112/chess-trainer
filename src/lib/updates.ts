/** Newer versions of the app, as found and installed by the desktop shell. */
import { Channel, invoke } from "@tauri-apps/api/core";

export interface NewVersion {
  version: string;
  /** What is new, as a Markdown list. */
  notes: string | null;
}

/**
 * Looks for a newer version if it is time to, and returns it.
 * `null` if there is none, it is not time, or GitHub could not be reached.
 */
export const checkForUpdate = () => invoke<NewVersion | null>("check_for_update");
/** Installs the version found last and restarts the app. Only returns if that fails. */
export const installUpdate = (onProgress: (percent: number) => void) =>
  invoke<void>("install_update", { onProgress: new Channel(onProgress) });
/** Opens the page with all packages in the browser. */
export const openDownloadPage = () => invoke<void>("open_download_page");
