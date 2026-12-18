/**
 * The focus after a navigation (NAV-6.2): it moves to the heading of the new screen or tab, the
 * first heading inside it, which takes the focus only by script.
 */

/** The headings a screen or a tab can start with. */
const HEADINGS = "h1, h2, h3, h4, h5, h6";

/**
 * Move the focus to the heading of `screen` and give its words, to be said; give nothing and
 * leave the focus where it is when `screen` has no heading.
 */
export function focusHeadingOf(screen: ParentNode): string | undefined {
  const heading = screen.querySelector<HTMLElement>(HEADINGS);
  if (heading === null) {
    return undefined;
  }
  if (!heading.hasAttribute("tabindex")) {
    heading.setAttribute("tabindex", "-1");
  }
  heading.focus();
  return heading.textContent.trim();
}
