// The contract table (GSN v3 Table 2:9-1; contracts plan CA14): a contract
// module "in textual form (e.g. as a table)" (§1:4.7.1), shown in the centre
// in place of its diagram when the user chooses Table. The core derives it
// from the case (the mapping record's "The contract table"); nothing in it is edited. Its four parts are the
// standard's: the participant modules, the goals matched, the context and
// solutions held to be consistent, and the references between the
// participant modules (§2:9.4.2 steps 1 to 3). Enter on a row, or a double
// click, shows its element in the diagram.

import { useMemo, useState } from 'react';
import type {
  ContractTable,
  ContractTableElement,
  ContractTableHeld,
  ContractTableMatch,
  ContractTableParticipant,
  ContractTableReference,
} from '../core/Core';
import { Section, Table, TriangleExclamationPoint, type TableColumn } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import { kindName } from '../shared/nodeNames';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** An element as a cell: its identifier, then what it says, in its language (WCAG 3.1.2, #1190). */
export function ElementCell({ element }: { element: ContractTableElement }) {
  const [says, language] = element.statement !== null ? [element.statement, element.statementLanguage] : [element.name, element.nameLanguage];
  return (
    <span className="af-contract-element">
      <span className="datum-mono">{element.identifier}</span>
      {says ? <> {caseText(says, language)}</> : null}
    </span>
  );
}

/** A mark that needs attention, with its words, not its colour alone. */
function Attention({ children }: { children: string }) {
  return (
    <span className="af-contract-attention">
      <TriangleExclamationPoint aria-hidden size="1em" />
      {children}
    </span>
  );
}

/** A row's id: the away elements it is read from, which are unique in the contract. */
const matchId = (row: ContractTableMatch) => `${row.required.away}>${row.addressed?.away ?? ''}`;
const participantId = (row: ContractTableParticipant) => row.id;
const heldId = (row: ContractTableHeld) => row.element.away;
const referenceId = (row: ContractTableReference) => row.element.away;

/** How many goals at the top nothing addresses, and how many references no interface publishes. */
export function contractAttention(table: ContractTable): { unaddressed: number; unpublished: number } {
  return {
    unaddressed: table.matched.filter((row) => row.addressed === null).length,
    unpublished: table.references.filter((row) => !row.published).length,
  };
}

export function ContractTableView({
  table,
  t,
  onShow,
}: {
  table: ContractTable | null;
  t: T;
  /** Shows the element with this SACM id in the diagram of the package `held`, selected. */
  onShow: (id: string, held: string | null) => void;
}) {
  const [chosen, setChosen] = useState<string | null>(null);
  const participants = useMemo<TableColumn<ContractTableParticipant>[]>(
    () => [
      {
        id: 'module',
        header: t('contractModule'),
        cell: (row) => row.module?.identifier ?? '',
        share: 1,
        rowHeader: true,
      },
      { id: 'interface', header: t('contractInterface'), cell: (row) => row.identifier, share: 1 },
    ],
    [t],
  );
  const matched = useMemo<TableColumn<ContractTableMatch>[]>(
    () => [
      { id: 'required', header: t('contractGoal'), cell: (row) => <ElementCell element={row.required} />, share: 2, minWidth: '10rem', rowHeader: true },
      { id: 'requiredBy', header: t('contractRequiredBy'), cell: (row) => row.required.module.identifier, share: 1 },
      {
        id: 'addressedBy',
        header: t('contractAddressedBy'),
        cell: (row) => (row.addressed ? row.addressed.module.identifier : <Attention>{t('contractNotAddressed')}</Attention>),
        share: 1,
      },
      { id: 'addressed', header: t('contractGoal'), cell: (row) => (row.addressed ? <ElementCell element={row.addressed} /> : ''), share: 2, minWidth: '10rem' },
    ],
    [t],
  );
  const consistent = useMemo<TableColumn<ContractTableHeld>[]>(
    () => [
      { id: 'element', header: t('contractElement'), cell: (row) => <ElementCell element={row.element} />, share: 2, minWidth: '10rem', rowHeader: true },
      { id: 'kind', header: t('contractKind'), cell: (row) => kindName(row.element.kind, t), share: 1 },
      { id: 'declaredIn', header: t('contractDeclaredIn'), cell: (row) => row.element.declared.identifier, share: 1 },
      { id: 'for', header: t('contractFor'), cell: (row) => row.of.map((goal) => goal.identifier).join(t('listSeparator')), share: 1, className: 'datum-mono' },
    ],
    [t],
  );
  const references = useMemo<TableColumn<ContractTableReference>[]>(
    () => [
      { id: 'element', header: t('contractReferenced'), cell: (row) => <ElementCell element={row.element} />, share: 2, minWidth: '10rem', rowHeader: true },
      { id: 'declaredIn', header: t('contractDeclaredIn'), cell: (row) => row.element.declared.identifier, share: 1 },
      { id: 'from', header: t('contractReferencedFrom'), cell: (row) => row.referencedFrom.identifier, share: 1 },
      {
        id: 'resolved',
        header: t('contractResolved'),
        cell: (row) => (row.published ? t('contractPublished') : <Attention>{t('contractNotPublished')}</Attention>),
        share: 1,
      },
    ],
    [t],
  );
  if (!table) return <div className="af-contract-table" data-testid="contract-table" />;
  const { unaddressed, unpublished } = contractAttention(table);
  const hint = t('contractActionHint');
  const none = t('contractNone');
  return (
    <div className="af-contract-table" data-testid="contract-table" aria-label={t('contractTableOf', { contract: table.identifier })} role="region">
      <Section title={t('contractParticipants')} defaultOpen data-testid="contract-participants">
        <div className="af-contract-part">
          <Table
            label={t('contractParticipants')}
            columns={participants}
            rows={table.participants}
            getRowId={participantId}
            selected={chosen}
            onSelect={setChosen}
            emptyLabel={none}
          />
        </div>
      </Section>
      <Section
        title={
          <span className="af-contract-title">
            {t('contractMatched')}
            {unaddressed > 0 && (
              <span className="af-contract-count" data-testid="contract-unaddressed">
                <Attention>{t('contractUnaddressed', { count: unaddressed })}</Attention>
              </span>
            )}
          </span>
        }
        defaultOpen
        data-testid="contract-matched"
      >
        <div className="af-contract-part">
          <Table
            label={t('contractMatched')}
            columns={matched}
            rows={table.matched}
            getRowId={matchId}
            selected={chosen}
            onSelect={setChosen}
            onAction={(id) => {
              const row = table.matched.find((each) => matchId(each) === id);
              const element = row && (row.addressed ?? row.required);
              if (element) onShow(element.away, element.held);
            }}
            actionHint={hint}
            emptyLabel={none}
          />
        </div>
      </Section>
      <Section title={t('contractConsistent')} defaultOpen data-testid="contract-consistent">
        <div className="af-contract-part">
          <Table
            label={t('contractConsistent')}
            columns={consistent}
            rows={table.consistent}
            getRowId={heldId}
            selected={chosen}
            onSelect={setChosen}
            onAction={(id) => {
              const row = table.consistent.find((each) => heldId(each) === id);
              if (row) onShow(row.element.away, row.element.held);
            }}
            actionHint={hint}
            emptyLabel={none}
          />
        </div>
      </Section>
      <Section
        title={
          <span className="af-contract-title">
            {t('contractReferences')}
            {unpublished > 0 && (
              <span className="af-contract-count" data-testid="contract-unpublished">
                <Attention>{t('contractUnpublished', { count: unpublished })}</Attention>
              </span>
            )}
          </span>
        }
        defaultOpen
        data-testid="contract-references"
      >
        <div className="af-contract-part">
          <Table
            label={t('contractReferences')}
            columns={references}
            rows={table.references}
            getRowId={referenceId}
            selected={chosen}
            onSelect={setChosen}
            onAction={(id) => {
              const row = table.references.find((each) => referenceId(each) === id);
              if (row) onShow(row.element.away, row.element.held);
            }}
            actionHint={hint}
            emptyLabel={none}
          />
        </div>
      </Section>
    </div>
  );
}
