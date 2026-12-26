/**
 * Scrolls only the nearest part that scrolls. `scrollIntoView` would move what
 * is above it out of sight.
 */
export function keepVisible(isCurrent: boolean) {
  return (element: HTMLElement) => {
    const list = element.closest(".scrolls");
    if (!isCurrent || !list) return;
    const { top, bottom } = element.getBoundingClientRect();
    const visible = list.getBoundingClientRect();
    if (top < visible.top) list.scrollTop -= visible.top - top;
    else if (bottom > visible.bottom) list.scrollTop += bottom - visible.bottom;
  };
}
