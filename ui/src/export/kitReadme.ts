// The website kit's README.txt (X5 of docs/roadmap/diagram-export.md, DX18 a):
// what each file is, the element's attributes, and the snippet that puts the
// diagram on a page for each documentation system, in the interface's
// language. The core fills {title}, {stem}, {data} (the data's file as a URL),
// {script} and {version}. The snippets are for a page one folder below the
// site's root with the kit in af/: no path starts at the site's root, which a
// site served under a prefix would miss. The user guide says the same
// (docs/user-guide/website-kit.md).

import type { KitUnopened } from '../core/Core';
import type { Language, MessageKey } from '../i18n/messages';

/**
 * The command that serves the folder it is run in, for a look at the kit: to this computer alone, since
 * the kit holds the case's text and Python's server otherwise answers the whole network.
 */
export const SERVE = 'python -m http.server --bind 127.0.0.1';
/** Where that command serves the folder: its `index.html`. */
const SERVED = 'http://127.0.0.1:8000/';

type T = (key: MessageKey, values?: Record<string, string>) => string;

/** The export that opens from disk by itself, by its path in the menu. */
export const interactiveMenu = (t: T) => `${t('file')} ▸ ${t('exportMenu')} ▸ ${t('exportPageMenu')}`;

/**
 * What the kit's `index.html` says in the diagram's place where the viewer cannot run, as on a page opened
 * from disk (#1226): what it needs, the README's command, and the export that opens by itself.
 */
export function kitUnopened(t: T): KitUnopened {
  return {
    why: t('exportKitUnopenedWhy'),
    serve: t('exportKitUnopenedServe'),
    command: SERVE,
    open: t('exportKitUnopenedOpen', { address: SERVED }),
    instead: t('exportKitUnopenedInstead', { menu: interactiveMenu(t) }),
  };
}

/** The element alone, as the README's list of attributes shows it. */
const ELEMENT = '<af-diagram src="../af/{data}"></af-diagram>';

/**
 * A piece of a system's snippet: its code, line by line, or null for a step
 * the words say alone. Where each piece goes is in the words of each
 * language (`Words.steps`), one entry for each piece.
 */
export type SnippetPart = readonly string[] | null;

export type KitSystem = 'plain' | 'mkdocs' | 'docusaurus' | 'sphinx' | 'hugo' | 'antora' | 'jekyll';

/**
 * Each system's snippet, the same in every language: code, not words. The
 * user guide shows the same code (a test checks it), and the Website kit
 * workflow builds a site with each, served under a prefix, and opens it
 * (ui/kit-sites/sites.mjs, issue #791).
 */
export const SNIPPETS: Record<KitSystem, readonly SnippetPart[]> = {
  plain: [['<script type="module" src="../af/{script}"></script>', '<af-diagram id="case" src="../af/{data}"></af-diagram>']],
  mkdocs: [['extra_javascript:', '  - path: af/{script}', '    type: module'], ['<af-diagram src="../../af/{data}"></af-diagram>']],
  docusaurus: [
    ["const baseUrl = '/';", '', 'export default {', '  baseUrl,', "  scripts: [{src: baseUrl + 'af/{script}', type: 'module'}],", '  // the rest of the configuration', '};'],
    ["import useBaseUrl from '@docusaurus/useBaseUrl';", '', "<af-diagram src={useBaseUrl('/af/{data}')}></af-diagram>"],
  ],
  sphinx: [
    ['html_static_path = ["_static"]', 'html_js_files = [("af/{script}", {"type": "module"})]'],
    ['.. raw:: html', '', '   <af-diagram src="../_static/af/{data}"></af-diagram>'],
  ],
  hugo: [null, ['{{< af-diagram src="af/{data}" >}}']],
  antora: [
    ['ui:', '  supplemental_files: ./supplemental-ui'],
    null,
    ['<script type="module" src="{{{uiRootPath}}}/af/{script}"></script>'],
    ['++++', '<af-diagram src="_attachments/{data}"></af-diagram>', '++++'],
  ],
  jekyll: [['<script type="module" src="{{ \'/af/{script}\' | relative_url }}"></script>'], ['<af-diagram src="{{ \'/af/{data}\' | relative_url }}"></af-diagram>']],
};

