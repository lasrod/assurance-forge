# Clickable solutions: opening a web address from the case

**Authority: plan.** This page says how an `http` or `https` address that
a case holds opens: where, by which gesture, by which rule, and how the
desktop keeps a page from opening what it likes. It is short-lived: once
it is built and checked, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Tracked in issue #1038. It replaces EV12 of
[the evidence register](milestone-3-evidence.md) ("opening a location is
not in this step"). The design is the interaction designer's proposal of 11
December 2026, as the user decided it the same day (CS1). It is built on
DATUM 0.4.0-rc.6's parts for a way out of the product: `ExternalLink` and
`externalHref`, `MenuItem`'s `noteMono`, links in a `Table` cell with
`linksHint`, and the diagram canvas contract's "An address out of the
product".

## The need

A Solution says where its evidence is, and that place is often a web page:
a wiki page, a test report, a ticket. Before this, nothing in the
application opened it; the location field's hint said "It is not opened."
A reader walking the argument wants to open the evidence behind a claim, from
the diagram, the register or the properties, many times a session.

## Decisions

| # | Decision | Why |
|---|---|---|
| CS1 | **Decided by the user on 11 December 2026.** Only `http` and `https` open; anything else (a path, `mailto:`, another scheme) is text, here and in the register. No question before opening: the click is the consent, and the whole address is shown before it (as the link's text or tooltip, the menu item's note or the canvas's tooltip). Four places: Element Properties, the node's menu, the canvas and the evidence register. The designer's other recommendations are taken: a tap selects; the register's Location cell stays one line with the address on hover; a short status line on opening; Open evidence unavailable, with why, when no location is a web address; `mailto:` stays the export's alone (DX15); a host that is not ASCII in punycode wherever an address is shown; an address in prose ends at its first character that is not ASCII; the desktop opens only an address the open case holds | The issue's comments |
| CS2 | **One rule finds an address**, in Rust (`af-weblink`) and in TypeScript (`ui/src/shared/addresses.ts`), both held to one corpus (`testdata/links/corpus.json`). A whole text that starts with `http://` or `https://` and holds no white space, control, bidi or zero-width character or backslash is one address, international characters and all. Otherwise each `http://` or `https://` in it, in lower case and not after an ASCII letter, digit, `+`, `-` or `.`, starts one; it ends at white space, a control, `<`, `>`, `"`, a backtick or CJK punctuation; its host may be international, its path ends at its first character that is not ASCII; then a trailing `. , ; : ! ? '` is dropped, and a closing `) ] }` the address did not open. An address longer than 8,192 characters is text | Each location, name and statement is one text; the register's "; " join is display alone and never split on. Japanese prose has no space to end an address. Some system openers cut a long argument silently |
| CS3 | **What is found is a candidate; it opens only as the parser reads it.** The page links a candidate only if DATUM's `externalHref` reads it (the browser's WHATWG parser: `http` or `https` written in lower case, `//` and a host, no user name or password, no refused character), and opens and shows the address it gives, a host that is not ASCII in punycode. The desktop shell reads it again with the `url` crate's WHATWG parser (CS9) | One rule everywhere: the address shown is the address opened, so `https://apple.com` written with a Cyrillic a shows as `xn--pple-43d.com`. The core finds candidates without a parser, so the WebAssembly build carries none |
| CS4 | **The core marks the addresses drawn.** `af-layout` marks each candidate in a node's drawn name and statement on the lines it is drawn on (`LinkMark`, beside `TermMark`), one mark a line with one `occurrence`, on any node type. A Solution's location is not drawn: no new mark on the notation | Only the layout knows where a wrapped address falls on its lines. A location drawn or a badge would be a new mark on GSN notation for a SACM-only fact (9 December rule) |
| CS5 | **The node's menu** begins with what it opens, apart from the edits: one item per distinct address, the locations' first, in the fields' order, then those drawn in the name and the statement; "Open evidence" on a Solution, "Open link" on any other node, never numbered, as a number would be taken for a location field's; the address is the item's note (`noteMono`), so it is read and seen before it is chosen. Only locations read for the current case revision and case language are offered. While those are being read, the addresses in the node's drawn text are still available. A Solution with a location and no web address has one Open evidence, unavailable, with "Only an http or https address opens." It is the canvas's keyboard route: Shift+F10 or the menu key, the arrows, Enter. In a file open read-only (GF-1) and in a pattern's copy (TP14), whose menus change nothing, the node's menu has these items, and Ask an agent where it is offered; with neither, no menu. Not offered while a move is chosen | The address before the choice, on every input |
| CS6 | **On the canvas** an address drawn in a node's text takes DATUM's canvas contract for an address out of the product: a 1px underline in the text's own colour on every line (2px, all lines, under the pointer), quieter terms told apart by their secondary colour; its glyph boxes are the hit area, never the node's padding; a plain click with a mouse opens it; Ctrl or ⌘ click is the selection's; a press that moves pans; a tap or a pen selects and opens nothing (a pen that hovers too, stricter than the contract, which leaves it open); the address, in mono, in a tooltip after 600 ms, clear of every line the address is drawn on; nothing where the text is too small to read; a term inside an address is not taken by the click. Inert while a move is chosen or a node is dragged | As every other link in drawn text here opens on a plain click (terms, module identifiers, package names). Ctrl or ⌘ click to open would take the selection's gesture |
| CS7 | **Element Properties** lists, under each location field, each web address its stored location holds: a short External link, "Open link", so that a long address is written once, in the field (#1950, 31 December 2026; until then the link's text was the address); several are told apart by their hosts, or by number where two share one. Its name carries the address that opens, for a screen reader, and its tooltip shows it on hover and focus. The field stays the editor; a draft not yet applied opens nothing new. The first location's (?) says what opens; the hint no longer says "It is not opened." Tab from the field reaches its links, Enter opens one. Under the name and description, the same list of the addresses drawn there, the canvas's second keyboard route, which the contract names | A click in a field places the caret. The field above shows the address already; a long one repeated wraps over several lines and says nothing new |
| CS8 | **The evidence register's** Location cell renders each location on its own, its addresses External links, the rest text; one line, cut, the whole on hover. A click on a link opens it and chooses its row; F2 on a row moves to its links, ← and → along them, Enter opens one, Escape back (DATUM's `linksHint` says so). Enter on a row still puts the focus in its location (EV10) | DATUM's Table with links in a cell (decisions/0046) |
| CS9 | **The desktop opens through the shell, by a command that takes no path:** `open_address(address)` opens only an address the WHATWG parser reads as `http` or `https`, written exactly as the parser writes it but for the escape of a character RFC 3986 allows nowhere (`{ } | ^`, a backtick, `" < > \`, a space), which the webview's parser may write where the url crate keeps it (Chromium writes a path's `|` as `%7C`; `af_weblink::same_address`, #1086, held in Chromium, Firefox and WebKit by `ui/e2e/address-corpus.spec.ts`), that the open case holds (`Core::addresses`: its locations, and the names and statements it draws, in the interface language, of the package shown and of every pattern's copy, shown or not: each text Element Properties lists an address of). Anything else is refused (`address-refused`, `address-not-held`) before anything reaches the system's opener, which is `open` on its own thread, as `open_agent_file`. The webview itself never navigates: an External link's default is prevented and the shell is asked | A script in the page cannot have the shell open what the case does not hold (it could still write an address into the case first, #1741), and nothing but a web address reaches ShellExecute (`search-ms:`, `ms-msdt:`, `file:`), which could run something. TM2 holds the command to that (`ALLOWED`) |
| CS10 | **In the browser** a new tab opens it, `rel="noopener noreferrer"` (an External link's own default; `window.open` with `noopener,noreferrer` from the menu and the canvas), inside the click or key, never after an await. The status line says "Opening … in a new tab." or, on the desktop, "Opening … in your browser."; a failure, in the error tone, why | The site learns neither the application's origin nor a handle on it. WebKit drops the user's activation across an await |
| CS11 | **The desktop's webview stays on the application's page** (#1081). The shell makes the main window itself (`create` off in `tauri.conf.json`, held by the Desktop configuration job) with Tauri's `on_navigation` and `on_new_window`: a navigation is let through only to the scheme, host and port of the page's own address (the development server in a build that loads it, else `http://tauri.localhost` on Windows and `tauri://localhost` elsewhere), and every new window is refused (`target="_blank"`, `window.open`, a shifted or middle click). A refusal does nothing the user sees and writes `af-desktop navigation-refused` or `window-refused` with the scheme and host to standard error; the address is not handed to the system's browser (`guard`). A development build trusts the whole of the development server's origin, Vite's `/@fs/` routes among it; a release serves only the embedded interface | A link that misses the shell would otherwise take the window away from the interface, or open a webview window with the page's privileges gone astray. Opening the refused address in the browser instead would let the page open what CS9 and CS12 refuse |
| CS12 | **The product's own links go through the shell too, by a fixed list.** The Guidelines tab's licence is DATUM's External link: in the browser a new tab, `noopener noreferrer`; on the desktop `open_product_address(address)`, which opens only an `http` or `https` address, as the parser writes it, on the list the shell holds (`address::product`: the built-in SCCG catalogue's licence and the source), and refuses anything else with `address-refused`. Since #1577 also a link of the changelog, an issue's number or a page of `docs/` at a commit: since #1741 only one the changelog built into the application holds, not any of that shape. The status line says it is opening, as for a case's address | The licence is not the case's, so `open_address` would refuse it; a command that opened any address would undo CS9. A list built in with the catalogue cannot be added to by the page |

## What is not done here

- **The export** keeps its own rule (`ui/src/viewer/locations.ts`), which
  links `mailto:` too (DX15).
- **An agent opens nothing:** no MCP tool opens an address.

## Checks

- `af-weblink`'s corpus test and `ui/src/shared/addresses.test.ts`, on one corpus.
- `crates/af-api/tests/links.rs`: the marks on their lines, a wrapped
  address on each line, what a case holds.
- `crates/af-desktop/tests/address.rs`: the shell's refusals, and the
  product's fixed list (CS12); `guard`'s tests in `crates/af-window/src/guard.rs`: the
  navigations let through and refused (CS11);
  `ui/src/panels/GuidelinesPanel.links.test.tsx`: the licence through the shell on
  the desktop, a new tab in the browser;
  `tests/commands.rs` (TM2) names the command and why it takes no path.
- `ui/e2e/clickable-solutions.spec.ts`, in Chromium, Firefox and WebKit:
  each of the four places by pointer and keyboard, the canvas's click
  against Ctrl or ⌘ click and a tap, the register's F2.
- The desktop over WebView2 CDP, with the system's opener stubbed by the
  tests' variable (`ASSURANCE_FORGE_OPENED_ADDRESSES`, a debug build only).
