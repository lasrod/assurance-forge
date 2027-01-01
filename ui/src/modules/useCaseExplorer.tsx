// The Case Explorer (W57 to W59, W71, W93, W110, W111; #1304, #1309): the file's packages as
// its tree, what a row shows, its menu, and the dialogs that name a module or a glossary.

import { useEffect, useMemo, useRef, useState } from 'react';
import { useViewport } from '../canvas/useViewport';
import type { Package } from '../core/Core';
import { refusalText } from '../diagram/addMenu';
import { chosenNames, type ContractModuleAsk } from './ContractModuleDialog';
import { nameWrittenIn } from '../languages/languages';
import { freshModuleName, type ModuleAsk } from './ModuleDialog';
import { packageNamed } from '../shell/statusWords';
import { useContextMenu } from '../design';
import type { MessageKey } from '../i18n/messages';
import { explorerTree, opensOnModules } from '../diagram/outline';
import { packageKind } from '../i18n/packages';
import { NEW_MODULE, NEW_MODULE_INSIDE, ARCHITECTURE_VIEW, WHOLE_CASE, CASE_MODULES, RENAME_MODULE, RENAME_CASE, NEW_GLOSSARY, RENAME_GLOSSARY, REMOVE_MODULE, REMOVE_PATTERN, NEW_CONTRACT_MODULE } from '../diagram/menuItems';
import type { CaseDocument } from '../document/useDocument';
import type { EditShown } from '../document/documentState';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The Case Explorer's row for the file itself, above its packages. */
export const FILE_ROW = ':file';

/** A glossary of the case's own: a terminology package, not a pattern's copy's (TP14). */
function isGlossary(item: Package): boolean {
  return item.kind === 'TerminologyPackage' && !item.pattern;
}

