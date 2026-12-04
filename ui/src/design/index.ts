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
} from '@datum-ui/react';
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
} from '@datum-ui/react';
export { watchCanvasStyle, type CanvasStyle } from '@datum-ui/charts';
// Until DATUM has a tooltip anchored at a rectangle: its stand-in.
export { AnchoredTooltip, type AnchorRect } from './AnchoredTooltip';
// Until DATUM has a notice at the window's corner: its stand-in.
export { Notice, type NoticeAction } from './Notice';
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

import sansRegular from '@datum-ui/fonts/measured/IBMPlexSans-Regular.ttf?url';
import sansSemiBold from '@datum-ui/fonts/measured/IBMPlexSans-SemiBold.ttf?url';
import japaneseRegular from '@datum-ui/fonts/measured/IBMPlexSansJP-Regular.ttf?url';
import japaneseSemiBold from '@datum-ui/fonts/measured/IBMPlexSansJP-SemiBold.ttf?url';
import monoRegular from '@datum-ui/fonts/measured/IBMPlexMono-Regular.ttf?url';

/** The measured faces' files, which the layout reads and the canvas draws with. */
export const measuredFontUrls = { sansRegular, sansSemiBold, japaneseRegular, japaneseSemiBold, monoRegular };

/**
 * The families declared by `@datum-ui/fonts/measured.css`, in fallback order:
 * names and statements in the sans stack, identifiers in Plex Mono with the
 * sans faces after it for what it lacks (DATUM decision 0027).
 */
export const measuredFamilies = {
  text: "'DATUM Measured Sans', 'DATUM Measured Sans JP'",
  identifier: "'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'",
};