/** A system's snippet as README.txt shows it, each piece under the words that say where it goes. */
function shown(parts: readonly SnippetPart[], steps: readonly string[]): string[] {
  if (steps.length !== parts.length) throw new Error(`${steps.length} steps for ${parts.length} pieces of a snippet`);
  return parts.flatMap((code, n) => {
    const where = steps[n];
    if (code === null) return [`  ${where}`];
    const indent = where === '' ? '  ' : '    ';
    return [...(where === '' ? [] : [`  ${where}:`]), ...code.map((line) => (line ? `${indent}${line}` : ''))];
  });
}

interface Words {
  heading: string;
  made: string;
  files: string;
  fileScript: string;
  fileStyle: string;
  fileData: string;
  fileFonts: string;
  fileLicence: string;
  filePicture: string;
  fileIndex: string;
  fileShortcode: string;
  where: string;
  policy: string;
  preview: string;
  fromDisk: string;
  attributes: string;
  src: string;
  view: string;
  show: string;
  highlight: string;
  selected: string;
  outline: string;
  theme: string;
  lang: string;
  id: string;
  event: string;
  colours: string;
  parts: string;
  systems: string;
  plain: string;
  hugo: string;
  /** Where each piece of each system's snippet goes, one entry for each piece of SNIPPETS; empty for code alone. */
  steps: Record<KitSystem, readonly string[]>;
}

const en: Words = {
  heading: '{title}: an interactive diagram for a website',
  made: 'Made by Assurance Forge {version}. Data format af-diagram, version 1.',
  files: 'Files',
  fileScript: 'the viewer, which defines the <af-diagram> element',
  fileStyle: 'its style, which it loads itself',
  fileData: "the diagram's data",
  fileFonts: 'the fonts, subsets of IBM Plex, which the viewer loads',
  fileLicence: "the fonts' licence",
  filePicture: 'the diagram as a picture, for where scripts do not run',
  fileIndex: 'a preview, to open from a web server',
  fileShortcode: "Hugo's shortcode",
  where:
    "Put every file in one folder of the site; below it is af/, and the page is one folder below the site's root. A path starts at the page, never at the site's root, so a site served under a prefix works. Several diagrams share one af-diagram-1.js.",
  policy: "A Content-Security-Policy needs to allow only script-src 'self', connect-src 'self' and font-src 'self'. Nothing else is loaded, and no style is inline.",
  preview: `To preview, run this command in this folder, then open ${SERVED} in the browser. It needs Python; on macOS and Linux, write python3 for python. Any other web server does too.`,
  fromDisk: 'A page opened from disk cannot show the diagram. For a diagram in one file, to open with a double-click or send to someone, use Interactive Diagram… in Assurance Forge.',
  attributes: 'The element',
  src: 'the data, relative to the page',
  view: "a module to show first, by its identifier or SACM id",
  show: 'only these elements, by identifier, at their places in the whole diagram',
  highlight: 'elements to mark, by identifier',
  selected: 'the element selected; set by the reader too',
  outline: 'where the Argument Navigator is: beside (the default), below or none',
  theme: "auto (the reader's), light or dark",
  lang: 'the language of the viewer\'s words: en or ja',
  id: 'names the diagram in links, case if not set: page.html#case.G1. Give each diagram of a page its own.',
  event: 'af-select is sent when the reader selects an element; its detail holds id, identifier, name, kind, selected and view, and sacm when the data has it.',
  colours: 'Colours are custom properties set on the element: --af-ground, --af-fill, --af-line, --af-text, --af-secondary, --af-module and --af-highlight. Its height is the page\'s to set (70vh unless set).',
  parts: 'Parts: toolbar, diagram, details, outline and glossary (af-diagram::part(toolbar)).',
  systems: 'On a documentation site',
  plain: 'Any HTML page',
  hugo: 'Hugo (raw HTML is dropped, so use the shortcode; relURL adds the site\'s path)',
  steps: {
    plain: [''],
    mkdocs: ['mkdocs.yml', 'docs/guide/case.md (served at guide/case/)'],
    docusaurus: ["the kit in static/af/; in docusaurus.config.js, with the site's own baseUrl", 'a page (.mdx)'],
    sphinx: ['the kit in _static/af/; conf.py', 'guide/case.rst'],
    hugo: ["layouts/shortcodes/af-diagram.html: copy the kit's; the rest of the kit in static/af/", 'a page'],
    antora: [
      'the playbook',
      "supplemental-ui/af/: the kit's {script}, af-diagram-1.css, .woff2 files and OFL.txt",
      'supplemental-ui/partials/head-meta.hbs',
      "the data in the module's attachments/; a page in its pages/",
    ],
    jekyll: ['a layout', 'a page'],
  },
};

