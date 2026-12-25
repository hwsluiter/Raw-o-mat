// Raw-o-mat: small switches that set this build apart from RapidRAW, kept in one
// place so that updates from the original touch as little as possible.
import i18n from 'i18next';

export const APP_NAME = 'Raw-o-mat';

// The update check asks for RapidRAW's releases. Installing one of them would
// replace this build, so the check stays off.
export const UPDATE_CHECK_ENABLED = false;

const GERMAN_KEY_NAMES: Record<string, string> = {
  Ctrl: 'Strg',
  Shift: 'Umschalt',
  Space: 'Leertaste',
  Delete: 'Entf',
  Enter: 'Eingabe',
  Home: 'Pos1',
  End: 'Ende',
  Insert: 'Einfg',
  PageUp: 'Bild auf',
  PageDown: 'Bild ab',
};

// Key names as they are printed on a German keyboard. For display only.
export const localKeyName = (name: string): string =>
  i18n.language?.startsWith('de') ? (GERMAN_KEY_NAMES[name] ?? name) : name;

export interface BuildInfo {
  builtAt: string;
  commit: string;
  branch: string;
  modified: boolean;
  pullRequests: number[];
}

declare const __RAWOMAT_BUILD__: BuildInfo | undefined;

// Filled in by vite.config.mjs (bau-info.mjs) when the interface is built.
export const BUILD_INFO: BuildInfo | null = typeof __RAWOMAT_BUILD__ === 'undefined' ? null : __RAWOMAT_BUILD__;

// 1,2,3,5 -> "1–3, 5"
export const formatNumberRanges = (numbers: number[]): string => {
  const parts: string[] = [];
  for (let i = 0; i < numbers.length; i++) {
    let j = i;
    while (j + 1 < numbers.length && numbers[j + 1] === numbers[j] + 1) j++;
    parts.push(
      j === i ? `${numbers[i]}` : j === i + 1 ? `${numbers[i]}, ${numbers[j]}` : `${numbers[i]}–${numbers[j]}`,
    );
    i = j;
  }
  return parts.join(', ');
};

export const formatBuildTime = (iso: string): string => {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '';
  return d.toLocaleString(i18n.language || 'de', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
};
