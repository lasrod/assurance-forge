// What `network-check.mjs --use` does with the application while the network
// log is written (#1679): the case it was started with is edited, saved and
// exported, as its user would, over WebView2's own debugging port on the
// loopback. The one window that is not the page's is the system's save dialog,
// which is found through UI Automation and answered with a window message, so
// that nothing depends on which window has the keyboard.

import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:net';
import { basename, join } from 'node:path';

/** An address kept for documentation (RFC 5737): nobody has it. */
export const NOBODY = '192.0.2.1';

const STATEMENT = 'Unintended braking is detected within 50 ms.';

/** A port of the loopback that is free now. */
export function freePort() {
  return new Promise((settle, fail) => {
    const server = createServer();
    server.on('error', fail);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => settle(port));
    });
  });
}

/** The page of the application whose webview listens on `port`, within a minute; `ended` says whether the application has. */
export async function pageAt(port, ended) {
  // The interface's own Playwright; no browser of its is needed.
  const { chromium } = await import(new URL('../../../ui/node_modules/@playwright/test/index.mjs', import.meta.url).href);
  let last;
  for (const until = Date.now() + 60_000; Date.now() < until && !ended(); ) {
    try {
      const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`, { timeout: 10_000 });
      const page = browser.contexts()[0]?.pages()[0];
      if (page) {
        page.setDefaultTimeout(30_000);
        return page;
      }
      await browser.close();
    } catch (error) {
      last = error;
    }
    await new Promise((done) => setTimeout(done, 500));
  }
  throw new Error(`the webview opened no debugging port: ${last?.message ?? 'it has no page'}`);
}

/** Edits the case `file`, saves it, and exports its diagram into `folder`. */
export async function use(page, { file, folder, pid }) {
  // On a small screen, as a CI runner's is, the navigator is no panel of its own.
  await page.setViewportSize({ width: 1440, height: 900 });
  const tree = page.getByRole('tree', { name: 'Argument Navigator' });
  await tree.getByRole('treeitem', { name: /\bG3$/ }).first().click();
  const statement = page.getByTestId('element-statement');
  await statement.fill(STATEMENT);
  await statement.blur();
  await page.getByTestId('modified').waitFor();
  console.log('network-check: the case is opened and edited');

  await page.keyboard.press('Control+s');
  await until(() => readFileSync(file, 'utf8').includes(STATEMENT), 'the case on disk does not hold the edit');
  console.log('network-check: the case is saved');

  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Diagram as SVG…' }).click();
  await page.getByTestId('export-svg-export').click();
  // The dialog starts beside the case, with the case's name.
  const picture = join(folder, `${basename(file).replace(/\.sacm\.xmi$/, '')}.svg`);
  if (existsSync(picture)) throw new Error('there is an exported diagram already');
  saveInDialog(pid);
  await until(() => existsSync(picture) && statSync(picture).size > 0, 'no diagram was exported').catch(async (error) => {
    const said = await page.getByTestId('status').textContent({ timeout: 2000 }).catch(() => 'nothing');
    throw new Error(`${error.message}; the application says: ${said}`);
  });
  if (!readFileSync(picture, 'utf8').includes('<svg')) throw new Error('what was exported is no SVG');
  console.log('network-check: the diagram is exported');
}

/**
 * The page asks for something outside the computer, its policy set aside for
 * it, which the webview's arguments refuse before any connection; and it
 * connects to a port opened here, which they do not. The check is to notice
 * both. It tries WebRTC too, with a server and a peer outside the computer and
 * a name on the local network: nothing of that is to be sent. Gives the port.
 */
export async function askOutside(page) {
  const session = await page.context().newCDPSession(page);
  await session.send('Page.setBypassCSP', { enabled: true });
  await page.reload();
  let connected = 0;
  const server = createServer((socket) => {
    connected += 1;
    socket.on('error', () => undefined);
    socket.end('HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n');
  });
  await new Promise((done, fail) => server.on('error', fail).listen(0, '127.0.0.1', done));
  const { port } = server.address();
  await page.evaluate(
    (hosts) =>
      Promise.all(
        hosts.map((host) => Promise.race([fetch(`http://${host}/`, { mode: 'no-cors' }).catch(() => undefined), new Promise((done) => setTimeout(done, 5000))])),
      ).then(() => undefined),
    [NOBODY, `probe.localhost:${port}`],
  );
  await page.evaluate(async (address) => {
    const here = new RTCPeerConnection({ iceServers: [{ urls: `stun:${address}:3478` }] });
    const there = new RTCPeerConnection();
    here.createDataChannel('probe');
    await here.setLocalDescription(await here.createOffer());
    await there.setRemoteDescription(here.localDescription);
    await there.setLocalDescription(await there.createAnswer());
    await here.setRemoteDescription(there.localDescription);
    for (const peer of [`1 1 udp 2113937151 ${address} 50000 typ host`, '2 1 udp 2113937151 0f0f0f0f-1111-4222-8333-444444444444.local 50001 typ host']) {
      await here.addIceCandidate({ candidate: `candidate:${peer}`, sdpMid: '0', sdpMLineIndex: 0 });
    }
    await new Promise((done) => setTimeout(done, 5000));
  }, NOBODY);
  server.close();
  if (!connected) throw new Error('the page did not reach the port opened for it');
  return port;
}

