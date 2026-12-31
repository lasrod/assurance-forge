import js from '@eslint/js';
import globals from 'globals';
import reactHooks from 'eslint-plugin-react-hooks';
import tseslint from 'typescript-eslint';
import { boundaries } from './eslint/boundaries.js';

// The interface renders no HTML from data and runs no code made from text
// (owasp.md V1, threat model PG1, GP15, #902): a case's text is drawn on a
// canvas or put in by React as text. In the browser, which has no CSP yet
// (SD16), these rules are the line that holds it. An exception is named in
// place, with an `eslint-disable-next-line` and its reason.
const htmlSinks = ['innerHTML', 'outerHTML', 'insertAdjacentHTML', 'createContextualFragment', 'setHTMLUnsafe', 'parseHTMLUnsafe', 'srcdoc'];
const noHtmlOrEval = {
  'no-eval': 'error',
  // A string given to setTimeout or setInterval, or execScript, is code.
  'no-implied-eval': 'error',
  'no-new-func': 'error',
  'no-restricted-properties': [
    'error',
    ...htmlSinks.map((property) => ({ property, message: `${property} renders HTML from text: build the elements, or let React put the text in (GP15).` })),
  ],
  'no-restricted-syntax': [
    'error',
    {
      selector: "JSXAttribute[name.name='dangerouslySetInnerHTML']",
      message: 'dangerouslySetInnerHTML renders HTML from text: let React put the text in (GP15).',
    },
    {
      selector: "JSXAttribute[name.name='srcDoc']",
      message: 'srcDoc renders HTML from text (GP15).',
    },
    {
      selector: "MemberExpression[object.name='document'][property.name=/^write(ln)?$/], MemberExpression[object.property.name='document'][property.name=/^write(ln)?$/]",
      message: 'document.write renders HTML from text (GP15).',
    },
  ],
};

export default tseslint.config(
  { ignores: ['dist', 'dist-e2e', 'src/wasm', 'src/wasm-export', 'test-results', 'playwright-report', '.vite', 'coverage'] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    files: ['**/*.{ts,tsx}'],
    languageOptions: { ecmaVersion: 2022, globals: globals.browser },
    plugins: { 'react-hooks': reactHooks },
    // The two rules of hooks. The plugin's recommended set has, since its
    // version 6, the React Compiler's rules too: they ask for changes in
    // some 300 places and are turned on one at a time (#1932).
    rules: { 'react-hooks/rules-of-hooks': 'error', 'react-hooks/exhaustive-deps': 'warn' },
  },
  {
    files: ['src/**/*.{ts,tsx}'],
    rules: noHtmlOrEval,
  },
  // What each folder may import, and what reaches outside the page (#1493).
  {
    files: ['src/**/*.{ts,tsx}'],
    ignores: ['src/**/*.test.{ts,tsx}', 'src/vitest.setup.ts'],
    plugins: { af: { rules: { boundaries } } },
    rules: { 'af/boundaries': 'error' },
  },
  // Japanese joins a list with 「、」 (#1239).
  {
    files: ['src/**/*.{ts,tsx}'],
    ignores: ['src/**/*.test.{ts,tsx}'],
    rules: {
      'no-restricted-syntax': [
        ...noHtmlOrEval['no-restricted-syntax'],
        {
          selector: "CallExpression[callee.property.name='join'][arguments.0.value=', ']",
          message: "A list a person reads is joined with t('listSeparator'), 「、」 in Japanese; codes in a field of their own with codeList (codeList.ts) (#1239).",
        },
        {
          selector: "JSXExpressionContainer > LogicalExpression > Literal[value=', '], JSXExpressionContainer > Literal[value=', ']",
          message: "Items a person reads are separated by t('listSeparator'), 「、」 in Japanese; codes keep the comma (codeList.ts) (#1239).",
        },
      ],
    },
  },
  // A wait a browser test sets itself is lengthened as the run's own waits
  // are, by the nightly run's AF_E2E_EXPECT_TIMEOUT and AF_E2E_TEST_TIMEOUT
  // (e2e/waits.ts, #1207): written wait(…) or testTime(…), or exactly(…)
  // where the time is a bound the test asserts. The captures are left out:
  // their config does not read those, and what they time is measured, not
  // waited for.
  {
    files: ['e2e/*.spec.ts'],
    rules: {
      'no-restricted-syntax': [
        'error',
        {
          selector:
            "Property:matches([key.name='timeout'], [key.value='timeout']):not([value.callee.name=/^(wait|testTime|exactly)$/])",
          message: 'A wait set in a test is written wait(…), or exactly(…) for a bound it asserts (e2e/waits.ts), so the nightly run lengthens it with its own waits (#1207).',
        },
        {
          selector: "CallExpression[callee.object.name='test'][callee.property.name='setTimeout']:not([arguments.0.callee.name='testTime'])",
          message: "A test's own time is written testTime(…) (e2e/waits.ts), so the nightly run lengthens it with its own (#1207).",
        },
        {
          selector: "CallExpression[callee.property.name=/^setDefault(Navigation)?Timeout$/]:not([arguments.0.callee.name='wait'])",
          message: 'A default wait set in a test is written wait(…) (e2e/waits.ts), so the nightly run lengthens it with its own waits (#1207).',
        },
      ],
    },
  },
);
