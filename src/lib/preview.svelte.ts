import { onDestroy } from "svelte";
import { opening as wholeOpening, type Opening } from "./trainer";

/** So that nothing flickers while the pointer only passes by. */
const PREVIEW_AFTER_MS = 250;

/** The preview of the Opening that the player points at, or has reached with the Tab key. For one page. */
export function openingPreview() {
  /** What `OpeningPreview` shows. */
  let shown = $state.raw<{ opening: Opening; line?: number; card: DOMRect } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function hide() {
    clearTimeout(timer);
    timer = undefined;
    shown = null;
  }

  function show(card: HTMLElement, id: string, line?: number) {
    hide();
    const own = setTimeout(async () => {
      try {
        const opening = await wholeOpening(id);
        // The player may have left the card in the meantime.
        if (opening && timer === own) shown = { opening, line, card: card.getBoundingClientRect() };
      } catch (error) {
        // The card works without it.
        console.error(error);
      }
    }, PREVIEW_AFTER_MS);
    timer = own;
  }

  onDestroy(hide);

  return {
    get shown() {
      return shown;
    },
    hide,
    /** The events of the button that leads to the Opening, at one of its Lines if the player searched for it. */
    on: (id: string, line?: number) => ({
      onmouseenter: ({ currentTarget }: { currentTarget: HTMLElement }) => show(currentTarget, id, line),
      onmouseleave: hide,
      onfocus: ({ currentTarget }: { currentTarget: HTMLElement }) => {
        if (currentTarget.matches(":focus-visible")) show(currentTarget, id, line);
      },
      onblur: hide,
    }),
  };
}
