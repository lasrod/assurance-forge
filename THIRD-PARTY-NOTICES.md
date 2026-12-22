# Third-party notices

Assurance Forge includes the following material from others, in the
application and its source.

## DATUM

The interface is built with DATUM, Assurance Forge's design system: its
styles, components, charts, tokens and fonts set-up, installed from npm as
`@assurance-forge/datum-*` at the version `ui/package.json` pins, and
compiled into the interface.

- Copyright: © 2026 Jesper Brännström
- Licence: [DATUM Licence 1.0 (Assurance Forge only)](https://github.com/lasrod/datum-ui/blob/master/LICENSE). It allows
  use, copying, modification and redistribution as part of Assurance Forge or
  a modified version of it, and nothing else.
- Source: <https://github.com/lasrod/datum-ui>

`@assurance-forge/datum-fonts` carries IBM Plex Sans, IBM Plex Sans JP and
IBM Plex Mono, © IBM Corp., under the SIL Open Font License 1.1.

## Safety Case Core Guidelines (SCCG)

The guideline catalogue, SCCG 0.12.2 (`dist/sccg.full.json`), is built into
the application from the submodule `external/safety-case-core-guidelines`, at
its tag `0.12.2`, unchanged.

- Title: Safety Case Core Guidelines
- Copyright: © 2026 Jesper Brännström
- Licence: [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/)
- Source: <https://github.com/lasrod/safety-case-core-guidelines>

The application shows the catalogue's text as published, and its own words
about it are its own.

## IBM Plex (in exported diagrams)

File ▸ Export ▸ Diagram as SVG… puts subsets of the faces the diagram is
measured with, IBM Plex Sans, IBM Plex Sans JP and IBM Plex Mono, in the file
it writes: only the characters drawn, renamed "AF Export Sans", "AF Export
Sans JP" and "AF Export Mono", since "Plex" is a Reserved Font Name. The
faces come from DATUM at run time; the licence each exported file carries is
`crates/af-export/fonts/OFL.txt`.

The website's files in `docs/af/` (the example cases' website kits) hold
such subsets too. The command that makes them, `ui/website/files.mjs`, takes
the faces from IBM's own npm packages (`@ibm/plex-sans` 1.1.0,
`@ibm/plex-sans-jp` 3.0.0, `@ibm/plex-mono` 1.1.0), each checked by its npm
integrity and each face by its SHA-256 (`ui/website/plex.json`); `OFL.txt`
beside them is their licence.

The tests' faces, `testdata/fonts/`, are in the source only: IBM Plex Sans and
Mono unchanged, and subsets of IBM Plex Sans JP renamed "AF Test Sans JP",
each with its licence beside it.

- Copyright: © 2017 IBM Corp. with Reserved Font Name "Plex"
- Licence: [SIL Open Font License 1.1](https://openfontlicense.org)
- Source: <https://github.com/IBM/plex>

## Brotli

The fonts in an exported diagram are compressed as WOFF2 with the `brotli`
crate, compiled into the desktop application and, in the web application,
into the export module it loads on the first export.

- Copyright: © 2016 Dropbox, Inc.; © 2009, 2010, 2013-2016 the Brotli Authors
- Licence: BSD-3-Clause AND MIT (`LICENSE.BSD-3-Clause` and `LICENSE.MIT` in
  the crate)
- Source: <https://github.com/dropbox/rust-brotli>

## MCP Bundle schema

The schema the Claude Desktop bundle's manifest is checked against,
`distribution/mcpb/mcpb-manifest-v0.3.schema.json`, is copied unchanged from
the MCP Bundle repository. It is in the source only, not in the application
or the bundle.

- Copyright: the MCP Bundle contributors
- Licence: Apache-2.0, or MIT for contributions not yet relicensed, as the
  repository's `LICENSE` says while the MCP project moves from MIT to
  Apache-2.0 (its npm package, `@anthropic-ai/mcpb` 2.1.2, says MIT)
- Source: <https://github.com/modelcontextprotocol/mcpb>, `schemas/` at
  `main` on 7 December 2026
