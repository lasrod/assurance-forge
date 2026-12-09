// WebKit on Windows can leave a Playwright worker waiting forever after its
// last test (#916). Playwright counts the browser closed when Node's `close`
// event comes, which waits for the process to exit AND for every pipe it was
// given to reach its end. WebKit's Playwright.exe hands those pipes on to the
// WebKit processes it starts, and one of them can hang as it shuts down,
// holding them open after Playwright.exe itself has exited. The browser
// fixture closes the browser with no time limit, so the worker never exits,
// the runner kills it after five minutes, and the run fails with every test
// passed: "worker-N process did not exit within 300000ms after stop".
//
// So a WebKit process that has exited and whose pipes are still open five
// seconds later has its pipes closed here, which lets `close` come, and the
// worker exits. It says so on stderr, and names the processes the browser
// left running, and stops them. A browser that does not exit is left alone: that is a real hang,
// and the runner still fails the run on it. For that case, a worker told to
// stop whose browser is still open a minute later names what is still
// running.
//
// Installed by playwright.config.ts, which each worker loads.

import { ChildProcess, execFile } from 'node:child_process';
import { resolve } from 'node:path';

/** How long after a browser's exit its pipes may stay open. */
const GRACE_MS = 5_000;
/** How long after a worker is told to stop before it says what is still open. */
const STOP_REPORT_MS = 60_000;

const installed = Symbol.for('assurance-forge.e2e.browserPipes');

type Spawn = (this: ChildProcess, options: { file?: string }) => unknown;

interface Watched {
  child: ChildProcess;
  exited: { code: number | null; signal: NodeJS.Signals | null; at: Date } | null;
  closed: boolean;
}

const say = (line: string) => process.stderr.write(`[e2e #916] ${line}\n`);

const samePath = (a: string, b: string) =>
  process.platform === 'win32' ? resolve(a).toLowerCase() === resolve(b).toLowerCase() : resolve(a) === resolve(b);

/**
 * The processes `pid` started before `before` and still running, one line
 * each, and with `stop` each one stopped; on Windows only, where an orphan
 * keeps its parent's id. `before` keeps out the children of a new process
 * given the same id once `pid` has exited.
 */
function leftBehind(pid: number, before: Date, stop: boolean): Promise<string> {
  if (process.platform !== 'win32') return Promise.resolve('(listed on Windows only)');
  const stopping = stop
    ? `try { Stop-Process -Id $_.ProcessId -Force -ErrorAction Stop; $line += ' (stopped)' } catch { $line += " (not stopped: $($_.Exception.Message))" }`
    : '';
  const script = [
    `$before = [DateTime]::Parse('${before.toISOString()}', $null, 'RoundtripKind')`,
    `Get-CimInstance Win32_Process -Filter "ParentProcessId=${pid}" | Where-Object { $_.CreationDate.ToUniversalTime() -lt $before } | ForEach-Object {`,
    `$line = "$($_.Name) pid=$($_.ProcessId) threads=$($_.ThreadCount)"; ${stopping}; $line }`,
  ].join('\n');
  return new Promise((done) => {
    execFile('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script], { timeout: 20_000, windowsHide: true }, (error, stdout) => {
      const lines = stdout.trim().split(/\r?\n/).filter(Boolean);
      done(error ? `(not listed: ${error.message})` : lines.length ? lines.join('; ') : 'none');
    });
  });
}

/** Closes the pipes of a browser in `executable` that exited while its children held them open. */
export function releaseExitedBrowserPipes(executable: string): void {
  const registry = globalThis as { [installed]?: true };
  if (registry[installed]) return;
  registry[installed] = true;

  const watched = new Set<Watched>();
  const prototype = ChildProcess.prototype as unknown as { spawn: Spawn };
  const spawn = prototype.spawn;
  prototype.spawn = function (this: ChildProcess, options) {
    const result = spawn.call(this, options);
    // A launch that failed has no pid, and ends with `error` alone.
    if (this.pid !== undefined && options?.file && samePath(options.file, executable)) {
      const entry: Watched = { child: this, exited: null, closed: false };
      watched.add(entry);
      this.once('close', () => {
        entry.closed = true;
        watched.delete(entry);
      });
      this.once('exit', (code, signal) => {
        entry.exited = { code, signal, at: new Date() };
        setTimeout(async () => {
          if (entry.closed) return;
          say(`browser pid=${this.pid} exited (code ${code}, signal ${signal}) but its pipes were still open ${GRACE_MS / 1000} s later.`);
          // Named before anything is stopped or closed: once the pipes close,
          // the worker exits at once and a later answer is never written.
          say(`left running by pid=${this.pid}: ${await leftBehind(this.pid!, entry.exited!.at, false)}`);
          // What it left would hold the browser's profile and run on, night
          // after night on the nightly run's machine: stopped, if it can be.
          // Stopping it may close the pipes itself.
          say(`stopping what pid=${this.pid} left: ${await leftBehind(this.pid!, entry.exited!.at, true)}`);
          if (entry.closed) return;
          say(`closing the pipes of pid=${this.pid} so the worker can exit.`);
          for (const stream of this.stdio) stream?.destroy();
        }, GRACE_MS).unref();
      });
    }
    return result;
  };

  // A diagnostic only: the runner asks a worker to stop with this message,
  // which is Playwright's own and may change; then this says nothing.
  process.on('message', (message: { method?: string } | null) => {
    if (message?.method !== '__stop__') return;
    setTimeout(() => {
      for (const { child, exited } of watched) {
        const state = exited ? `exited (code ${exited.code}, signal ${exited.signal}), pipes still open` : 'has not exited';
        void leftBehind(child.pid!, exited?.at ?? new Date(), false).then((list) => say(`worker stopping ${STOP_REPORT_MS / 1000} s ago: browser pid=${child.pid} ${state}; started by it and running: ${list}`));
      }
    }, STOP_REPORT_MS).unref();
  });
}
