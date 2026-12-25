// Raw-o-mat usage counter: counts how often sliders, buttons, sections, presets,
// keys and X-Touch controls are used. The counts stay in a local file
// (`nutzung.json` in the app data) and are never sent anywhere.
import { useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  MIDI_ACTION_EVENT,
  MIDI_ADJUST_EVENT,
  MIDI_MODULE_EVENT,
  MIDI_RESET_EVENT,
  MIDI_TOGGLE_EVENT,
} from '../../utils/midiMap';

export const USAGE_KINDS = ['regler', 'knopf', 'abschnitt', 'bildstil', 'taste', 'xtouch'] as const;
export type UsageKind = (typeof USAGE_KINDS)[number];

export interface UsageData {
  version: 1;
  enabled: boolean;
  since: string;
  days: Record<string, Record<string, number>>;
  pairs: Record<string, number>;
}

export interface UsageRow {
  kind: UsageKind;
  where: string;
  name: string;
  count: number;
}

const SEPARATOR = '|';
const PAIR_SEPARATOR = ' >> ';
const SAVE_INTERVAL_MS = 15000;
const PAIR_WINDOW_MS = 120000;
const DOUBLE_EVENT_MS = 60;
const BURST_MS = 1500;
const MAX_NAME_LENGTH = 60;
const CLICKABLE =
  'button, a, label, select, summary, input[type="checkbox"], input[type="radio"], [role="button"], [role="tab"], [role="menuitem"], [role="option"], [role="switch"], [role="checkbox"], [data-tooltip]';
const SECTION = '[data-tool-id], [data-usage-section]';

const today = () => new Date().toLocaleDateString('sv');
const emptyData = (): UsageData => ({ version: 1, enabled: true, since: today(), days: {}, pairs: {} });

let data = emptyData();
let dirty = false;
let lastKey = '';
let lastTime = 0;
const lastByKey = new Map<string, number>();

const addCounts = (target: Record<string, number>, source: Record<string, number>) => {
  for (const [key, count] of Object.entries(source)) target[key] = (target[key] ?? 0) + count;
};

const save = () => {
  if (!dirty) return;
  dirty = false;
  invoke('workflow_usage_save', { data }).catch(() => {
    dirty = true;
  });
};

const load = async () => {
  const stored = await invoke<UsageData | null>('workflow_usage_load');
  if (!stored || stored.version !== 1) return;
  const early = data;
  data = { ...emptyData(), ...stored };
  for (const [day, counts] of Object.entries(early.days)) addCounts((data.days[day] ??= {}), counts);
  addCounts(data.pairs, early.pairs);
};

const clean = (text: string | null | undefined) => (text ?? '').replace(/\s+/g, ' ').trim().slice(0, MAX_NAME_LENGTH);

/** One use of a control. `quietMs`: repeats of the same control within this time count once. */
const count = (kind: UsageKind, where: string, name: string, quietMs = DOUBLE_EVENT_MS) => {
  if (!data.enabled || !name) return;
  const key = [kind, where, name].join(SEPARATOR);
  const now = Date.now();
  const previous = lastByKey.get(key) ?? 0;
  lastByKey.set(key, now);
  if (now - previous < quietMs) return;
  const day = (data.days[today()] ??= {});
  day[key] = (day[key] ?? 0) + 1;
  if (lastKey && lastKey !== key && now - lastTime < PAIR_WINDOW_MS) {
    const pair = lastKey + PAIR_SEPARATOR + key;
    data.pairs[pair] = (data.pairs[pair] ?? 0) + 1;
  }
  lastKey = key;
  lastTime = now;
  dirty = true;
};

const sectionName = (section: Element | null) =>
  clean(section?.getAttribute('data-tool-id') ?? section?.getAttribute('data-usage-section'));

const whereOf = (element: Element) => {
  const section = element.closest(SECTION);
  if (section) {
    const outer = section.parentElement?.closest(SECTION);
    return [sectionName(outer ?? null), sectionName(section)].filter(Boolean).join(' / ');
  }
  const dialog = element.closest('[role="dialog"]');
  if (dialog) return clean(dialog.querySelector('h2')?.textContent);
  return element.closest('[role="menu"]') ? 'Menü' : '';
};

const FILE_OR_FOLDER = /[\\/]|\.[a-z0-9]{2,5}$/i;

const nameOf = (element: Element) => {
  const name = clean(
    element.getAttribute('aria-label') ||
      element.getAttribute('data-tooltip') ||
      element.getAttribute('title') ||
      element.textContent ||
      element.querySelector('img')?.getAttribute('alt'),
  );
  if (!name) return '(ohne Namen)';
  return FILE_OR_FOLDER.test(name) ? '(Datei oder Ordner)' : name;
};

const NON_TEXT_INPUTS = ['checkbox', 'radio', 'range', 'button'];

const isTextField = (target: EventTarget | null) =>
  target instanceof HTMLElement &&
  (target.isContentEditable ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    (target instanceof HTMLInputElement && !NON_TEXT_INPUTS.includes(target.type)));

