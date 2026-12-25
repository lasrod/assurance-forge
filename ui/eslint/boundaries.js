// The interface's boundaries (#1493), as the rule `af/boundaries`. The crates'
// are in docs/architecture/boundaries.toml, and docs/architecture/boundaries.md
// explains both. A change to the lists here is a change of the architecture:
// say why in the pull request.
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const src = fileURLToPath(new URL('../src', import.meta.url));

/** Each package the interface uses, and where: a file, or a folder ending in '/'. '' is anywhere. */
export const packages = {
  react: [''],
  'react-dom': [''],
  '@assurance-forge/': ['design/'],
  'lucide-react': ['design/'],
  '@tauri-apps/': ['core/tauriCore.ts', 'connect/main.tsx'],
};

/** What each folder under the features may import, beside itself. */
export const foundations = {
  core: [],
  fonts: [],
  design: ['i18n'],
  i18n: ['core', 'shared'],
  shared: ['core', 'design', 'i18n'],
  canvas: ['core', 'design', 'i18n', 'shared'],
  // The interactive diagram is a program of its own, without DATUM or the core.
  viewer: ['canvas/outset', 'canvas/wheel', 'i18n/problems'],
};

/** The core compiled to WebAssembly: a folder, and the only one that may load it. */
export const compiled = { wasm: 'core', 'wasm-export': 'core' };

/** The two implementations of the core's interface, chosen between when the application starts. */
export const adapters = { modules: ['core/tauriCore', 'core/wasmCore', 'core/wasm.worker'], from: ['core/', 'application.tsx'] };

/** The workspace, and the open document it holds: nothing takes code from them, though it may name their types. */
export const workspace = { modules: ['App', 'application', 'main', 'document/'], from: ['App.tsx', 'application.tsx', 'main.tsx', 'document/'] };

/** The views of the centre, each a folder, and the list of them: `App.tsx` is given the list and names no view. */
export const centreViews = { folders: ['overview'], list: 'views', from: ['main.tsx', 'views.test.ts'] };

/** What reaches outside the page, and the files that may. `core/` may use them all. */
export const platform = {
  names: ['EventSource', 'RTCPeerConnection', 'SharedWorker', 'WebSocket', 'WebTransport', 'Worker', 'XMLHttpRequest', 'caches', 'fetch', 'indexedDB', 'sendBeacon', 'showDirectoryPicker', 'showOpenFilePicker', 'showSaveFilePicker'],
  from: ['core/'],
};

/** What the interface imports from outside src/. */
export const outside = ['../../crates/af-api/bindings/'];

/** Each departure from the lists above: `file` imports or uses `names`, and why. */
export const exceptions = [
  { file: 'App.tsx', names: 'core/tauriCore', why: 'asks inDesktop, not the adapter' },
  { file: 'application.tsx', names: 'fetch', why: 'reads the measured faces of its own build' },
  { file: 'document/useDocument.ts', names: 'fetch', why: 'reads the example and the samples of its own build' },
  { file: 'shell/AboutDialog.tsx', names: 'fetch', why: 'reads licences.json of its own build' },
  { file: 'shell/whatsNew.ts', names: 'fetch', why: 'reads changelog.json of its own build' },
  { file: 'viewer/element.ts', names: 'fetch', why: "reads the diagram and the style beside it, on the reader's website" },
  { file: 'document/useDocument.ts', names: '../../testdata/sacm/assurance-forge-braking-example.sacm.xmi', why: 'the example a build carries' },
];

const isIn = (file, places) => places.some((place) => (place === '' || place.endsWith('/') ? file.startsWith(place) : file === place));

/** Why `file` may not import `from`, both under src/ ('' where it may); `from` without its extension. */
function refusal(file, from, onlyTypes) {
  const [folder] = file.split('/');
  const [other] = from.split('/');
  if (Object.hasOwn(compiled, other)) {
    return compiled[other] === folder ? '' : `the compiled core is loaded by ${compiled[other]}/ alone: ask the core through Core.ts`;
  }
  if (onlyTypes) return '';
  if (adapters.modules.includes(from) && !isIn(file, adapters.from)) {
    return 'an adapter of one shell: ask the core through Core.ts, which both implement';
  }
  if (isIn(from, workspace.modules) && !isIn(file, workspace.from)) {
    return 'the workspace is above every feature: take what is needed as a property, or move it below both';
  }
  if (file === 'App.tsx' && centreViews.folders.includes(other)) {
    return 'a view of the centre is given to App in the list, views.ts: ask it through shared/centreView.ts';
  }
  if (from === centreViews.list && !centreViews.from.includes(file)) {
    return 'the list of views is given to the application by main.tsx alone';
  }
  const may = foundations[folder];
  if (may && other !== folder && from !== 'testHook' && !may.some((place) => from === place || from.startsWith(`${place}/`))) {
    return `${folder}/ stands under the features and imports ${may.length > 0 ? may.join(', ') : 'no other folder'}: move what both need below them`;
  }
  return '';
}

