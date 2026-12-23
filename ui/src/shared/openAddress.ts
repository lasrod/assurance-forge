// Opening a web address out of the case (#1038, CS5 to CS10 of
// docs/roadmap/clickable-solutions.md). One opener for the four places:
// Element Properties and the evidence register, whose links are DATUM's
// External link, and the node's menu and the canvas, which open the address
// themselves. Each opens it inside the user's own click or key, never after
// an await, so the browser's popup rule lets it through.
//
// In the browser a new tab opens it, `noopener noreferrer`, so the site
// learns neither the application nor a handle on it. On the desktop the
// shell opens it in the system's browser, after checking it (CS9); the
// webview never follows it. The status line says it is being opened, or why
// it was not.

import type { DocumentState } from '../document/documentState';

/** What an External link takes to open an address as the shell does. */
export interface LinkProps {
  /** The desktop's: the shell opens it. Absent in the browser, where the link opens a new tab itself. */
  onOpen?: (href: string) => void;
  /** The browser's: the status line, as the tab opens. */
  onClick?: () => void;
  /** Where it opens, read after its text. */
  opensLabel: string;
}

export interface AddressOpener {
  /** Opens `href`, an address `externalHref` gave, now: inside the click or key that asked. */
  open(href: string): void;
  /** The props of an External link to `href`. */
  link(href: string): LinkProps;
}

/**
 * The opener: through `shell` on the desktop (the Core's `openAddress`),
 * else a new tab. `say` puts what happened on the status line.
 */
export function addressOpener(
  shell: ((href: string) => Promise<void>) | null,
  say: (state: DocumentState) => void,
  labels: { browser: string; tab: string },
): AddressOpener {
  const viaShell = (href: string) => {
    if (!shell) return;
    say({ kind: 'addressOpening', address: href, inBrowser: true });
    shell(href).catch((error: unknown) => say({ kind: 'addressFailed', address: href, code: typeof error === 'string' ? error : 'address-unopened' }));
  };
  return {
    open: (href) => {
      if (shell) return viaShell(href);
      // `noopener` makes window.open answer null whether or not the tab opened.
      window.open(href, '_blank', 'noopener,noreferrer');
      say({ kind: 'addressOpening', address: href, inBrowser: false });
    },
    link: (href) =>
      shell
        ? { onOpen: viaShell, opensLabel: labels.browser }
        : { onClick: () => say({ kind: 'addressOpening', address: href, inBrowser: false }), opensLabel: labels.tab },
  };
}