const ja: Words = {
  heading: '{title}：ウェブサイト用のインタラクティブなダイアグラム',
  made: 'Assurance Forge {version} で作成。データ形式 af-diagram、バージョン 1。',
  files: 'ファイル',
  fileScript: 'ビューアー。<af-diagram> 要素を定義します',
  fileStyle: 'ビューアーのスタイル。ビューアーが読み込みます',
  fileData: 'ダイアグラムのデータ',
  fileFonts: 'フォント（IBM Plex のサブセット）。ビューアーが読み込みます',
  fileLicence: 'フォントのライセンス',
  filePicture: 'スクリプトが動かない場所のための、ダイアグラムの画像',
  fileIndex: 'プレビュー。ウェブサーバーから開きます',
  fileShortcode: 'Hugo のショートコード',
  where:
    'すべてのファイルをサイトの一つのフォルダーに置きます。以下では af/ に置き、ページはサイトのルートから一つ下のフォルダーにあるものとします。パスはページから始め、サイトのルートからは始めないので、プレフィックスの下で公開されるサイトでも動きます。複数のダイアグラムで af-diagram-1.js を共有できます。',
  policy: "Content-Security-Policy で許可が必要なのは script-src 'self'、connect-src 'self'、font-src 'self' だけです。ほかには何も読み込まず、インラインのスタイルもありません。",
  preview: `プレビューするには、このフォルダーで次のコマンドを実行し、ブラウザーで ${SERVED} を開きます。Python が必要です。macOS と Linux では python の代わりに python3 と入力します。ほかのウェブサーバーでもかまいません。`,
  fromDisk: 'ディスクから開いたページはダイアグラムを表示できません。ダブルクリックで開けて人に送れる 1 つのファイルには、Assurance Forge の「インタラクティブなダイアグラム…」を使います。',
  attributes: '要素',
  src: 'データ。ページからの相対パス',
  view: '最初に表示するモジュール。識別子または SACM ID',
  show: '表示する要素だけを識別子で。ダイアグラム全体での位置に描きます',
  highlight: '目立たせる要素。識別子',
  selected: '選択された要素。読み手の選択でも変わります',
  outline: '論証ナビゲーターの位置：beside（既定）、below、none',
  theme: 'auto（読み手の設定）、light、dark',
  lang: 'ビューアーの言葉の言語：en または ja',
  id: 'リンクでダイアグラムを指す名前。指定がなければ case：page.html#case.G1。ページの各ダイアグラムに別の名前を付けます。',
  event: '読み手が要素を選択すると af-select が送られます。detail には id、identifier、name、kind、selected、view があり、データにあれば sacm もあります。',
  colours: '色は要素に設定するカスタムプロパティです：--af-ground、--af-fill、--af-line、--af-text、--af-secondary、--af-module、--af-highlight。高さはページが決めます（指定がなければ 70vh）。',
  parts: 'パーツ：toolbar、diagram、details、outline、glossary（af-diagram::part(toolbar)）。',
  systems: 'ドキュメントサイトでは',
  plain: '任意の HTML ページ',
  hugo: 'Hugo（生の HTML は削除されるのでショートコードを使います。relURL がサイトのパスを付けます）',
  steps: {
    plain: [''],
    mkdocs: ['mkdocs.yml', 'docs/guide/case.md（guide/case/ で公開）'],
    docusaurus: ['キットは static/af/ に。docusaurus.config.js で、サイトの baseUrl を使って', 'ページ（.mdx）'],
    sphinx: ['キットは _static/af/ に。conf.py', 'guide/case.rst'],
    hugo: ['layouts/shortcodes/af-diagram.html：キットのものをコピー。キットの残りは static/af/ に', 'ページ'],
    antora: [
      'プレイブック',
      'supplemental-ui/af/：キットの {script}、af-diagram-1.css、.woff2 ファイル、OFL.txt',
      'supplemental-ui/partials/head-meta.hbs',
      'データはモジュールの attachments/ に。ページはその pages/ に',
    ],
    jekyll: ['レイアウト', 'ページ'],
  },
};

