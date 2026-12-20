/**
 * The links of the application followed without loading the page (NAV-1.7): a press on a link to
 * an address of a screen of this origin, with no key that asks the browser for a new tab or
 * window, is opened by the router; every other press is left to the browser.
 */

import { addressOf } from "./addresses";

/** A press on a link, as the router reads it. */
export interface LinkPress {
  /** The button pressed: 0 for the main one. */
  readonly button: number;
  /** Whether a key that changes what the press does was held. */
  readonly modified: boolean;
  /** Whether something already handled the press. */
  readonly handled: boolean;
  /** The link pressed, when the press was on one. */
  readonly link?: PressedLink;
}

/** The link of a press. */
export interface PressedLink {
  /** The address of the link, resolved against the document. */
  readonly href: URL;
  /** The browsing context the link names; empty for the same one. */
  readonly target: string;
  /** Whether the link downloads its address. */
  readonly download: boolean;
}

/**
 * The address the router opens for `press`, path and query, or `undefined` when the browser
 * follows it: another origin, another browsing context, a download, a modified or secondary press,
 * a press already handled, or an address that names no screen.
 */
export function routedHref(press: LinkPress, origin: string): string | undefined {
  const link = press.link;
  if (
    link === undefined ||
    press.handled ||
    press.modified ||
    press.button !== 0 ||
    link.download ||
    (link.target !== "" && link.target !== "_self") ||
    link.href.origin !== origin
  ) {
    return undefined;
  }
  const { pathname, search } = link.href;
  return addressOf(pathname, search).screen === "not-found" ? undefined : pathname + search;
}

/** The press `event` as the router reads it, with the link it was on. */
export function linkPressOf(event: MouseEvent): LinkPress {
  const target = event.target;
  const anchor = target instanceof Element ? target.closest("a[href]") : null;
  const press = {
    button: event.button,
    modified: event.metaKey || event.ctrlKey || event.shiftKey || event.altKey,
    handled: event.defaultPrevented,
  };
  if (!(anchor instanceof HTMLAnchorElement)) {
    return press;
  }
  return {
    ...press,
    link: {
      href: new URL(anchor.href),
      target: anchor.target,
      download: anchor.hasAttribute("download"),
    },
  };
}
