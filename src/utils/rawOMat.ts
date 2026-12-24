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
