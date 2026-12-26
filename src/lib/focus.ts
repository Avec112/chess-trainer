/**
 * Takes over the focus when what had it was removed, such as the card or the button
 * that opened this page. The keyboard and screen readers then go on from here.
 */
export function takeLostFocus(element: HTMLElement) {
  if (document.activeElement === document.body) element.focus({ preventScroll: true });
}
