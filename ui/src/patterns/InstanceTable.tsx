// The instances of a solid ball with several columns (#1967): a table with a
// field for each value, so that they can be typed and not only pasted. The
// row after the last is empty, and typing in it makes the next. Rows copied
// from a spreadsheet are pasted into any field.

import { useId, useLayoutEffect, useRef, useState, type FocusEvent, type ClipboardEvent, type KeyboardEvent } from 'react';
import type { FormBall } from '../core/Core';
import { Button, HelpTip, Tooltip, Trash } from '../design';
import type { MessageKey } from '../i18n/messages';
import { langOf } from '../shared/caseText';
import { composing } from '../shared/composing';
import { blockCells, caretIn, pasted, removed, rowsOf, textOf, typed, wrongCells, type Row } from './instanceRows';

export function InstanceTable({
  columns,
  text,
  identifier,
  held,
  firstId,
  labelledBy,
  describedBy,
  t,
  onHold,
  onEdit,
  onUndo,
  testId,
}: {
  columns: FormBall['parameters'];
  text: string;
  /** The ball's name, for what is said of a row. */
  identifier: string;
  /** The row the focus is in, from 0: what it still lacks is not wrong yet. */
  held: number | null;
  /** The first field's id, which the table's label leads to. */
  firstId: string;
  labelledBy: string;
  describedBy: string;
  t: (key: MessageKey, values?: Record<string, string | number>) => string;
  onHold: (row: number | null) => void;
  /** The list's text as it is now, and where in it the change ended. `step`: no field can take it back, so `onUndo` does. */
  onEdit: (text: string, caret: number, step: boolean) => void;
  /** Takes the last step back, where nothing has changed since; whether it did. */
  onUndo: () => boolean;
  testId: string;
}) {
  const table = useRef<HTMLTableElement>(null);
  const ids = useId();
  const [said, setSaid] = useState('');
  // Where the last step was made, for the focus once it is taken back.
  const stepAt = useRef({ row: 0, column: 0 });
  const rows = rowsOf(text, columns.length);
  const field = (row: number, column: number) => table.current?.querySelectorAll('tbody tr')[row]?.querySelectorAll('textarea')[column];

  // Where the focus belongs once the rows are drawn again. The empty rows at
  // the end go with the last that is not, the one typed in among them.
  const wanted = useRef<{ row: number; column: number; move: boolean } | null>(null);
  useLayoutEffect(() => {
    const at = wanted.current;
    wanted.current = null;
    if (at && (at.move || !table.current?.contains(document.activeElement))) field(Math.min(at.row, rows.length - 1), at.column)?.focus();
  });

  const edited = (next: readonly Row[], row: number, column: number, caret: number, move = false) => {
    wanted.current = { row, column, move };
    if (!move) setSaid('');
    onEdit(textOf(next), caretIn(next, row, column, caret), move);
  };

  /** Enter goes on to the next field, as a value has one line, and Shift+Enter back; Ctrl+Enter is the dialog's. */
  const onKeyDown = (event: KeyboardEvent, row: number, column: number) => {
    if (event.key !== 'Enter' || event.ctrlKey || event.metaKey || event.altKey || composing(event.nativeEvent)) return;
    event.preventDefault();
    // Held down, as from the button that removed a row, it goes nowhere.
    if (event.repeat) return;
    const at = row * columns.length + column + (event.shiftKey ? -1 : 1);
    field(Math.floor(at / columns.length), (at + columns.length) % columns.length)?.focus();
  };

  /** Ctrl+Z brings back a removed row, and takes off pasted ones. */
  const onUndoKey = (event: KeyboardEvent) => {
    if (event.key.toLowerCase() !== 'z' || !(event.ctrlKey || event.metaKey) || event.shiftKey || event.altKey || composing(event.nativeEvent)) return;
    if (!onUndo()) return;
    event.preventDefault();
    wanted.current = { ...stepAt.current, move: true };
    setSaid(t('undone'));
  };

  const onFocus = (event: FocusEvent) => {
    const row = event.target.closest('tbody tr');
    onHold(row ? [...row.parentElement!.children].indexOf(row) : null);
  };

  const onPaste = (event: ClipboardEvent<HTMLTextAreaElement>, row: number, column: number) => {
    const text = event.clipboardData.getData('text/plain');
    const cells = blockCells(text);
    const [first] = cells[0]!;
    const one = cells.length === 1 && cells[0]!.length === 1;
    // One value as it is, the field takes itself, and can take back.
    if (one && first === text) return;
    event.preventDefault();
    if (one) {
      const at = event.currentTarget;
      at.setRangeText(first!, at.selectionStart, at.selectionEnd, 'end');
      edited(typed(rows, row, column, at.value), row, column, at.selectionStart);
      return;
    }
    const { rows: next, last } = pasted(rows, row, column, cells);
    stepAt.current = { row, column };
    setSaid(t('usePatternRowsPasted', { count: cells.length, row: last - cells.length + 2 }));
    edited(next, last, columns.length - 1, next[last]!.at(-1)!.length, true);
  };

  /** The focus goes to the row that is there now, the empty one after the last included. */
  const remove = (row: number) => {
    const { rows: next, caret } = removed(rows, row);
    wanted.current = { row, column: 0, move: true };
    stepAt.current = { row, column: 0 };
    setSaid('');
    onEdit(textOf(next), caret, true);
  };

  return (
    <>
      <table
        ref={table}
        className="af-instance-table"
        aria-labelledby={labelledBy}
        aria-describedby={describedBy}
        onKeyDown={onUndoKey}
        onFocus={onFocus}
        onBlur={(event) => {
          // Not when the window alone loses it, as on the way to the spreadsheet.
          const inside = (at: Element | null) => event.currentTarget.contains(at);
          if (!inside(event.relatedTarget) && !inside(document.activeElement)) onHold(null);
        }}
        data-testid={testId}
      >
        <thead>
          <tr>
            <td />
            {columns.map(({ token, definition, definitionLanguage }, column) => (
              // Named by the token alone, not by its (?) too.
              <th key={token} scope="col" aria-labelledby={`${ids}-${column}`}>
                <span className="af-field-label-row">
                  <span id={`${ids}-${column}`} className="datum-field-label">
                    {token}
                  </span>
                  {definition && (
                    <HelpTip label={t('usePatternParameterAbout', { token })} text={definition} lang={langOf(definitionLanguage)} data-testid="use-pattern-column-tip" />
                  )}
                </span>
              </th>
            ))}
            <td />
          </tr>
        </thead>
        <tbody>
          {rows.map((cells, row) => {
            const wrong = wrongCells(cells, held === row);
            const wrongId = `${ids}-wrong-${row}`;
            return (
              <tr key={row}>
                <th scope="row" className="datum-meta">
                  {row + 1}
                </th>
                {cells.map((cell, column) => (
                  <td key={columns[column]!.token}>
                    <textarea
                      id={row === 0 && column === 0 ? firstId : undefined}
                      className="datum-input af-text-input"
                      rows={2}
                      value={cell}
                      spellCheck={false}
                      enterKeyHint="next"
                      aria-label={t('usePatternCell', { column: columns[column]!.token, row: row + 1 })}
                      aria-invalid={wrong[column] || undefined}
                      aria-describedby={wrong[column] ? wrongId : undefined}
                      onChange={(event) => edited(typed(rows, row, column, event.target.value), row, column, event.target.selectionStart)}
                      onPaste={(event) => onPaste(event, row, column)}
                      onKeyDown={(event) => onKeyDown(event, row, column)}
                    />
                  </td>
                ))}
                <td>
                  {row < rows.length - 1 && (
                    <Tooltip text={t('usePatternRemoveRow', { row: row + 1 })}>
                      <Button
                        variant="ghost"
                        iconOnly
                        icon={<Trash />}
                        aria-label={t('usePatternRemoveRow', { row: row + 1 })}
                        onClick={() => remove(row)}
                      />
                    </Tooltip>
                  )}
                  {wrong.includes(true) && (
                    <span id={wrongId} hidden>
                      {t('usePatternBadLine', { identifier, line: row + 1 })}
                    </span>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <span className="datum-visually-hidden" role="status" data-testid={`${testId}-said`}>
        {said}
      </span>
    </>
  );
}