async function until(holds, otherwise) {
  for (let tries = 0; tries < 120; tries += 1) {
    try {
      if (holds()) return;
    } catch {
      // The file is being replaced.
    }
    await new Promise((done) => setTimeout(done, 250));
  }
  throw new Error(otherwise);
}

/** Presses Save in the save dialog of the process `pid`, with the name and folder it offers. 1 is Windows' own id for the button. */
function saveInDialog(pid) {
  const script = `
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$W = Add-Type -PassThru -Name Messages -Namespace Af -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint message, IntPtr w, IntPtr l);
'@
$A = [System.Windows.Automation.AutomationElement]
$S = [System.Windows.Automation.TreeScope]
function Is($property, $value) { New-Object System.Windows.Automation.PropertyCondition($property, $value) }
function Both($a, $b) { New-Object System.Windows.Automation.AndCondition($a, $b) }
$ours = Is $A::ProcessIdProperty ([int]$env:AF_PID)
$isDialog = Both $ours (Is $A::ClassNameProperty '#32770')
$answered = $false
for ($try = 0; $try -lt 40; $try++) {
  $dialog = $A::RootElement.FindFirst($S::Children, $isDialog)
  if (-not $dialog) {
    foreach ($window in $A::RootElement.FindAll($S::Children, $ours)) {
      $dialog = $window.FindFirst($S::Children, $isDialog)
      if ($dialog) { break }
    }
  }
  if ($dialog) {
    $save = $dialog.FindFirst($S::Children, (Is $A::AutomationIdProperty '1'))
    if ($save) {
      # BM_CLICK, posted: it does not wait for the dialog to end.
      Start-Sleep -Milliseconds 1000
      [void]$W::PostMessageW([IntPtr]$save.Current.NativeWindowHandle, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
      $answered = $true
      # A dialog still being made may not take it: pressed until it closes.
      Start-Sleep -Milliseconds 1000
    }
  } elseif ($answered) { exit 0 }
  Start-Sleep -Milliseconds 500
}
if ($answered) {
  $all = $dialog.FindAll($S::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
  $said = ($all | Where-Object { $_.Current.ClassName -in 'Static', 'Edit', 'Button' } | ForEach-Object { $_.Current.Name }) -join ' | '
  [Console]::Error.WriteLine("the save dialog did not close: $said")
} else { [Console]::Error.WriteLine('no save dialog was shown') }
exit 1
`;
  const done = spawnSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', script], {
    encoding: 'utf8',
    env: { ...process.env, AF_PID: String(pid) },
    timeout: 90_000,
  });
  if (done.status !== 0) throw new Error(`the save dialog was not answered: ${done.stderr || done.error?.message}`);
}