/** README.txt in `language`, its names left for the core to fill. */
export function kitReadme(language: Language): string {
  const w = language === 'ja' ? ja : en;
  const lines = [
    // The case's title is filled in by the core, so the rule under it is the line's whole width.
    w.heading,
    '='.repeat(72),
    '',
    w.made,
    '',
    w.files,
    '-'.repeat([...w.files].length),
    ...(
      [
        ['{script}', w.fileScript],
        ['af-diagram-1.css', w.fileStyle],
        ['{stem}.diagram.json', w.fileData],
        ['{stem}.*.woff2', w.fileFonts],
        ['OFL.txt', w.fileLicence],
        ['{stem}.svg', w.filePicture],
        ['index.html', w.fileIndex],
        ['layouts/shortcodes/af-diagram.html', w.fileShortcode],
      ] as const
    ).flatMap(([name, said]) => [`  ${name}`, `      ${said}`]),
    '',
    w.where,
    '',
    w.policy,
    '',
    w.preview,
    '',
    `  ${SERVE}`,
    '',
    w.fromDisk,
    '',
    w.attributes,
    '-'.repeat([...w.attributes].length),
    `  ${ELEMENT}`,
    '',
    `  src        ${w.src}`,
    `  id         ${w.id}`,
    `  view       ${w.view}`,
    `  show       ${w.show}`,
    `  highlight  ${w.highlight}`,
    `  selected   ${w.selected}`,
    `  outline    ${w.outline}`,
    `  theme      ${w.theme}`,
    `  lang       ${w.lang}`,
    '',
    w.event,
    w.colours,
    w.parts,
    '',
    w.systems,
    '-'.repeat([...w.systems].length),
    '',
    w.plain,
    ...shown(SNIPPETS.plain, w.steps.plain),
    '',
    'MkDocs (Material)',
    ...shown(SNIPPETS.mkdocs, w.steps.mkdocs),
    '',
    'Docusaurus',
    ...shown(SNIPPETS.docusaurus, w.steps.docusaurus),
    '',
    'Sphinx, Read the Docs',
    ...shown(SNIPPETS.sphinx, w.steps.sphinx),
    '',
    w.hugo,
    ...shown(SNIPPETS.hugo, w.steps.hugo),
    '',
    'Antora',
    ...shown(SNIPPETS.antora, w.steps.antora),
    '',
    'GitHub Pages (Jekyll)',
    ...shown(SNIPPETS.jekyll, w.steps.jekyll),
    '',
  ];
  return lines.join('\n');
}