export const boundaries = {
  meta: {
    type: 'problem',
    docs: { description: 'The interface keeps its boundaries (docs/architecture/boundaries.md)' },
    messages: {
      import: '{{file}} may not import {{from}}: {{why}} (ui/eslint/boundaries.js).',
      package: '{{file}} may not import the package {{from}}: {{why}} (ui/eslint/boundaries.js).',
      unread: '{{file}} imports a module whose name is not written out: write it, so it can be checked (ui/eslint/boundaries.js).',
      platform: '{{file}} may not use {{from}}: what is outside the page is reached through the core, ui/src/core/ (ui/eslint/boundaries.js).',
    },
    schema: [],
  },
  create(context) {
    const file = relative(src, context.filename).replaceAll('\\', '/');
    const excepted = (names) => exceptions.some((exception) => exception.file === file && exception.names === names);

    function imported(node, text, onlyTypes) {
      if (typeof text !== 'string') return;
      // Made by the build (vite.config.ts), typed in design/virtual.d.ts.
      if (text.startsWith('virtual:')) return;
      if (!text.startsWith('.')) {
        const name = Object.keys(packages).find((name) => (name.endsWith('/') ? text.startsWith(name) : text === name || text.startsWith(`${name}/`)));
        const why = name === undefined ? 'it is not one the interface uses' : isIn(file, packages[name]) ? '' : `only ${packages[name].join(', ')} may`;
        if (why !== '') context.report({ node, messageId: 'package', data: { file, from: text, why } });
        return;
      }
      const from = relative(src, resolve(dirname(context.filename), text)).replaceAll('\\', '/').replace(/\?.*$/, '').replace(/\.(ts|tsx|js|mjs)$/, '');
      if (excepted(from)) return;
      const why = from.startsWith('..')
        ? outside.some((place) => from.startsWith(place)) ? '' : `outside src/, only ${outside.join(', ')} is imported`
        : refusal(file, from, onlyTypes);
      if (why !== '') context.report({ node, messageId: 'import', data: { file, from, why } });
    }

    function used(node, name) {
      if (!platform.names.includes(name) || isIn(file, platform.from) || excepted(name)) return;
      context.report({ node, messageId: 'platform', data: { file, from: name } });
    }

    // The text of a string, or of a template with nothing filled in.
    const textOf = (node) => (node?.type === 'TemplateLiteral' && node.expressions.length === 0 ? node.quasis[0].value.cooked : node?.value);

    // `(window as any)`, `window!`
    function bare(node) {
      while (['TSAsExpression', 'TSNonNullExpression', 'TSSatisfiesExpression', 'TSTypeAssertion'].includes(node?.type)) node = node.expression;
      return node;
    }
    const isPage = (node) => bare(node)?.type === 'Identifier' && ['window', 'globalThis', 'self', 'navigator'].includes(bare(node).name);
    const keyOf = (node) => (node.computed ? textOf(node.property ?? node.key) : (node.property ?? node.key).name);

    return {
      // `import { type X }` keeps the import when it is compiled
      // (verbatimModuleSyntax): only `import type` leaves nothing.
      ImportDeclaration: (node) => imported(node, node.source.value, node.importKind === 'type'),
      ExportNamedDeclaration: (node) => node.source && imported(node, node.source.value, node.exportKind === 'type'),
      ExportAllDeclaration: (node) => imported(node, node.source.value, node.exportKind === 'type'),
      TSImportType: (node) => imported(node, textOf(node.source ?? node.argument?.literal), true),
      ImportExpression(node) {
        const text = textOf(node.source);
        if (typeof text === 'string') imported(node, text, false);
        else context.report({ node, messageId: 'unread', data: { file } });
      },
      // new URL('…', import.meta.url)
      NewExpression(node) {
        const [text, base] = node.arguments;
        if (node.callee.name !== 'URL' || base?.type !== 'MemberExpression' || base.object.type !== 'MetaProperty') return;
        if (/\.(ts|tsx|js|mjs|wasm)$/.test(textOf(text) ?? '')) imported(node, textOf(text), false);
      },
      // window.fetch, navigator.sendBeacon
      MemberExpression: (node) => isPage(node.object) && used(node, keyOf(node)),
      // const { fetch } = window
      VariableDeclarator(node) {
        if (node.id.type !== 'ObjectPattern' || !isPage(node.init)) return;
        for (const property of node.id.properties) if (property.type === 'Property') used(property, keyOf(property));
      },
      'Program:exit'(node) {
        // A name used as a type alone, `Worker` or `typeof fetch`, is no use of it.
        const isType = (reference) => reference.isTypeReference || reference.identifier.parent.type === 'TSTypeQuery';
        const references = [...context.sourceCode.getScope(node).through];
        // Globals ESLint knows of are resolved in the global scope itself.
        for (const variable of context.sourceCode.scopeManager.globalScope.variables) {
          if (variable.defs.length === 0) references.push(...variable.references);
        }
        for (const reference of new Set(references)) if (!isType(reference)) used(reference.identifier, reference.identifier.name);
      },
    };
  },
};
