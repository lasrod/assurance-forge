// The items of the selection's menu: on a right-click, Shift+F10 or the menu key,
// and as the menu bar's Element menu (#1453, MB2). One list, two ways in.

import { challengeable } from '../review/challenges';
import type { DiagramNode, Guidelines, MultiplicityChoices, MultiplicityKind } from '../core/Core';
import { acpGoalItems, acpItems, addItems, awayItems, awaySubItems, challengeItems, challengeSubItems, firstAddItems, moreAddItems, citerNames, heldAddItems, heldReason, reasonPhrase } from './addMenu';
import { moveMenuReason } from '../modules/MoveToModuleDialog';
import { referenceOffered } from '../panels/ReferenceDialog';
import { edgeKey } from '../canvas/draw';
import { AgentIcon, MenuItem, MenuSection, MenuSeparator, Submenu } from '../design';
import type { MessageKey } from '../i18n/messages';
import { shownKeys } from '../canvas/keys';
import { isMac } from '../shell/shortcuts';
import {
  REMOVE, OPEN_ADDRESS, OPEN_NONE, ELEMENT_NOTHING, SHOW_ACP, REMOVE_ACP, REMOVE_ACP_ARGUMENT, REMOVE_LINE, LINK_ACP, MOVE, MOVE_HERE, MOVE_CANCEL, CONNECT,
  CONNECT_CHILD, CITE_EVIDENCE, MOVE_TO_MODULE, SELECT_LINE, UNDEVELOPED, NEW_MODULE, UNINSTANTIATED, ADD_CHOICE, REMOVE_CHOICE, PUBLIC, CONTRACT,
  MULTIPLICITY, MULTIPLICITY_CHOICE, CHALLENGE, DEFEAT, AWAY, MODULE_REFERENCE, ACP, ACP_NODE, ASK_REVIEW, ASK_CHALLENGE, USE_PATTERN, INSTANTIATE,
  ADD_MORE, CHALLENGE_MENU, type AddMenu,
} from './menuItems';
import type { Moving, useMoving } from './useMoving';
import type { OpenItems } from '../shell/openItems';
import type { CaseDocument } from '../document/useDocument';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The words of each ball in the menu. */
const BALL_WORDS: Record<MultiplicityKind | 'none', MessageKey> = {
  none: 'multiplicityNone',
  many: 'multiplicityMany',
  optional: 'multiplicityOptional',
};

/**
 * A line's Multiplicity (W55, pattern plan PT9): a submenu of None, Many and
 * Optional, the ball it carries checked, each refused one saying why. With
 * every one refused, the item alone, saying why. A choice reaches
 * `chooseMenu` through the menu's `onAction`, as every item does: the
 * section's selection only shows the ball it carries.
 */
function multiplicityItem(offered: MultiplicityChoices, t: T) {
  const key = (kind: MultiplicityKind | null) => kind ?? 'none';
  const refused = offered.choices.find((choice) => choice.refusal !== null)?.refusal;
  if (refused && offered.choices.every((choice) => choice.refusal !== null)) {
    return (
      <MenuItem id={MULTIPLICITY} unavailable reason={reasonPhrase(refused, null, t)}>
        {t('multiplicity')}
      </MenuItem>
    );
  }
  return (
    <Submenu id={MULTIPLICITY} label={t('multiplicity')}>
      <MenuSection
        label={t('multiplicity')}
        selection="single"
        selected={[`${MULTIPLICITY_CHOICE}${key(offered.current)}`]}
      >
        {offered.choices.map((choice) => (
          <MenuItem
            key={key(choice.kind)}
            id={`${MULTIPLICITY_CHOICE}${key(choice.kind)}`}
            unavailable={choice.refusal !== null}
            reason={choice.refusal ? reasonPhrase(choice.refusal, null, t) : undefined}
          >
            {t(BALL_WORDS[key(choice.kind)])}
          </MenuItem>
        ))}
      </MenuSection>
    </Submenu>
  );
}

