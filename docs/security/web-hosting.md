# The web application's hosting

The web application is built and deployed from this repository (decided by
the user on 5 and 8 December 2026, [#562](https://github.com/lasrod/assurance-forge/issues/562);
SD16, SD18 and SD20 of [Security for 1.0](../roadmap/security-1-0.md); B8 of
[the threat model](threat-model.md#b8-the-hosting-and-its-deploy)). It is
served by Cloudflare as static files, from a Worker with no script, on two
hosts of its own, so that each keeps its browser storage apart (BS1):

| Environment | Address | What it serves | Deployed |
|---|---|---|---|
| `daily` | `https://daily.assurance-forge.com` | `main` | each night at 03:41 UTC, when `main` changed since the last daily deploy and its **CI** and **Security** runs passed |
| `production` | `https://app.assurance-forge.com` | the latest published release, pre-releases included | when a release is published, from its tag, if no later release is published and its commit's **CI** and **Security** runs passed, once the maintainer approves |

Each build names itself: the version, the date of its commit (UTC), the
commit, and whether it is the daily build, on the welcome page and in
`/version.json`. The menu bar shows it always: the commit on `daily`, the
version on `production` (#1266).

A page left open over a deploy keeps running its own build. It asks its own
site for `/version.json` when it is returned to 30 minutes or more after it
last asked, and when a file it fetches late (the exporter, the example, the
Japanese fonts, the licences) did not come. It sends nothing about the case.
If the site has another build, the status bar says that a new version is
available, with **Reload**; the page never reloads by itself (#1568).

## What does it

| File | What it is |
|---|---|
| `.github/workflows/web.yml` | The **Web application** workflow: what to build, the build, the attestation and the two deploys |
| `deploy/web/_headers` | The response headers: the one file the hosting is made from (SD16) |
| `deploy/web/wrangler.jsonc` | The Worker: static assets only, two environments, no routes, no `workers.dev` address and no preview URLs |
| `deploy/web/package.json`, `pnpm-lock.yaml` | Wrangler, pinned, with its own lockfile |
| `deploy/web/pack.sh` | Packs the staged site into one file, the same bytes for the same commit |
| `deploy/web/site.mjs` | Checks the header file, stages the site from `ui/dist`, and checks the deployed site |
| `ui/vite.config.ts` | Names the build (`__AF_BUILD__`, `version.json`, from `AF_BUILD_CHANNEL`, and `AF_AGENTS_RELEASE` for the release af-mcp is downloaded from); with `AF_PREVIEW_HEADERS=1`, `vite preview` sends the header file's headers |

A run goes like this:

1. **What to build** (`gate`; read-only token, no secret). A published
   release is deployed when its tag is the workspace's version and on
   `main`, no release of a later version is published (SemVer precedence,
   `node deploy/web/site.mjs release`: a 0.3.2 fix published after 0.4.1
   is not deployed, and app. keeps 0.4.1; a pre-release counts,
   since before 1.0 every release is one), and its commit's latest **CI**
   and **Security** runs on the push to `main` passed (otherwise the run
   fails: re-run it once they have). `main` is deployed when its commit is
   not the one the last successful daily deploy recorded and its latest
   **CI** and **Security** runs on the push to `main` passed; otherwise the
   run builds and stops, and its summary says that daily was not deployed.
   Either way, checks still running are waited for, up to 105 minutes.
2. **Build the site** (`build`; `contents: read`, no secret, no cache). Not
   for a release: the **Release** workflow built its site from the tag in the
   same way, and the release holds it (`assurance-forge-<version>-web.tar.gz`)
   with its SBOM, checksum and attestation, so that what `app.` serves is kept
   with the release and is not a second build (#1688). For `main`: the
   core as WebAssembly, the interface's production build, checked for
   test-only switches and named by its channel, and the site staged:
   `public/` (the build and `_headers`) with the Worker's configuration,
   Wrangler's lockfile and `site.mjs` beside it, checked by Wrangler with
   nothing uploaded, and packed into one `.tar.gz` (entries sorted, owned by
   no one, dated by the commit) with its `SHA256SUMS`.
3. **Attest the site** (`attest`; `id-token` and `attestations` only). Only
   for a run that deploys what it built. GitHub's build provenance for the `.tar.gz`.
4. **Deploy** (`deploy-daily` or `deploy-production`; the only jobs that see
   the Cloudflare token, each in its GitHub Environment). They check out
   nothing and build nothing: the `.tar.gz`, daily's from this run and
   production's downloaded from the release, has its attestation verified
   with `gh attestation verify` against the workflow that built it, the ref
   and the commit, is unpacked, and deployed with
   the Wrangler of its lockfile (no install scripts). Then `site.mjs live`
   checks that the site serves this commit's `version.json` and every header
   of the file's `/*` rule.

A pull request that changes the workflow or `deploy/web/`, a fork's
included, runs steps 1 and 2 as a dry run: no attestation, no token. No
workflow uses `pull_request_target`. Run by hand (**Run workflow**) on
`main`, it is the night's run under the same conditions; on any other branch
or tag, a dry run.

## The headers

Every response carries the `/*` rule of `deploy/web/_headers`:

| Header | Value | Why |
|---|---|---|
| `Content-Security-Policy` | `default-src 'none'` | Nothing is allowed that is not named below; `object-src`, `frame-src` and the rest fall back to it |
| | `script-src 'self' 'wasm-unsafe-eval'` | The application's own scripts, and the core's WebAssembly, compiled in its worker; no inline or `eval`'d script |
| | `worker-src 'self'` | The core's module worker (`wasm.worker.ts`) |
| | `connect-src 'self' ws://127.0.0.1:47613` | The application's own files (the core, the export module, the faces, the example), and the web link to af-mcp on the loopback address (WL4, WL12); `upgrade-insecure-requests` is left out, as it would make that `wss://`, which af-mcp does not speak |
| | `style-src 'self' 'sha256-38Rh…'` | The application's style sheet, and one style element by its hash: react-aria's (`react-aria-pressable-style`), which DATUM's buttons bring. A new react-aria that changes it fails `e2e/csp.spec.ts` until the hash is updated |
| | `img-src 'self' data:`, `font-src 'self' data:` | DATUM's style sheet carries small icons and faces as `data:` addresses, as the desktop's CSP allows |
| | `manifest-src 'self'` | |
| | `base-uri 'none'`, `form-action 'none'`, `frame-ancestors 'none'` | None falls back to `default-src`; no other site may frame the application |
| `X-Content-Type-Options` | `nosniff` | |
| `Strict-Transport-Security` | `max-age=63072000; includeSubDomains` | Two years. Not preloaded: that is the whole domain's decision. The zone's own HSTS (step 7 [below](#in-cloudflare)) does not reach the Worker's responses: this header is theirs |
| `Referrer-Policy` | `no-referrer` | |
| `Permissions-Policy` | camera, microphone, geolocation and the other sensors and devices off | The application uses none |
| `Cross-Origin-Opener-Policy` | `same-origin` | A page the application opens (a case's web address, `noopener`) has no hold on it |
| `Cross-Origin-Resource-Policy` | `same-origin` | No other site loads its files |
| `Cross-Origin-Embedder-Policy` | `require-corp` | With the opener policy, the browser isolates the page from other origins (`crossOriginIsolated`). It costs nothing: everything the page loads, the core, its worker, the faces and the Japanese ones fetched later, is its own origin's, and the web link is a WebSocket, which the policy does not reach (#1203, `e2e/csp.spec.ts`) |
| `Cache-Control` | `no-cache` | `index.html` and `version.json` are asked for again each time |

Under `/assets/*`, Vite's files, each named by a hash of its content,
`Cache-Control` is `public, max-age=31536000, immutable`.

Each file a browser reads as text is given its `Content-Type` with its
character set (ASVS 5.0 V4.1.1): `/` (`index.html`) `text/html; charset=utf-8`,
`*.js` `text/javascript; charset=utf-8`, `*.css` `text/css; charset=utf-8`,
`*.svg` `image/svg+xml; charset=utf-8`, and the example case, `*.xmi`,
`application/xml; charset=utf-8`. Cloudflare names a type from the extension
with no charset, and none for `.xmi`; a rule's `Content-Type` replaces
Cloudflare's (its static assets set a header a rule names, as `wrangler dev`
showed on 13 December 2026). The other files are binary, or JSON, which is
UTF-8 by its standard and has no charset parameter: `.wasm`, `.png`, `.ico`,
`.ttf`, `.woff`, `.woff2`, `.json` (`TYPED` in `site.mjs`). `site.mjs stage`
refuses a build with a file of any other extension the header file does not
type.

The site sets no cookie, runs no server code and collects nothing: the
Worker has no script, its logs are off, and Wrangler sends Cloudflare no
usage data. Cloudflare's own edge adds `Report-To` and `NEL` headers (Network
Error Logging), which ask the browser to report a failure to reach the site
to Cloudflare: a zone setting, not the repository's ([below](#the-host)).

## The host

How the host answers is Cloudflare's, partly by the zone's settings, which
only the maintainer can change. Read from `daily.assurance-forge.com` on 13
December 2026 (the commands are in [the ASVS assessment](asvs-5-l2.md#the-live-host-13-december-2026)):

| | Found | ASVS 5.0 | Whose |
|---|---|---|---|
| TLS versions | 1.2 and 1.3 alone: 1.0 and 1.1 were accepted until the maintainer set the zone's minimum to TLS 1.2 on 13 December 2026, and are refused since (the protocol version alert) | V12.1.1: met | The zone's **Minimum TLS Version**: the maintainer's ([below](#in-cloudflare), step 6) |
| Cipher suites | The strongest preferred (ECDHE with AES-GCM or ChaCha20-Poly1305); on TLS 1.2 also CBC suites with SHA-1 (`ECDHE-RSA-AES128-SHA`) and RSA key exchange without forward secrecy (`AES128-GCM-SHA256`, `AES128-SHA`) | V12.1.2: accepted; Cloudflare's defaults, accepted in writing by the maintainer on 13 December 2026, looked at again at SR15 | The zone's cipher suites, which Cloudflare lets be restricted only with Advanced Certificate Manager, a paid add-on the maintainer chose not to take |
| Certificate | Google Trust Services (WE1) for `assurance-forge.com`, `daily.assurance-forge.com` and `*.daily.assurance-forge.com`, trusted by OpenSSL's and Node's stores, issued 12 December 2026 for 60 days, renewed by Cloudflare | V12.2.2: met | Cloudflare's |
| Plain HTTP | `301` to the same address over HTTPS | V12.2.1: met | Cloudflare's |
| `TRACE` | `405`, from Cloudflare's edge, before the Worker; that answer carries none of the header file's headers, no HSTS (the zone's does not reach it either) and `text/html` without a charset | V13.4.4: met. V3.4.1 and V4.1.1: that answer accepted as not the application's response, by the maintainer on 13 December 2026 (AS6 of [the assessment](asvs-5-l2.md#decisions-proposed-by-this-page)) | Cloudflare's |
| A folder (`/assets/`) | `404`, empty | V13.4.3: met | The Worker's static assets: no listing |
| Network Error Logging | `Report-To` and `NEL` on every response, so a browser that fails to reach the site reports it to Cloudflare (its URL, the error, the time; no case: no URL of the site carries one) | Not a requirement | The zone's **Network Error Logging**: kept on, decided by the maintainer on 13 December 2026 |

`site.mjs live` checks the first five after each deploy: TLS 1.0 and 1.1
refused (only the host's protocol-version refusal counts; anything else is
asked again until the wait ends), 1.2 and 1.3 accepted by a client with
its defaults, which checks the certificate for the name, plain HTTP
redirected, `TRACE` refused, `/assets/` not listed. A folder listed is the
Worker's, the repository's, and fails the deploy. The rest are the zone's
settings, which no deploy can change: each is a warning on the run, and
the deploy still counts as done, so the next night does not deploy the
same commit again. That `405` carries no HSTS is not a finding (AS6). The
cipher suites are
not checked: Cloudflare's defaults, as the maintainer decided.

## How it is checked

| What | Where | Runs |
|---|---|---|
| The workflow keeps the decisions: no `pull_request_target`; each job that builds a site, daily's and the release's, without a secret and with `contents: read` alone; every job that deploys or sees a secret one of the two deploys, in its environment, checking out nothing and verifying the attested site; the token in no other workflow; the header file's CSP with `frame-ancestors 'none'` and `script-src 'self' 'wasm-unsafe-eval'`, `nosniff` and HSTS. A secret, or an environment, in no other workflow (the website's own aside). And any change to `web.yml` or `release.yml`, but for an action's newer commit, fails until it is reviewed and its fingerprint put in the test. Each rule shown to fire | `crates/xtask/tests/web_hosting.rs` | CI: the **Rust** job, or the **Security case** job |
| The header file in detail: nothing off the origin but the web link, no inline or `eval`'d script, Cloudflare's limits, each file a browser reads as text typed with its charset; the site staged only from a build that names itself as asked and whose every file is typed; the deployed site and its host checked | `deploy/web/site.mjs`, `deploy/web/site.test.mjs` | The **Web application** workflow's build, each night and on a pull request; the **Release** workflow's, for a release |
| The page under those headers: opening a case, the worker's WebAssembly, an export and the web link, with no CSP violation, in Chromium, Firefox and WebKit | `ui/e2e/csp.spec.ts`, on a second preview server with `AF_PREVIEW_HEADERS=1` | CI: the **Interface** job |
| ZAP's baseline against the production build with those headers | [the nightly run](../testing/nightly.md) | each night, on GitHub |
| The deployed site serves the commit, with every header, and a file of each type, with every file the application cannot start without (its WebAssembly and its worker's script), with its `Content-Type`; then the host: TLS 1.2 and 1.3 alone, a trusted certificate, plain HTTP redirected, `TRACE` refused, no listing ([the host](#the-host)) | `site.mjs live`, the deploy's last step | each deploy |

Before this was committed, the production build was served locally by
`wrangler dev` from the staged site, on `127.0.0.1`, and opened in
Chromium, Firefox and WebKit: the example opened, an SVG was exported and
Agents (MCP) dialled the web link, with no CSP violation reported.

## What the maintainer does once

None of this can be done from the repository. Nothing deploys until it is
done; the workflow's dry runs need none of it.

### In Cloudflare

1. **The zone.** `assurance-forge.com` is an active zone of the account,
   and neither `daily` nor `app` has a DNS record yet (a custom domain is
   refused on a name with a CNAME).
2. **The two Workers.** A token that may only edit a Worker cannot create
   one, so create each once in the dashboard (**Workers & Pages** ›
   **Create** › start from Hello World), named exactly
   `assurance-forge-daily` and `assurance-forge-app`. The first deploy
   replaces what they serve.
3. **The custom domains.** In each Worker's **Settings** › **Domains &
   Routes** › **Add** › **Custom Domain**: `daily.assurance-forge.com` on
   `assurance-forge-daily`, `app.assurance-forge.com` on
   `assurance-forge-app`. Cloudflare makes the DNS records and the
   certificates. The configuration has no routes, so a deploy leaves the
   domains as they are and the token needs no right on the zone. Turn off
   the `workers.dev` address and preview URLs there too; each deploy turns
   them off again.
4. **Two API tokens, the narrowest Cloudflare allows**, one for each Worker
   (an account-owned token, under **Manage Account** › **Account API
   Tokens**, is not tied to a person):
   - permission: **Workers**, role **Editor**, scoped to the one Worker
     (`assurance-forge-daily` for the daily token, `assurance-forge-app`
     for the production token). Where the token page offers only the older
     permission groups, **Account** › **Workers Scripts** › **Edit**, for
     this account only;
   - nothing on a zone, DNS, the account's settings or members;
   - no expiry: decided by the maintainer on 12 December 2026, so that the
     deploys never stop on a forgotten renewal. An expiry is ASVS 5.0's
     V13.3.4, a Level 3 requirement; Level 2, this project's target, asks
     only that the lifetime be written down (V11.1.1), which this is. A
     token is made again, and the old one revoked in Cloudflare, when it may
     have leaked: shown in a log, or held by someone who no longer has
     admin rights to the repository or the Cloudflare account.

   Each token is scoped to its one Worker (as set up on 12 December 2026),
   so the daily token cannot deploy the released site; neither token can
   change DNS or the account.
5. **The account id**, from the account's overview page, for the secrets
   below.
6. **TLS 1.2 at least.** In the zone `assurance-forge.com`: **SSL/TLS** ›
   **Edge Certificates** › **Minimum TLS Version** › **TLS 1.2**. It is the
   zone's, so it holds for every host of `assurance-forge.com`, not only
   `daily.` and `app.`. Set on 13 December 2026; before, the zone
   accepted TLS 1.0 and 1.1. Unset, each deploy's run shows a warning
   ([the host](#the-host)).
7. **HSTS for the whole zone** (enabled by the maintainer on 13 December
   2026): **SSL/TLS** › **Edge Certificates** › **HTTP Strict Transport
   Security (HSTS)** › **Enable HSTS**, with **Max Age Header** 12 months
   (the most offered), **Apply HSTS policy to subdomains
   (includeSubDomains)** on, and **Preload** off unless that is decided
   apart. It protects the website at the apex, which sends
   `max-age=31536000; includeSubDomains` since. It does not reach the
   Workers' responses, whose HSTS is the header file's, nor Cloudflare's
   own `405` to `TRACE`, accepted without it (AS6): seen on 13 December
   2026, `app.`'s placeholder and that `405` sent none.

### In GitHub

In **Settings** › **Environments**:

1. **`daily`**: **Deployment branches and tags** › **Selected branches and
   tags** › add the branch rule `main`. No required reviewer, so the night's
   deploy runs unattended (add one to approve each daily deploy by hand).
   **Environment secrets**: `CLOUDFLARE_API_TOKEN` (the daily token) and
   `CLOUDFLARE_ACCOUNT_ID`.
2. **`production`**: **Required reviewers**: the maintainer. **Deployment
   branches and tags** › **Selected branches and tags** › add the tag rule
   `[0-9]*.[0-9]*.[0-9]*`. Leave **Allow administrators to bypass configured
   protection rules** off. **Environment secrets**: `CLOUDFLARE_API_TOKEN`
   (the production token) and `CLOUDFLARE_ACCOUNT_ID`.

Keep the two secrets out of the repository's own secrets, which every job
could read.

### The first deploys

- **daily**: **Actions** › **Web application** › **Run workflow** on
  `main`. When it is done, `https://daily.assurance-forge.com/version.json`
  names `main`'s commit.
- **production**: the next published release, approved when the run asks.

Then the website links to both (#562 stays open until they are live).
