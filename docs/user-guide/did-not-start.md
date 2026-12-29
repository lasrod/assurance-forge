# When it does not start

In the browser, Assurance Forge downloads itself each time you open it. If a
part does not arrive or does not run, the page says **Assurance Forge did not
start**, what it saw, what to do, and a code. This page explains the codes.

Your cases are not affected: they are files on your computer, and the page
stopped before it opened one.

## Try this first

1. Press **Reload page**.
2. Open the page in another browser, or on another network such as your
   phone's. If it starts there, the first browser or network is the cause.
3. If it still does not start, press **Copy details** and send the text to
   your IT support, or [report the problem](https://github.com/lasrod/assurance-forge/issues/new/choose).

## The codes

`AF-START-001` comes with the HTTP status the server or the network answered
with, as in `AF-START-001 · HTTP 404`.

| Code | What was seen | What to do |
|---|---|---|
| `AF-START-001` with 404 or 410 | The server does not have a file the page asked for. Often the site was updated while the page was open | Reload the page |
| `AF-START-001` with 401, 403, 407 or 451 | The server, or something on your network, refused a file | Give the details to your IT support |
| `AF-START-001` with another number | The server could not send a file | Wait a few minutes, then reload |
| `AF-START-002` | A request for a file had no answer: no connection, or something blocked it. The browser does not say which | Check the connection. On a company network, give the details to your IT support |
| `AF-START-003` | A download stopped part way | Check the connection, then reload |
| `AF-START-004` | A web page came in place of a file, as when a network shows its own sign-in or "blocked" page | Sign in to the network if it asks. Otherwise, give the details to your IT support |
| `AF-START-005` | One of the application's scripts could not be loaded | Reload. If an extension blocks scripts, allow this site |
| `AF-START-006` | The browser could not prepare the application's WebAssembly | Update the browser, or try another one. Some company settings turn WebAssembly off |
| `AF-START-007` | Everything arrived, but the application did not start | Reload, then report the problem |
| `AF-START-008` | A font file arrived but could not be read | Reload, then report the problem |

If the very first script does not arrive, the page shows `AF-START-005` without
**Copy details**: the script that makes them is the one missing. The code is
enough.

## For IT support

The web application needs these from its own address,
`https://app.assurance-forge.com`, and from no other:

- scripts (`.js`), style sheets and fonts;
- WebAssembly files (`.wasm`), sent as `application/wasm`. Filters that block
  unknown file types often stop these;
- a browser that allows WebAssembly and web workers for the site.

If the web application cannot be allowed, the
[desktop application](https://github.com/lasrod/assurance-forge/releases)
carries all of its files and downloads nothing to start.

If the browser cannot copy the details, the page shows them in a text box.
Copy them by hand. If you have already moved to another control while
waiting for the browser, your focus stays there.

## What the details hold

**Copy details** puts text on your clipboard, and nothing is sent. The text is
in English, whatever language the page is in. It holds the code, the HTTP
status, the name of the file and of the browser's error, how much was
downloaded, the site's address, the version of the page and of the site, the
browser's own description of itself, the time, and a link to this page. It holds nothing from a
case.
