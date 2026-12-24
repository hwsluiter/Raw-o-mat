// Raw-o-mat additions to the presets panel, kept apart from PresetsPanel.tsx so
// that updates from RapidRAW touch as little as possible.
import { createContext } from 'react';

const THUMBNAILS_KEY = 'rawomat.presetThumbnails';

export const loadPresetThumbnails = (): boolean => {
  try {
    return localStorage.getItem(THUMBNAILS_KEY) !== 'off';
  } catch {
    return true;
  }
};

export const savePresetThumbnails = (on: boolean) => {
  try {
    localStorage.setItem(THUMBNAILS_KEY, on ? 'on' : 'off');
  } catch {
    // The switch still works for this session.
  }
};

export const PresetThumbnailsContext = createContext(true);

// Ids of the presets that are on the picture, so their rows can be marked.
export const AppliedPresetContext = createContext<ReadonlySet<string>>(new Set());

// A preview that fails because the picture is still loading is tried again
// this often before the list gives up.
export const PREVIEW_RETRY_LIMIT = 40;
export const PREVIEW_RETRY_DELAY_MS = 300;

const sameValue = (a: unknown, b: unknown): boolean => {
  if (a === b) return true;
  if (typeof a === 'number' && typeof b === 'number') return Math.abs(a - b) < 1e-6;
  if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const keysA = Object.keys(a as object);
  const keysB = Object.keys(b as object);
  if (keysA.length !== keysB.length) return false;
  const [objA, objB] = [a as Record<string, unknown>, b as Record<string, unknown>];
  return keysA.every((key) => sameValue(objA[key], objB[key]));
};

const comparedKeys = (patch: Record<string, unknown>) => Object.keys(patch).filter((key) => key !== 'masks');

export const presetMatches = (patch: Record<string, unknown>, adjustments: Record<string, unknown>): boolean => {
  const keys = comparedKeys(patch);
  return keys.length > 0 && keys.every((key) => sameValue(patch[key], adjustments[key]));
};

interface PresetLike {
  id: string;
}

// The presets whose values the picture carries right now. Of several that fit,
// those that set the most values win; presets with identical values all count.
// A preset that changes nothing against `neutral` (an untouched picture) never
// counts, or it would mark every new picture.
export const findMatchingPresetIds = <P extends PresetLike>(
  presets: Array<P>,
  patchOf: (preset: P) => Record<string, unknown>,
  adjustments: Record<string, unknown>,
  neutral: Record<string, unknown>,
): Array<string> => {
  let best: Array<string> = [];
  let bestSize = 0;
  for (const preset of presets) {
    const patch = patchOf(preset);
    const size = comparedKeys(patch).length;
    if (size < bestSize || !presetMatches(patch, adjustments) || presetMatches(patch, neutral)) continue;
    if (size > bestSize) {
      best = [];
      bestSize = size;
    }
    best.push(preset.id);
  }
  return best;
};

// Values that take a preset off again when no earlier state is known.
export const presetRemovalPatch = (
  patch: Record<string, unknown>,
  defaults: Record<string, unknown>,
): Record<string, unknown> => Object.fromEntries(comparedKeys(patch).map((key) => [key, defaults[key]]));