const MODIFIER_KEYS = ['Control', 'Shift', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Dead', 'Unidentified'];

const keyName = (event: KeyboardEvent) => {
  const key = event.key === ' ' ? 'Leertaste' : event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [event.ctrlKey && 'Strg', event.altKey && 'Alt', event.shiftKey && 'Umschalt', event.metaKey && 'Win', key]
    .filter(Boolean)
    .join('+');
};

const onPointerDown = (event: PointerEvent) => {
  const slider = (event.target as Element | null)?.closest?.('[data-usage-slider]');
  if (slider) count('regler', whereOf(slider), clean(slider.getAttribute('data-usage-slider')));
};

const onWheel = (event: WheelEvent) => {
  const slider = (event.target as Element | null)?.closest?.('[data-usage-slider]');
  if (slider) count('regler', whereOf(slider), clean(slider.getAttribute('data-usage-slider')), BURST_MS);
};

const onClick = (event: MouseEvent) => {
  const target = event.target as Element | null;
  if (!target?.closest || target.closest('[data-usage-slider]')) return;
  const preset = target.closest('[data-usage-preset]');
  if (preset) {
    count('bildstil', '', clean(preset.getAttribute('data-usage-preset')));
    return;
  }
  const clicked = target.closest(CLICKABLE);
  const control = clicked instanceof HTMLInputElement ? (clicked.labels?.[0] ?? clicked) : clicked;
  if (control) {
    count('knopf', whereOf(control), nameOf(control));
    return;
  }
  const section = target.closest(SECTION);
  if (section?.firstElementChild?.contains(target)) {
    const outer = section.parentElement?.closest(SECTION);
    count('abschnitt', sectionName(outer ?? null), sectionName(section));
  }
};

const onKeyDown = (event: KeyboardEvent) => {
  if (event.repeat || MODIFIER_KEYS.includes(event.key)) return;
  if (!event.isTrusted) {
    count('xtouch', 'Taste', event.code, BURST_MS);
    return;
  }
  if (!isTextField(event.target)) count('taste', '', keyName(event));
};

const detailOf = (event: Event) => (event as CustomEvent).detail;

const MIDI_LISTENERS: [string, (event: Event) => void][] = [
  [MIDI_ACTION_EVENT, (event) => count('xtouch', 'Aktion', String(detailOf(event)), BURST_MS)],
  [MIDI_ADJUST_EVENT, (event) => count('xtouch', 'Drehen', String(detailOf(event)?.key), BURST_MS)],
  [MIDI_RESET_EVENT, (event) => count('xtouch', 'Zurücksetzen', String(detailOf(event)))],
  [MIDI_TOGGLE_EVENT, (event) => count('xtouch', 'Schalter', String(detailOf(event)))],
  [
    MIDI_MODULE_EVENT,
    (event) => {
      const { action, tool, section } = detailOf(event) ?? {};
      count('xtouch', action === 'toggle' ? 'Modul ein/aus' : 'Modul wählen', String(tool ?? section));
    },
  ],
];

/** Counts every use of the interface while the window is open. Mounted once. */
export function useUsageTracking() {
  useEffect(() => {
    load().catch(() => {});
    const options = { capture: true, passive: true };
    window.addEventListener('pointerdown', onPointerDown, options);
    window.addEventListener('wheel', onWheel, options);
    window.addEventListener('click', onClick, options);
    window.addEventListener('keydown', onKeyDown, options);
    for (const [name, listener] of MIDI_LISTENERS) window.addEventListener(name, listener);
    window.addEventListener('blur', save);
    window.addEventListener('pagehide', save);
    const timer = setInterval(save, SAVE_INTERVAL_MS);
    return () => {
      window.removeEventListener('pointerdown', onPointerDown, options);
      window.removeEventListener('wheel', onWheel, options);
      window.removeEventListener('click', onClick, options);
      window.removeEventListener('keydown', onKeyDown, options);
      for (const [name, listener] of MIDI_LISTENERS) window.removeEventListener(name, listener);
      window.removeEventListener('blur', save);
      window.removeEventListener('pagehide', save);
      clearInterval(timer);
      save();
    };
  }, []);
}

const splitKey = (key: string) => {
  const [kind, where, ...name] = key.split(SEPARATOR);
  return { kind: kind as UsageKind, where, name: name.join(SEPARATOR) };
};

export const usage = {
  enabled: () => data.enabled,
  since: () => data.since,
  path: () => invoke<string>('workflow_usage_path'),
  setEnabled: (enabled: boolean) => {
    data.enabled = enabled;
    dirty = true;
    save();
  },
  reset: () => {
    data = { ...emptyData(), enabled: data.enabled };
    lastKey = '';
    dirty = true;
    save();
  },
  /** All controls with their total count, most used first. */
  rows: (): UsageRow[] => {
    const totals: Record<string, number> = {};
    for (const counts of Object.values(data.days)) addCounts(totals, counts);
    return Object.entries(totals)
      .map(([key, total]) => ({ ...splitKey(key), count: total }))
      .sort((a, b) => b.count - a.count);
  },
  /** Controls used right after one another, most frequent first. */
  pairs: () =>
    Object.entries(data.pairs)
      .map(([pair, total]) => {
        const [from, to] = pair.split(PAIR_SEPARATOR);
        return { from: splitKey(from), to: splitKey(to), count: total };
      })
      .sort((a, b) => b.count - a.count),
};
