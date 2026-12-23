// The startup splash's words and its one timer before the application's
// script arrives (#1110): a file of its own, as the CSP allows no inline
// script. index.html draws the splash; this gives it its words, in the
// browser's language as the application chooses it (`?lang=`, else the
// first language the browser asks for, if Japanese), and the theme
// `?theme=` asks for. If the application's script never arrives (a dropped
// connection, a deploy that swapped the files under the page), the splash
// would say "Loading" for good: after a while it says so and offers a
// reload; where the browser says the script could not be loaded, at once
// (#1382). src/shell/StartupSplash.tsx takes the splash's place once the script
// runs, and removes this one, so the timer then finds nothing to change.
// The words are the application's own (`startupLoading`, `startupStalled`,
// `startupReload`, `startupFailed`, `startupScript` and `startupNextCode` in src/i18n/messages.ts): StartupSplash.test.tsx
// holds them equal.
(function () {
  'use strict';
  /**
   * How long the page waits for the application's script before it offers
   * a reload: longer than the application's own 10 s without a byte
   * (src/core/startProgress.ts), as nothing here can tell bytes arriving, and the
   * script is the first of the start's downloads.
   */
  var STALLED_AFTER_MS = 15000;
  var WORDS = {
    en: { loading: 'Loading', stalled: 'No progress.', reload: 'Reload page', failed: 'Assurance Forge did not start', script: 'A part of the application could not be loaded.', next: 'Check your connection and reload the page. On a company network, give this code to your IT support.' },
    ja: { loading: '読み込み中', stalled: '進んでいません。', reload: 'ページを再読み込み', failed: 'Assurance Forge を起動できませんでした', script: 'アプリケーションの一部を読み込めませんでした。', next: '接続を確認し、ページを再読み込みしてください。会社のネットワークでは、このコードを IT 担当者に伝えてください。' },
  };
  var splash = document.getElementById('af-splash');
  if (!splash) return;
  var asked = null;
  var theme = null;
  try {
    var search = new URLSearchParams(location.search);
    asked = search.get('lang');
    theme = search.get('theme');
  } catch (error) {
    // No URLSearchParams: the browser's language, and the system's theme.
  }
  var first = (navigator.languages && navigator.languages[0]) || navigator.language || '';
  var language = asked === 'en' || asked === 'ja' ? asked : first.toLowerCase().indexOf('ja') === 0 ? 'ja' : 'en';
  var words = WORDS[language];
  splash.setAttribute('lang', language);
  if (theme === 'light' || theme === 'dark') splash.setAttribute('data-datum-theme', theme);
  var label = document.getElementById('af-splash-label');
  var detail = document.getElementById('af-splash-detail');
  var reload = document.getElementById('af-splash-reload');
  if (label) label.textContent = words.loading;
  if (reload) {
    reload.textContent = words.reload;
    reload.addEventListener('click', function () {
      location.reload();
    });
  }
  var failed = false;
  var said = document.getElementById('af-splash-said');
  setTimeout(function () {
    if (!splash.isConnected || failed) return;
    splash.setAttribute('data-stalled', '');
    if (detail) {
      detail.textContent = words.stalled;
      detail.hidden = false;
    }
    if (reload) reload.hidden = false;
    if (said) said.textContent = words.stalled;
  }, STALLED_AFTER_MS);
  // The application's script, or one it needs, not loaded: the browser says
  // so on the script's element, which no error's bubbling reaches. Only its
  // own: a script an extension or a proxy adds may fail while it loads well.
  window.addEventListener(
    'error',
    function (event) {
      var script = event.target;
      if (!splash.isConnected || failed || !script || script.nodeName !== 'SCRIPT') return;
      if (script.type !== 'module' || String(script.src).indexOf(location.origin + '/') !== 0) return;
      failed = true;
      splash.setAttribute('data-phase', 'failed');
      splash.removeAttribute('data-stalled');
      // As StartupSplash.tsx draws and says a failure of a script's.
      var failure = document.createElement('div');
      failure.className = 'af-splash-failure';
      failure.setAttribute('data-testid', 'startup-failure');
      [
        ['af-splash-failure-title', words.failed],
        ['af-splash-failure-detail', words.script],
        ['', words.next],
        ['af-splash-failure-code', 'AF-START-005'],
      ].forEach(function (line) {
        var p = document.createElement('p');
        if (line[0]) p.className = line[0];
        p.textContent = line[1];
        failure.appendChild(p);
      });
      var bar = splash.querySelector('.af-splash-progress');
      if (bar) bar.parentNode.replaceChild(failure, bar);
      if (said) {
        said.setAttribute('role', 'alert');
        said.textContent = [words.failed, words.script, words.next].join(' ');
      }
      if (reload) {
        reload.hidden = false;
        reload.focus();
      }
    },
    true,
  );
})();
