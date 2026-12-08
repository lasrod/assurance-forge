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
  ContextMenu,
  DatumRoot,
  Field,
  ListBox,
  Menu,
  MenuBar,
  MenuBarMenu,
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
// The toggletip and the popup at a control (UT2, UT3 of
// docs/roadmap/ui-text.md): DATUM's Toggletip and ConsequencePopover, under
// the names the interface has used since they were stand-ins here.
export { HelpTip, type HelpTipProps } from './HelpTip';
export { Consequence, type ConsequenceAction, type ConsequenceConfirm, type ConsequenceProps } from './Consequence';
// Until DATUM has a multi-line field with a toggletip: its label line, as DATUM's Field draws it.
export { FieldLabelRow } from './FieldLabelRow';
// Until DATUM has an action beside a status message, and a reason on an
// unavailable Button and Checkbox: their stand-ins (UT3, UT4). Button and
// Checkbox are DATUM's, with the reason added.
export { StatusAction } from './StatusAction';
export { Button, Checkbox, type ButtonProps, type CheckboxProps } from './Unavailable';
// Until DATUM's Dialog has a toggletip by its title (UT2): DATUM's Dialog,
// with the toggletip drawn there but outside the title, so it is not part of
// the dialog's name.
export { Dialog, type DialogProps } from './Dialog';
// Until DATUM has a menu item that says why it is unavailable when it is
// chosen (UT5): DATUM's MenuItem, with the reason added.
export { MenuItem, type MenuItemProps } from './MenuItem';
export {
  Check,
  CircleHelp,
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
  X,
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
