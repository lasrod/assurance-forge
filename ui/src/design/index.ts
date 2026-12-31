// The one place the interface imports DATUM: this module, and the stand-ins
// beside it in this folder for what DATUM does not have yet, which build on
// DATUM's components.
//
// DATUM is private and installed from tarballs packed locally
// (scripts/pack-datum.mjs). Keeping every DATUM import in this folder means
// a plain replacement, for builds without DATUM, has one folder to stand in for.
// The icons DATUM leaves to each product come from lucide-react, here too.

import './styles.css';

export {
  Button,
  Checkbox,
  CodeBlock,
  ChoiceField,
  ContextMenu,
  DatumRoot,
  DownloadLink,
  ExternalLink,
  Field,
  FieldAction,
  FieldCommand,
  FieldLabel,
  FieldMenu,
  ListBox,
  MarkedText,
  Menu,
  MenuBar,
  MenuBarMenu,
  MenuItem,
  MenuSection,
  MenuSeparator,
  Notice,
  Popover,
  ProgressBar,
  PropertyGrid,
  PropertyRow,
  QuantityField,
  ReadOnlyField,
  ReferenceLink,
  SearchField,
  Section,
  RadioGroup,
  RadioList,
  SegmentedControl,
  SegmentedRow,
  Select,
  Submenu,
  Status,
  StatusBar,
  StatusBarButton,
  StatusBarMessage,
  Table,
  TableList,
  TableListItem,
  Toolbar,
  ToolbarGroup,
  ToolbarSpacer,
  Tooltip,
  Tree,
  Workspace,
  WorkspaceSizes,
  externalHref,
  languageCode,
  languageName,
  useContextMenu,
} from '@assurance-forge/datum-react';
export type {
  ButtonProps,
  ChoiceFieldOption,
  ChoiceFieldValue,
  ContextMenuSource,
  ListBoxHandle,
  ListGroup,
  ListItem,
  MenuAction,
  QuantityDef,
  SelectItem,
  SelectOption,
  TableColumn,
  TableHandle,
  TableListMark,
  TableSort,
  TableSortDirection,
  Theme,
  TreeNode,
  WorkspaceCopy,
  WorkspaceDock,
  WorkspaceDockId,
  WorkspaceHandle,
  WorkspaceLayout,
  WorkspaceMeasure,
} from '@assurance-forge/datum-react';
export { watchCanvasStyle, type CanvasStyle } from '@assurance-forge/datum-charts';
export { afterReturn, PANEL_OF } from './returnFocus';
// Until DATUM has a tooltip anchored at a rectangle: its stand-in.
export { AnchoredTooltip, type AnchorRect } from './AnchoredTooltip';
// The toggletip and the popup at a control (UT2, UT3 of
// docs/roadmap/ui-text.md): DATUM's Toggletip and ConsequencePopover, under
// the names the interface has used since they were stand-ins here.
export { HelpTip, type HelpTipProps } from './HelpTip';
export { Consequence, type ConsequenceAction, type ConsequenceConfirm, type ConsequenceProps } from './Consequence';
// DATUM's Dialog, giving the focus back as the interface does (returnFocus.ts).
export { Dialog, type DialogProps } from './Dialog';
// A label row with no <label> in it, such as a count and its (?): DATUM's
// label row (FieldLabel draws it round a <label>), for a line that names no control.
export { FieldLabelRow } from './FieldLabelRow';
export { IconLine } from './IconLine';
// Before adding an icon, or using one again, see what it already means here
// (#1952): a chevron opens and closes what is under it or goes back, and an up
// or down arrow steps to the previous or the next.
export {
  ArrowDown,
  ArrowUp,
  BookOpen,
  Check,
  ChevronDown,
  ChevronLeft,
  CircleMinus,
  CircleX,
  ClipboardCheck,
  FilePlus,
  FileText,
  Folder,
  FolderOpen,
  Info,
  LayoutTemplate,
  // Stop citing (W104, #1380): a link ended, never a deletion.
  LinkBroken,
  Maximize,
  MessagesSquare,
  Minus,
  PanelBottomClose,
  PanelBottomOpen,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
  Plus,
  Shapes,
  Trash,
  TriangleExclamationPoint,
  Workflow,
  X,
} from 'lucide-react';
// The one mark on every command that hands work to the user's own agent
// (#1305): Ask an agent to review…, Ask an agent to challenge…, wherever
// they are offered, setting them apart from what the user does by hand.
export { Bot as AgentIcon } from 'lucide-react';

import sansRegular from '@assurance-forge/datum-fonts/measured/IBMPlexSans-Regular.ttf?url';
import sansSemiBold from '@assurance-forge/datum-fonts/measured/IBMPlexSans-SemiBold.ttf?url';
import monoRegular from '@assurance-forge/datum-fonts/measured/IBMPlexMono-Regular.ttf?url';

/** The measured faces every start downloads, which the layout reads and the canvas draws with. */
export const measuredFontUrls = { sansRegular, sansSemiBold, monoRegular };

/**
 * The two Japanese measured faces, as WOFF2 files the build makes from
 * DATUM's TrueType ones (vite.config.ts): fetched only when the interface is
 * in Japanese or a text needs them (#1124), and their sizes (0 outside a
 * build, where the server says them).
 */
export { japaneseCoverage, japaneseFontUrls, japaneseFontSizes } from 'virtual:af-japanese-faces';

/**
 * The families declared by `@assurance-forge/datum-fonts/measured.css`, in fallback order:
 * names and statements in the sans stack, identifiers in Plex Mono with the
 * sans faces after it for what it lacks (DATUM decision 0027).
 */
export const measuredFamilies = {
  text: "'DATUM Measured Sans', 'DATUM Measured Sans JP'",
  identifier: "'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'",
};