/** The items for the menu open. A function, not a component: DATUM's menus read their items as they are given. */
export function selectionMenuItems({
  addMenu,
  menuNode,
  menuOpen,
  citeOffered,
  nodeGrouped,
  addMoreOffered,
  usePatternShown,
  instantiateShown,
  canvasModuleOffered,
  moving,
  moveMarks,
  connectable,
  childConnectable,
  patternRefusal,
  fileReadOnly,
  editReadOnly,
  agentsReach,
  proposalOpen,
  diagram,
  guidelines,
  t,
}: {
  addMenu: AddMenu | null;
  menuNode: DiagramNode | undefined | null;
  menuOpen: OpenItems | null;
  citeOffered: boolean;
  nodeGrouped: boolean;
  addMoreOffered: boolean;
  usePatternShown: boolean;
  instantiateShown: boolean;
  canvasModuleOffered: boolean;
  moving: Moving | null;
  moveMarks: ReturnType<typeof useMoving>['moveMarks'];
  connectable: ReturnType<typeof useMoving>['connectable'];
  childConnectable: ReturnType<typeof useMoving>['childConnectable'];
  patternRefusal: (goal: string | null) => string | null;
  fileReadOnly: MessageKey | null;
  editReadOnly: string | undefined;
  agentsReach: boolean;
  proposalOpen: string | null;
  diagram: CaseDocument['diagram'];
  guidelines: Guidelines | 'unavailable' | null;
  t: T;
}) {
  return (
    <>
      {menuOpen?.items.map((item) => (
        <MenuItem key={`open-${item.href}`} id={`${OPEN_ADDRESS}${item.href}`} textValue={item.label} note={item.href} noteMono>
          {item.label}
        </MenuItem>
      ))}
      {menuOpen?.none && (
        <MenuItem id={OPEN_NONE} unavailable reason={menuOpen.none}>
          {menuOpen.noneLabel}
        </MenuItem>
      )}
      {/* With what it opens, what a Solution of this case cites from the file (W101, #1380); an away one's evidence is the cited one's. */}
      {citeOffered && <MenuItem id={CITE_EVIDENCE}>{t('citeEvidence')}</MenuItem>}
      {/* Apart from what follows; a read-only menu that asks nothing has nothing after. */}
      {((menuOpen && (menuOpen.items.length > 0 || menuOpen.none)) || citeOffered) && (!addMenu?.reviewOnly || addMenu.askable) && <MenuSeparator />}
      {/* A node's menu groups (#1450): the core kinds first, the rarer additions under Add ▸, the
          challenges under Challenge ▸. The empty canvas's and a line's menus stay as they were. */}
      {addMenu &&
        (nodeGrouped ? firstAddItems : addItems)(addMenu.choices, t)
          .filter((item) => !(addMenu.goalHidden && item.kind === 'goal'))
          .map((item) => <MenuItem key={item.kind} id={item.kind}>{item.label}</MenuItem>)}
      {/* #940: a Goal a declared line refuses, offered unavailable with why. */}
      {addMenu &&
        !moving &&
        heldAddItems(addMenu.choices, t).map((item) => (
          <MenuItem key={`held-${item.kind}`} id={`held-${item.kind}`} unavailable reason={item.reason}>
            {item.label}
          </MenuItem>
        ))}
      {/* GSN's choice, with the elements added (#1576): in a pattern file, on
          any Goal, unavailable until there are Goals below to choose between. */}
      {addMenu?.parent && !moving && addMenu.choice && (
        <MenuItem
          id={ADD_CHOICE}
          unavailable={addMenu.choice.refusal !== null}
          reason={addMenu.choice.refusal ? reasonPhrase(addMenu.choice.refusal, addMenu.about, t) : undefined}
        >
          {t('addChoice')}
        </MenuItem>
      )}
      {nodeGrouped && addMenu && addMoreOffered && (
        <Submenu id={ADD_MORE} label={t('menuAdd')}>
          {moreAddItems(addMenu.choices, t).map((item) => (
            <MenuItem key={item.kind} id={item.kind}>
              {item.label}
            </MenuItem>
          ))}
          {awaySubItems(addMenu.away?.kinds ?? [], t).map((item) => (
            <MenuItem key={`${AWAY}${item.kind}`} id={`${AWAY}${item.kind}`}>
              {item.label}
            </MenuItem>
          ))}
          {referenceOffered(addMenu.away) && (
            <MenuItem key={MODULE_REFERENCE} id={MODULE_REFERENCE}>
              {t('moduleReferenceItem')}
            </MenuItem>
          )}
          {usePatternShown && (
            <MenuItem id={USE_PATTERN} unavailable={patternRefusal(addMenu.parent) !== null} reason={patternRefusal(addMenu.parent) ?? undefined}>
              {t('usePattern')}
            </MenuItem>
          )}
          {instantiateShown && <MenuItem id={INSTANTIATE}>{t('instantiate')}</MenuItem>}
        </Submenu>
      )}
      {!nodeGrouped &&
        (addMenu?.parent || addMenu?.awayParent) &&
        !moving &&
        awayItems(addMenu.away?.kinds ?? [], t).map((item) => (
          <MenuItem key={`${AWAY}${item.kind}`} id={`${AWAY}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {!nodeGrouped && addMenu?.parent && !moving && referenceOffered(addMenu.away) && (
        <MenuItem key={MODULE_REFERENCE} id={MODULE_REFERENCE}>
          {t('addModuleReference')}
        </MenuItem>
      )}
      {/* Where a Goal can be added on the empty canvas, or anything under the Goal: a use builds there (W81). */}
      {!nodeGrouped && addMenu && usePatternShown && (
        <MenuItem id={USE_PATTERN} unavailable={patternRefusal(addMenu.parent) !== null} reason={patternRefusal(addMenu.parent) ?? undefined}>
          {t('usePattern')}
        </MenuItem>
      )}
      {!nodeGrouped && instantiateShown && <MenuItem id={INSTANTIATE}>{t('instantiate')}</MenuItem>}
      {/* The empty canvas leads to a module, beside Use pattern… (#1453, MB2). */}
      {addMenu && !addMenu.parent && !addMenu.line && addMenu.nothing === undefined && canvasModuleOffered && (
        <MenuItem id={NEW_MODULE} unavailable={fileReadOnly !== null} reason={editReadOnly ?? undefined}>
          {t('newModule')}
        </MenuItem>
      )}
      {addMenu?.parent &&
        !moving &&
        (nodeGrouped
          ? firstAddItems(addMenu.choices, t).length > 0 || Boolean(addMenu.choice) || addMoreOffered
          : addItems(addMenu.choices, t).length + awayItems(addMenu.away?.kinds ?? [], t).length + (referenceOffered(addMenu.away) ? 1 : 0) > 0) && <MenuSeparator />}
      {nodeGrouped && addMenu && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat) && (
        <Submenu id={CHALLENGE_MENU} label={t('menuChallenge')}>
          {challengeSubItems(addMenu.challenges ?? [], t).map((item) => (
            <MenuItem key={`${CHALLENGE}${item.kind}`} id={`${CHALLENGE}${item.kind}`}>
              {item.label}
            </MenuItem>
          ))}
          {addMenu.defeat && (
            <MenuItem
              id={DEFEAT}
              unavailable={addMenu.defeat.refusal !== null}
              reason={addMenu.defeat.refusal ? reasonPhrase(addMenu.defeat.refusal, addMenu.about, t) : undefined}
            >
              {t(addMenu.defeat.defeated ? 'clearDefeat' : 'markDefeated')}
            </MenuItem>
          )}
        </Submenu>
      )}
      {!nodeGrouped &&
        addMenu &&
        !moving &&
        challengeItems(addMenu.challenges ?? [], t).map((item) => (
          <MenuItem key={`${CHALLENGE}${item.kind}`} id={`${CHALLENGE}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {/* Defeat follows a challenge (DF6): beside the challenges, and
          unavailable with its reason where it cannot be marked. */}
      {!nodeGrouped && addMenu && (addMenu.parent || addMenu.line) && !moving && addMenu.defeat && (
        <MenuItem
          id={DEFEAT}
          unavailable={addMenu.defeat.refusal !== null}
          reason={addMenu.defeat.refusal ? reasonPhrase(addMenu.defeat.refusal, addMenu.about, t) : undefined}
        >
          {t(addMenu.defeat.defeated ? 'clearDefeat' : 'markDefeated')}
        </MenuItem>
      )}
      {addMenu?.line && !moving && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat) && acpItems(addMenu.acps?.choices ?? [], t).length > 0 && (
        <MenuSeparator />
      )}
      {addMenu?.line &&
        !moving &&
        acpItems(addMenu.acps?.choices ?? [], t).map((item) => (
          <MenuItem key={`${ACP}${item.kind}`} id={`${ACP}${item.kind}`}>
            {item.label}
          </MenuItem>
        ))}
      {addMenu?.line && !moving && acpGoalItems(addMenu.acps?.goals ?? []).length > 0 && (
        <Submenu id={LINK_ACP} label={t('linkAcp')}>
          {acpGoalItems(addMenu.acps?.goals ?? []).map((goal) => (
            <MenuItem key={`${LINK_ACP}${goal.claim}`} id={`${LINK_ACP}${goal.claim}`}>
              {goal.label}
            </MenuItem>
          ))}
        </Submenu>
      )}
      {addMenu?.line && !moving && addMenu.multiplicity && (
        challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || acpGoalItems(addMenu.acps?.goals ?? []).length > 0
      ) && <MenuSeparator />}
      {addMenu?.line && !moving && addMenu.multiplicity && multiplicityItem(addMenu.multiplicity, t)}
      {addMenu?.line && !moving && (addMenu.acpsOn ?? []).length > 0 && (
        challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || addMenu.multiplicity
      ) && <MenuSeparator />}
      {addMenu?.line && !moving && addMenu.acpsOn?.map((acp) => (
        <MenuItem key={acp.claim} id={`${SHOW_ACP}${acp.claim}`}>
          {t('showAcp', { label: acp.label })}
        </MenuItem>
      ))}
      {addMenu?.line && !moving && !addMenu.reviewOnly && (addMenu.acpsOn ?? []).length > 0 && <MenuSeparator />}
      {addMenu?.line &&
        !moving &&
        !addMenu.reviewOnly &&
        (addMenu.acpsOn ?? []).flatMap((acp) => [
          <MenuItem key={`${REMOVE_ACP}${acp.claim}`} id={`${REMOVE_ACP}${acp.claim}`} danger>
            {t('removeAcp', { label: acp.label })}
          </MenuItem>,
          ...(acp.argument !== null
            ? [
                <MenuItem key={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} id={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} danger>
                  {t('removeAcpWithArgument', { label: acp.label, count: acp.argument })}
                </MenuItem>,
              ]
            : []),
          ...(acp.stays
            ? [
                <MenuItem key={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} id={`${REMOVE_ACP_ARGUMENT}${acp.claim}`} unavailable reason={heldReason(acp.stays, t)}>
                  {t('removeAcpWithArgumentStays', { label: acp.label })}
                </MenuItem>,
              ]
            : []),
        ])}
      {addMenu?.line &&
        !moving &&
        addMenu.removable &&
        (addMenu.acpsOn ?? []).length === 0 &&
        (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || acpItems(addMenu.acps?.choices ?? [], t).length > 0 || addMenu.multiplicity) && <MenuSeparator />}
      {addMenu?.line && !moving && addMenu.removable && (
        <MenuItem id={REMOVE_LINE} danger shortcut={t('removeKey')}>
          {t('removeLine')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.acpNode && <MenuItem id={ACP_NODE}>{t('addAcp')}</MenuItem>}
      {addMenu?.parent && !moving && (challengeItems(addMenu.challenges ?? [], t).length > 0 || addMenu.defeat || addMenu.acpNode) && <MenuSeparator />}
      {addMenu?.parent && !moving && addMenu.undeveloped && (
        <MenuItem id={UNDEVELOPED}>{t(addMenu.undeveloped.marked ? 'clearUndeveloped' : 'markUndeveloped')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.contract && (
        <MenuItem id={CONTRACT}>{t(addMenu.contract.marked ? 'clearSupportedByContract' : 'markSupportedByContract')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.uninstantiated && (
        <MenuItem id={UNINSTANTIATED}>{t(addMenu.uninstantiated.marked ? 'clearUninstantiated' : 'markUninstantiated')}</MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.public && (
        <MenuItem
          id={PUBLIC}
          unavailable={addMenu.public.refusal !== null}
          reason={addMenu.public.refusal ? reasonPhrase(addMenu.public.refusal, addMenu.about, t, citerNames(addMenu.public.citedBy, t)) : undefined}
        >
          {t(addMenu.public.isPublic ? 'clearPublic' : 'makePublic')}
        </MenuItem>
      )}
      {/* The line that places the node's row, with its key (#1291); a root has none.
          It starts the group of the node's place under its parent, apart from
          the marks before it. */}
      {addMenu?.parent &&
        !moving &&
        Boolean(addMenu.rowLine) &&
        (addMenu.undeveloped || addMenu.contract || addMenu.uninstantiated || addMenu.public) && <MenuSeparator />}
      {addMenu?.parent && !moving && Boolean(addMenu.rowLine) && (
        <MenuItem id={SELECT_LINE} shortcut={shownKeys('line', isMac())[0]}>
          {t('selectLine')}
        </MenuItem>
      )}
      {/* A choice is not moved, connected or reviewed: it is the
          reasoning of the lines below its Goal (AF-EDIT-114). */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && <MenuItem id={MOVE}>{t('move')}</MenuItem>}
      {/* W105 (#1359): into another module, in a case of several; why not, where it cannot be. */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.moduleMove && (
        <MenuItem
          id={MOVE_TO_MODULE}
          unavailable={moveMenuReason(addMenu.moduleMove, addMenu.about, t, reasonPhrase) !== null}
          reason={moveMenuReason(addMenu.moduleMove, addMenu.about, t, reasonPhrase) ?? undefined}
          data-testid="move-to-module-item"
        >
          {t('moveToModule')}
        </MenuItem>
      )}
      {/* Offered only where W47 may allow it: not on a Strategy, a
          node of no known kind or a challenger; under none, its first
          parent (#1324). */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && connectable(addMenu.parent) && (
        <MenuItem id={CONNECT}>{t(connectable(addMenu.parent) === 'first' ? 'connectParent' : 'connect')}</MenuItem>
      )}
      {/* From the parent's side (W96; #1324): a Goal or a Strategy of this case. */}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && childConnectable(addMenu.parent) && <MenuItem id={CONNECT_CHILD}>{t('connectChild')}</MenuItem>}
      {/* Offered while an agent can be reached (DL16), as the MCP menu is. */}
      {addMenu?.parent && !moving && (!addMenu.reviewOnly || addMenu.askable) && agentsReach && !proposalOpen && menuNode?.kind !== 'neutral' && menuNode?.kind !== 'choice' && (
        <MenuItem id={ASK_REVIEW} icon={<AgentIcon aria-hidden="true" />} textValue={t('askReview')}>
          {t('askReview')}
        </MenuItem>
      )}
      {/* Ask an agent to challenge…, where Ask an agent to review… is (CR3), on a
          node whose profile has SU.1: a claim, strategy, evidence, assumption,
          justification or context of this case, never a counter goal (CR6, #1024). */}
      {addMenu?.parent && !moving && (!addMenu.reviewOnly || addMenu.askable) && agentsReach && !proposalOpen && menuNode && challengeable(menuNode, diagram?.diagram.edges ?? [], guidelines && guidelines !== 'unavailable' ? guidelines.profiles : null) && (
        <MenuItem id={ASK_CHALLENGE} icon={<AgentIcon aria-hidden="true" />} textValue={t('askChallenge')}>
          {t('askChallenge')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && addMenu.about === 'choice' && addMenu.choiceRemoval && (
        <MenuItem
          id={REMOVE_CHOICE}
          danger
          unavailable={addMenu.choiceRemoval.refusal !== null}
          reason={addMenu.choiceRemoval.refusal ? reasonPhrase(addMenu.choiceRemoval.refusal, 'choice', t) : undefined}
        >
          {t('removeChoice')}
        </MenuItem>
      )}
      {addMenu?.parent && !moving && !addMenu.reviewOnly && addMenu.about !== 'choice' && (
        <MenuItem id={REMOVE} danger shortcut={t('removeKey')}>
          {t('remove')}
        </MenuItem>
      )}
      {addMenu &&
        moving &&
        (addMenu.line
          ? moveMarks?.lines?.has(edgeKey(addMenu.line))
          : addMenu.parent
            ? moveMarks?.allowed.has(addMenu.parent)
            : moving.targets.canvas === null) && (
        <MenuItem id={MOVE_HERE}>
          {t(moving.connect === 'child' ? 'connectChildHere' : moving.connect ? 'connectHere' : addMenu.parent || addMenu.line ? 'moveHere' : 'moveToTop', { identifier: moving.identifier })}
        </MenuItem>
      )}
      {addMenu && moving && <MenuItem id={MOVE_CANCEL}>{t(moving.connect ? 'connectCancel' : 'moveCancel')}</MenuItem>}
      {/* The Element menu for a selection that offers nothing, saying why. */}
      {addMenu?.nothing !== undefined && (
        <MenuItem id={ELEMENT_NOTHING} unavailable reason={addMenu.nothing ?? undefined}>
          {t('elementNothing')}
        </MenuItem>
      )}
    </>
  );
}
