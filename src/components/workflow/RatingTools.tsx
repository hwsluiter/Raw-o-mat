import clsx from 'clsx';
import { CircleOff } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useLibraryActions } from '../../hooks/useLibraryActions';
import { useShortcuts } from '../../hooks/useShortcuts';
import { useLibraryStore } from '../../store/useLibraryStore';
import { useEditorStore } from '../../store/useEditorStore';
import { COLOR_LABELS } from '../../utils/adjustments';
import type { ShortcutAction } from '../../utils/keyboardUtils';
import { useWT } from './WfModal';
import { openFiling } from './FilingMenu';
import { activeProfile, useWorkflowStore } from './workflowStore';

/**
 * Tooltip text for a star: shortcut first, then what the move does with RAW
 * and JPG for this rating (from the rule table of the active profile).
 */
export function useRuleTooltip() {
  const wt = useWT();
  const { t } = useTranslation();
  const shortcut = useShortcuts();
  const profile = activeProfile(useWorkflowStore((s) => s.config));
  return (rating: number) => {
    const keys = shortcut(`rate_${rating}` as ShortcutAction)['data-shortcut'];
    const base = t('ui.bottomBar.tooltips.rateStars', { count: rating });
    const rule = profile?.rules.find((r) => r.rating === rating);
    const parts = [keys ? `[${keys}]` : null, base];
    if (rule) parts.push(wt('rules.tooltip', { raw: wt(`dest.${rule.raw}`), jpg: wt(`dest.${rule.jpg}`) }));
    return parts.filter(Boolean).join(' · ');
  };
}

const COLOR_ACTIONS: Record<string, ShortcutAction> = {
  red: 'color_label_red',
  yellow: 'color_label_yellow',
  green: 'color_label_green',
  blue: 'color_label_blue',
  purple: 'color_label_purple',
};

function currentColor(): string | null {
  const { imageList, libraryActivePath } = useLibraryStore.getState();
  const path = libraryActivePath ?? useEditorStore.getState().selectedImage?.path;
  const img = imageList.find((i) => i.path === path);
  const tag = img?.tags?.find((x) => x.startsWith('color:'));
  return tag ? tag.slice(6) : null;
}

/** Colour labels as clickable buttons, like the stars. They no longer steer filing. */
export function ColorLabelButtons({ disabled }: { disabled?: boolean }) {
  const wt = useWT();
  const { t } = useTranslation();
  const shortcut = useShortcuts();
  const { handleSetColorLabel } = useLibraryActions();
  // re-render on selection or tag changes
  useLibraryStore((s) => s.imageList);
  useLibraryStore((s) => s.libraryActivePath);
  const active = currentColor();
  const label = (name: string) => {
    const keys = shortcut(COLOR_ACTIONS[name])['data-shortcut'];
    const colorName = (t as any)(`library.colors.${name}`, { defaultValue: name }) as string;
    return [keys ? `[${keys}]` : null, colorName, wt('rules.colorNoEffect')].filter(Boolean).join(' · ');
  };
  return (
    <div className={clsx('flex items-center gap-1.5', disabled && 'opacity-40 cursor-not-allowed')}>
      {COLOR_LABELS.map((c) => (
        <button
          key={c.name}
          disabled={disabled}
          className={clsx(
            'w-4 h-4 rounded-full transition-transform hover:scale-110 disabled:hover:scale-100',
            active === c.name ? 'ring-2 ring-offset-1 ring-offset-bg-secondary ring-text-primary' : 'opacity-70',
          )}
          style={{ backgroundColor: c.color }}
          data-tooltip={label(c.name)}
          onClick={() => handleSetColorLabel(active === c.name ? null : c.name)}
        />
      ))}
      <button
        disabled={disabled}
        className="text-text-secondary hover:text-text-primary"
        data-tooltip={[shortcut('color_label_none')['data-shortcut'] ? `[${shortcut('color_label_none')['data-shortcut']}]` : null, wt('rules.colorNone')]
          .filter(Boolean)
          .join(' · ')}
        onClick={() => handleSetColorLabel(null)}
      >
        <CircleOff size={14} />
      </button>
    </div>
  );
}

/** S, E and P buttons in the rating bar. */
export function FilingButtons({ disabled }: { disabled?: boolean }) {
  const wt = useWT();
  return (
    <div className="flex items-center gap-1">
      {(['S', 'E', 'P'] as const).map((k) => (
        <button
          key={k}
          disabled={disabled}
          className="w-6 h-6 rounded-md text-xs font-semibold text-text-secondary hover:bg-surface hover:text-text-primary disabled:opacity-40"
          data-tooltip={wt(`filing.tooltip${k}`)}
          onClick={() => openFiling(k)}
        >
          {k}
        </button>
      ))}
    </div>
  );
}
