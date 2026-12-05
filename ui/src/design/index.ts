// The one place the interface imports DATUM.
//
// DATUM is private and installed from tarballs packed locally
// (scripts/pack-datum.mjs). Keeping every DATUM import here means a plain
// replacement, for builds without DATUM, has one module to stand in for.
// The icons DATUM leaves to each product come from lucide-react, here too.

import './styles.css';

export {
  Button,
  Checkbox,
  ContextMenu,
  DatumRoot,
  Dialog,
  Field,
  ListBox,
  Menu,
  MenuBar,
  MenuBarMenu,
  MenuItem,
  MenuSection,
  MenuSeparator,
  Notice,
  ProgressBar,
  PropertyGrid,
  PropertyRow,
  QuantityField,
  ReferenceLink,
  Section,
  SegmentedControl,
  Select,
  Submenu,
  Status,
  StatusBar,
  StatusBarSpacer,
  Table,
  Toolbar,
  ToolbarGroup,
  ToolbarSpacer,
  Tooltip,
  Tree,
  Workspace,
  useContextMenu,
} from '@assurance-forge/datum-react';
export type {
  ContextMenuSource,
  QuantityDef,
  SelectItem,
  SelectOption,
  TableColumn,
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
// Until DATUM has a tooltip anchored at a rectangle: its stand-in.
export { AnchoredTooltip, type AnchorRect } from './AnchoredTooltip';
export {
  Check,
  ChevronDown,
  ChevronLeft,
  ChevronUp,
  CircleMinus,
  CircleX,
  FilePlus,
  FileText,
  FolderOpen,
  Info,
  Maximize,
  Minus,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
  Plus,
  Trash2,
  TriangleAlert,
} from 'lucide-react';

import sansRegular from '@assurance-forge/datum-fonts/measured/IBMPlexSans-Regular.ttf?url';
import sansSemiBold from '@assurance-forge/datum-fonts/measured/IBMPlexSans-SemiBold.ttf?url';
import japaneseRegular from '@assurance-forge/datum-fonts/measured/IBMPlexSansJP-Regular.ttf?url';
import japaneseSemiBold from '@assurance-forge/datum-fonts/measured/IBMPlexSansJP-SemiBold.ttf?url';
import monoRegular from '@assurance-forge/datum-fonts/measured/IBMPlexMono-Regular.ttf?url';

/** The measured faces' files, which the layout reads and the canvas draws with. */
export const measuredFontUrls = { sansRegular, sansSemiBold, japaneseRegular, japaneseSemiBold, monoRegular };

/**
 * The families declared by `@assurance-forge/datum-fonts/measured.css`, in fallback order:
 * names and statements in the sans stack, identifiers in Plex Mono with the
 * sans faces after it for what it lacks (DATUM decision 0027).
 */
export const measuredFamilies = {
  text: "'DATUM Measured Sans', 'DATUM Measured Sans JP'",
  identifier: "'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'",
};
