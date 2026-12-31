// The instances of a solid ball with several columns (#1967): a table with a
// field for each value, so that they can be typed and not only pasted. The
// row after the last is empty, and typing in it makes the next. Rows copied
// from a spreadsheet are pasted into any field.

import { useRef, type KeyboardEvent } from 'react';
import type { FormBall } from '../core/Core';
import { Button, HelpTip, Trash2 } from '../design';
import type { MessageKey } from '../i18n/messages';
import { langOf } from '../shared/caseText';
import { composing } from '../shared/composing';
import { caretIn, pasted, rowsOf, textOf, typed, type Row } from './instanceRows';

export function InstanceTable({
  columns,
  text,
  badLine,
  firstId,
  labelledBy,
  describedBy,
  t,
  onEdit,
  testId,
}: {
  columns: FormBall['parameters'];
  text: string;
  /** The first line that does not fit the columns, from 1; null where each does. */
  badLine: number | null;
  /** The first field's id, which the table's label leads to. */
  firstId: string;
  labelledBy: string;
  describedBy: string;
  t: (key: MessageKey, values?: Record<string, string | number>) => string;
  /** The list's text as it is now, and where in it the change ended. */
  onEdit: (text: string, caret: number) => void;
  testId: string;
}) {
  const table = useRef<HTMLTableElement>(null);
  const rows = rowsOf(text, columns.length);
  const field = (row: number, column: number) => table.current?.querySelectorAll('tbody tr')[row]?.querySelectorAll('textarea')[column];
  const edited = (next: readonly Row[], row: number, column: number, caret: number) => onEdit(textOf(next), caretIn(next, row, column, caret));

  /** Enter goes on to the next field, as a value has one line; Ctrl+Enter is the dialog's. */
  const onKeyDown = (event: KeyboardEvent, row: number, column: number) => {
    if (event.key !== 'Enter' || event.ctrlKey || event.metaKey || composing(event.nativeEvent)) return;
    event.preventDefault();
    (column + 1 < columns.length ? field(row, column + 1) : field(row + 1, 0))?.focus();
  };

  const remove = (row: number) => {
    const next = rows.filter((_, at) => at !== row);
    onEdit(textOf(next), Math.min(row === 0 ? 0 : textOf(next.slice(0, row)).length + 1, textOf(next).length));
    // The row that is there now, the empty one after the last included.
    field(row, 0)?.focus();
  };

  return (
    <table ref={table} className="af-instance-table" aria-labelledby={labelledBy} aria-describedby={describedBy} data-testid={testId}>
      <thead>
        <tr>
          {columns.map(({ token, definition, definitionLanguage }) => (
            <th key={token} scope="col">
              <span className="af-field-label-row">
                <span className="datum-field-label">{token}</span>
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
        {rows.map((cells, row) => (
          <tr key={row}>
            {cells.map((cell, column) => (
              <td key={columns[column]!.token}>
                <textarea
                  id={row === 0 && column === 0 ? firstId : undefined}
                  className="datum-input af-text-input"
                  rows={2}
                  value={cell}
                  spellCheck={false}
                  aria-label={t('usePatternCell', { column: columns[column]!.token, line: row + 1 })}
                  aria-invalid={(badLine === row + 1 && (cell.trim() === '' || cell.includes('\t'))) || undefined}
                  onChange={(event) => edited(typed(rows, row, column, event.target.value), row, column, event.target.selectionStart)}
                  onPaste={(event) => {
                    const block = event.clipboardData.getData('text/plain');
                    const next = pasted(rows, row, column, block);
                    if (!next) return;
                    event.preventDefault();
                    onEdit(textOf(next), textOf(next).length);
                  }}
                  onKeyDown={(event) => onKeyDown(event, row, column)}
                />
              </td>
            ))}
            <td>
              {row < rows.length - 1 && (
                <Button
                  variant="ghost"
                  iconOnly
                  icon={<Trash2 />}
                  aria-label={t('usePatternRemoveLine', { line: row + 1 })}
                  title={t('usePatternRemoveLine', { line: row + 1 })}
                  onClick={() => remove(row)}
                />
              )}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