export function useCaseExplorer({
  opened,
  packages,
  fileName,
  diagram,
  selected,
  setSelected,
  shownPackage,
  shownArchitecture,
  showPackage,
  showArchitecture,
  fileReadOnly,
  contractReason,
  followEdit,
  onGlossaryMade,
  onDocuments,
  t,
  doc,
}: Pick<CaseDocument, 'opened' | 'packages' | 'fileName' | 'diagram'> & {
  selected: string | null;
  setSelected: (id: string | null) => void;
  shownPackage: string | null;
  shownArchitecture: boolean;
  showPackage: (id: string | null) => Promise<boolean>;
  showArchitecture: (id: string | null) => Promise<boolean>;
  fileReadOnly: MessageKey | null;
  contractReason: MessageKey | null;
  followEdit: ReturnType<typeof useViewport>['followEdit'];
  /** A glossary was added (W110): it is shown in the Glossary tab. */
  onGlossaryMade: (id: string) => void;
  /** The row of the documents the Solutions cite was chosen: they are listed in the Evidence tab (#2024). */
  onDocuments: () => void;
  t: T;
  doc: CaseDocument;
}) {
  const { addModule: addModuleWith, addModuleInside: addModuleInsideWith, renameModule: renameModuleWith, setCaseName: setCaseNameWith, removeModule: removeModuleWith, removePattern: removePatternWith } = doc;
  const { addGlossary: addGlossaryWith, setGlossaryName: setGlossaryNameWith } = doc;
  const { addContractModule: addContractModuleWith, contractParticipants } = doc;
  // The Case Explorer: the file, and its packages under it, the pattern
  // packages under Patterns (TP14).
  const explorerWords = useMemo(() => ({ patterns: t('casePatterns'), interface: t('publicElements'), version: (version: string) => t('usePatternVersion', { version }) }), [t]);
  const explorer = useMemo(() => {
    // An argument interface's row is under its module: the short word leaves the name room (#1643).
    const kind = (item: Package) =>
      item.kind === 'ArgumentPackageInterface' ? t('pkgInterfaceShort') : packageKind(item.kind, t, item.opens, item.holdsModules, item.confidence);
    const built = explorerTree(packages, kind, explorerWords);
    return fileName === null ? [] : [{ value: FILE_ROW, label: <span title={fileName}>{fileName}</span>, textValue: fileName, children: built.nodes }];
  }, [packages, fileName, t, explorerWords]);
  const explorerOpen = useMemo(() => new Set([FILE_ROW, ...explorerTree(packages, () => '', explorerWords).branches]), [packages, explorerWords]);
  const [explorerExpanded, setExplorerExpanded] = useState<Set<string>>(new Set());
  useEffect(() => setExplorerExpanded(explorerOpen), [explorerOpen]);
  const [explorerSelected, setExplorerSelected] = useState<string | null>(FILE_ROW);
  // The case's row chosen last, which keeps the selection while the whole
  // case's architecture view is shown; none after the file's row, or a file
  // opened, which shows it too (#1304).
  const chosenCase = useRef<string | null>(null);
  // The argument interface whose row is chosen (#1309): its module is
  // shown, its public elements in full and the rest faint, while that module
  // is shown and nothing on the canvas is selected.
  const [chosenInterface, setChosenInterface] = useState<string | null>(null);
  useEffect(() => {
    chosenCase.current = null;
    setChosenInterface(null);
    setExplorerSelected(FILE_ROW);
  }, [fileName]);
  const interfaceRow = packages.find((item) => item.id === chosenInterface && item.implements !== null) ?? null;
  const interfaceShown = interfaceRow !== null && interfaceRow.implements === shownPackage && !shownArchitecture;
  // Something selected on the canvas, or another diagram shown, ends it:
  // the canvas shows what the selection names.
  useEffect(() => {
    if (selected !== null) setChosenInterface(null);
  }, [selected]);
  useEffect(() => {
    setChosenInterface((chosen) => {
      const row = packages.find((item) => item.id === chosen);
      return row && row.implements === shownPackage && !shownArchitecture ? chosen : null;
    });
  }, [packages, shownPackage, shownArchitecture]);
  // Only what the module's view draws: an element a module of modules
  // promotes from one it holds is not drawn there, and with none drawn
  // nothing is drawn faint.
  const interfaceMarks = useMemo(() => {
    if (!interfaceShown || !interfaceRow || selected !== null || !diagram) return null;
    const drawn = new Set(diagram.diagram.nodes.map((node) => node.id));
    const marked = interfaceRow.publishes.filter((id) => drawn.has(id));
    return marked.length > 0 ? new Set(marked) : null;
  }, [interfaceShown, interfaceRow, selected, diagram]);
  // The diagram is of the whole case, or of one argument package (A5 of the
  // ACP plan): the Case Explorer's row for it is the selected one, whatever
  // showed it; an interface's row while its module is shown with it marked.
  // The whole case's architecture view is the file's row's, or the case's
  // row's when that was chosen; of several, the one chosen keeps it.
  const caseRow = packages.find((item) => item.id === chosenCase.current && item.kind === 'AssuranceCasePackage')?.id ?? null;
  // An interface's row chosen keeps the selection while its module is on
  // its way, as when it is shown.
  const shownRow = chosenInterface ?? shownPackage ?? (shownArchitecture ? (caseRow ?? FILE_ROW) : FILE_ROW);
  useEffect(() => setExplorerSelected(shownRow), [shownRow, shownPackage, shownArchitecture]);
  /**
   * The file's row shows the modules, the whole case's architecture view, in
   * a case of more than one module, and else the whole case (#1304); an
   * argument package's or a contract module's row that diagram (R30); the
   * case's row the whole case's architecture view, and a module of modules'
   * with no argument its own (MX21 a, CA9); an argument interface's row its
   * module, its public elements marked (#1309); another row is only
   * selected.
   */
  const chooseExplorerRow = (row: string | null) => {
    const item = packages.find((each) => each.id === row);
    // A way to the Evidence tab: the row of the diagram shown is the one selected.
    if (item?.kind === 'ArtifactPackage') {
      setExplorerSelected(shownRow);
      return onDocuments();
    }
    setExplorerSelected(row);
    // Another row than an interface's ends that one's marks, even where it shows the module shown.
    if (!item?.implements) setChosenInterface(null);
    if (row === FILE_ROW) {
      chosenCase.current = null;
      void (opensOnModules(packages) ? showArchitecture(null) : showPackage(null));
    } else if (item?.implements) {
      setSelected(null);
      setChosenInterface(item.id);
      void showPackage(item.implements);
    } else if (item?.opens) void showPackage(item.id);
    else if (item?.architecture) {
      if (item.kind === 'AssuranceCasePackage') chosenCase.current = item.id;
      void showArchitecture(item.id);
    }
  };
  // The Case Explorer's menu (W57 to W59, W93): a new module beside the row's
  // argument package, or the one shown; an argument package's row renamed
  // or removed, and the case's renamed. The row it opened on is not chosen: the diagram stays.
  const [explorerMenuRow, setExplorerMenuRow] = useState<string>(FILE_ROW);
  const explorerMenu = useContextMenu({
    onOpen: (request) => {
      const row = request.target.closest('[role="treeitem"]')?.getAttribute('data-value');
      setExplorerMenuRow(row ?? FILE_ROW);
      return true;
    },
  });
  // A contract module the view draws is renamed and removed as a module is (W73).
  // A pattern's copy and what it holds are read only (TP14): no module of the
  // case, so their rows offer what the file's row offers.
  const menuModule =
    packages.find(
      (item) => item.id === explorerMenuRow && !item.pattern && (item.kind === 'ArgumentPackage' || (item.kind === 'ArgumentPackageBinding' && item.opens)),
    ) ?? null;
  const menuContract = menuModule?.kind === 'ArgumentPackageBinding';
  /** The case's own row, whose name is the case's (W93). A pattern's is set in Pattern Properties (W77). */
  const menuCase =
    packages.find((item) => item.id === explorerMenuRow && item.theCase) ?? null;
  /** A glossary of the case's own, renamed (W111); a pattern's copy's is read only (TP14). */
  const menuGlossary = packages.find((item) => item.id === explorerMenuRow && isGlossary(item)) ?? null;
  /** A pattern's copy itself (TP14), removed whole while no instance names it (W82). */
  const menuCopy = packages.find((item) => item.id === explorerMenuRow && item.pattern && item.kind === 'AssuranceCasePackage' && item.opens) ?? null;
  /** New Module… on the row adds inside it: a module of modules that takes one (MX21 a). */
  const menuInside = !menuContract && menuModule?.holdsModules === true && menuModule.insideRefusal === null;
  const menuRow = packages.find((item) => item.id === explorerMenuRow) ?? null;
  const [moduleAsk, setModuleAsk] = useState<ModuleAsk | null>(null);
  // Asked of the file that was open: another's package may have the same id,
  // and the revision is read as the answer is given.
  useEffect(() => setModuleAsk(null), [opened]);
  /** Asks for a new glossary's name (W110), from the menu and from the Glossary tab. */
  const askGlossary = () => {
    if (fileReadOnly !== null) return;
    setModuleAsk({ mode: 'glossary', id: null, name: '', language: null });
  };
  const chooseExplorerMenu = (id: string) => {
    if (id === ARCHITECTURE_VIEW) {
      if (menuRow?.architecture) void showArchitecture(menuRow.id);
      return;
    }
    // The whole case drawn on one canvas, on request (#1304): the file's
    // row shows the modules.
    if (id === WHOLE_CASE || id === CASE_MODULES) {
      chosenCase.current = null;
      void (id === WHOLE_CASE ? showPackage(null) : showArchitecture(null));
      return;
    }
    const shownModule = packages.find((item) => item.id === shownPackage && item.kind === 'ArgumentPackage' && !item.pattern)?.id ?? null;
    const beside = menuContract ? null : (menuModule?.id ?? null);
    const fresh = freshModuleName(t('newModuleName'), packages);
    // MX21 (a): New Module… on a module of modules' row adds one inside it;
    // New Module Inside… does so on an argument package that holds none.
    const inside = (into: Package) => setModuleAsk({ mode: 'add', beside: null, inside: { id: into.id, name: into.name?.trim() || null, language: into.nameLanguage }, name: fresh });
    // A file open read-only (GF-1): no module is added, renamed or removed.
    if (fileReadOnly !== null) return;
    if (id === NEW_MODULE && menuModule && menuInside) inside(menuModule);
    else if (id === NEW_MODULE) setModuleAsk({ mode: 'add', beside: beside ?? shownModule, name: fresh });
    else if (id === NEW_MODULE_INSIDE && menuModule && !menuContract && menuModule.insideRefusal === null) inside(menuModule);
    else if (id === NEW_CONTRACT_MODULE && contractReason === null) {
      // An answer that comes after another file was opened is of that one.
      const request = contractRequest.current;
      void contractParticipants().then((answer) => {
        if (answer && request === contractRequest.current)
          setContractAsk({ name: freshModuleName(t('newContractModuleName'), packages), modules: answer.modules });
      });
    }
    else if (id === RENAME_MODULE && menuModule)
      setModuleAsk({ mode: 'rename', id: menuModule.id, name: menuModule.name ?? '', contract: menuContract });
    else if (id === RENAME_CASE && menuCase) setModuleAsk({ mode: 'case', id: menuCase.id, name: menuCase.name ?? '', language: menuCase.nameLanguage });
    else if (id === NEW_GLOSSARY) askGlossary();
    else if (id === RENAME_GLOSSARY && menuGlossary) setModuleAsk({ mode: 'glossary', id: menuGlossary.id, name: menuGlossary.name ?? '', language: menuGlossary.nameLanguage });
    else if (id === REMOVE_MODULE && menuModule && menuModule.removalRefusal === null)
      void removeModuleWith(menuModule.id, menuModule.name?.trim() || menuModule.id, (before, next) => followEdit(before, next, null, null), menuContract);
    else if (id === REMOVE_PATTERN && menuCopy && menuCopy.removalRefusal === null) {
      const named = packageNamed(menuCopy);
      void removePatternWith(menuCopy.id, named.name, (before, next) => followEdit(before, next, null, null), named.language);
    }
  };
  // A new contract module being named and given its modules (W71).
  const [contractAsk, setContractAsk] = useState<ContractModuleAsk | null>(null);
  const contractRequest = useRef(0);
  useEffect(() => {
    contractRequest.current += 1;
    setContractAsk(null);
  }, [opened]);
  /** The contract module dialog's answer: the contract module made is shown; a refusal is said in the dialog. */
  const contractDone = async (name: string, chosen: string[]): Promise<string | null> => {
    const modules = chosenNames(contractAsk?.modules ?? [], chosen);
    const answer = await addContractModuleWith(name, chosen, modules, (before, next) => followEdit(before, next, null, null));
    if (answer.outcome === 'refused' && answer.code) return refusalText(answer.code, null, t);
    setContractAsk(null);
    if (answer.element) void showPackage(answer.element);
    return null;
  };
  /** The module dialog's answer: a new module is shown; a refusal is said on the field. */
  const moduleDone = async (ask: ModuleAsk, name: string, language: string): Promise<string | null> => {
    const shownAfter: EditShown = (before, next) => followEdit(before, next, null, null);
    if (ask.mode === 'glossary') {
      const answer =
        ask.id === null
          ? await addGlossaryWith(name, language, shownAfter)
          : await setGlossaryNameWith(ask.id, name, language, { written: nameWrittenIn(ask.language, language), retagged: name.trim() === ask.name }, shownAfter);
      if (answer.outcome === 'refused' && answer.code) return refusalText(answer.code, null, t);
      setModuleAsk(null);
      if (ask.id === null && answer.element) onGlossaryMade(answer.element);
      return null;
    }
    const answer =
      ask.mode === 'rename'
        ? await renameModuleWith(ask.id, name, shownAfter, ask.contract ?? false)
        : ask.mode === 'case'
          ? await setCaseNameWith(ask.id, name, language, { written: nameWrittenIn(ask.language, language), retagged: name.trim() === ask.name }, shownAfter)
          : ask.inside
            ? await addModuleInsideWith(ask.inside.id, ask.inside.name ?? ask.inside.id, name, shownAfter)
            : await addModuleWith(ask.beside, name, shownAfter);
    if (answer.outcome === 'refused' && answer.code) return refusalText(answer.code, null, t);
    setModuleAsk(null);
    if (ask.mode === 'add' && answer.element) void showPackage(answer.element);
    return null;
  };
  return {
    explorer,
    explorerExpanded,
    setExplorerExpanded,
    explorerSelected,
    chooseExplorerRow,
    setChosenInterface,
    interfaceMarks,
    caseRow,
    explorerMenu,
    explorerMenuRow,
    menuRow,
    menuModule,
    menuContract,
    menuCase,
    menuGlossary,
    menuCopy,
    menuInside,
    askGlossary,
    chooseExplorerMenu,
    moduleAsk,
    setModuleAsk,
    moduleDone,
    contractAsk,
    setContractAsk,
    contractDone,
  };
}
