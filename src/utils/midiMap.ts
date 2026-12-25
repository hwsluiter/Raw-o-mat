// Raw-o-mat: Behringer X-Touch Mini mapping (standard mode, factory layout).
// Layer A: encoders CC1-8, encoder push notes 0-7, buttons notes 8-23.
// Layer B: encoders CC11-18, encoder push notes 24-31, buttons notes 32-47.
// The mapping mirrors the user's darktable setup; see docs/raw-o-mat/x-touch-mini.md.

import type { ShortcutAction } from './keyboardUtils';

export const MIDI_ACTION_EVENT = 'rawomat-action';

export interface MidiMessage {
  status: number;
  data1: number;
  data2: number;
}

export type MidiBinding = { kind: 'action'; action: ShortcutAction } | { kind: 'key'; code: string };

export const NOTE_BINDINGS: Record<number, MidiBinding> = {
  // Layer B, push on encoder 1
  24: { kind: 'action', action: 'open_image' },
  // Layer B, upper button row: 1-5 stars, 0 stars, reject
  32: { kind: 'action', action: 'rate_1' },
  33: { kind: 'action', action: 'rate_2' },
  34: { kind: 'action', action: 'rate_3' },
  35: { kind: 'action', action: 'rate_4' },
  36: { kind: 'action', action: 'rate_5' },
  37: { kind: 'action', action: 'rate_0' },
  38: { kind: 'action', action: 'toggle_reject' },
  // Layer B, lower button row: colour labels
  40: { kind: 'action', action: 'color_label_red' },
  41: { kind: 'action', action: 'color_label_yellow' },
  42: { kind: 'action', action: 'color_label_green' },
  43: { kind: 'action', action: 'color_label_blue' },
  44: { kind: 'action', action: 'color_label_purple' },
  45: { kind: 'action', action: 'color_label_none' },
};

// Encoders that step through something: [binding for turning left, binding for turning right].
export const ENCODER_STEP_BINDINGS: Record<number, [MidiBinding, MidiBinding]> = {
  // Layer B, encoder 1: previous / next image
  11: [
    { kind: 'key', code: 'ArrowLeft' },
    { kind: 'key', code: 'ArrowRight' },
  ],
};

type EncoderMode = 'absolute' | 'twosComplement' | 'offset';

// Encoders either report their absolute position (0-127) or relative steps
// (two's complement: 1 = +1, 127 = -1; offset: 65 = +1, 63 = -1), depending on
// how the device is configured. The mode is inferred from the first messages.
export class EncoderDecoder {
  private mode: EncoderMode | null = null;
  private last = new Map<number, number>();

  /** The host moved the encoder's position itself (LED ring feedback): continue from there. */
  sync(controller: number, value: number) {
    this.last.set(controller, value);
  }

  /** Whether encoders report absolute positions, so the LED ring can show a value. */
  get absolute(): boolean {
    return this.mode !== 'twosComplement' && this.mode !== 'offset';
  }

  delta(controller: number, value: number): number {
    const previous = this.last.get(controller);
    this.last.set(controller, value);

    if (this.mode === null) {
      if (previous === undefined) return 0;
      const nearEdge = value < 9 || value > 119;
      const nearCentre = value > 56 && value < 72;
      if (!nearEdge && !nearCentre) this.mode = 'absolute';
      else if (Math.abs(value - previous) > 100) this.mode = 'twosComplement';
      else if (value === previous && value !== 0 && value !== 127) {
        this.mode = nearEdge ? 'twosComplement' : 'offset';
      } else if (Math.abs(value - previous) === 1) this.mode = 'absolute';
      else if (nearCentre && value !== 64) this.mode = 'offset';
      else return 0;
    }

    switch (this.mode) {
      case 'twosComplement':
        return value < 64 ? value : value - 128;
      case 'offset':
        return value - 64;
      default:
        if (previous === undefined) return 0;
        if (value === previous) return value === 127 ? 1 : value === 0 ? -1 : 0;
        return value - previous;
    }
  }
}

// ---------------------------------------------------------------------------
// Layer A: a button picks a module, the eight encoders then drive its sliders.
// ---------------------------------------------------------------------------

export const MIDI_ADJUST_EVENT = 'rawomat-adjust';
export const MIDI_TOGGLE_EVENT = 'rawomat-toggle';

export interface KnobTarget {
  key: string;
  step: number;
  min: number;
  max: number;
}

export interface MidiAdjustDetail extends KnobTarget {
  delta: number;
}

export type MidiToggle = 'lensCorrection';

// Layer A module buttons: first press selects (opens the module), a press on the
// selected module switches it on or off like darktable's power button.
export const MIDI_MODULE_EVENT = 'rawomat-module';
// Encoder push: one slider back to its default, like a double click on it.
export const MIDI_RESET_EVENT = 'rawomat-reset';

export interface MidiModuleDetail {
  action: 'show' | 'toggle';
  tool: string | null;
  section: string | null;
  previousTool?: string | null;
  previousSection?: string | null;
}

// Switchable tool and panel section behind each module (null: no on/off in RapidRAW).
export const MODULE_TOOLS: Record<string, { tool: string | null; section: string | null }> = {
  exposure: { tool: 'basicExposure', section: 'basic' },
  shadowsHighlights: { tool: 'basicTone', section: 'basic' },
  whiteBalance: { tool: 'whiteBalance', section: 'color' },
  rotate: { tool: null, section: null },
  crop: { tool: null, section: null },
  // clarity and structure share RapidRAW's "Presence" tool; dehaze has its own in Raw-o-mat
  localContrast: { tool: 'presence', section: 'details' },
  toneMapping: { tool: 'basicContrast', section: 'basic' },
  velvia: { tool: 'colorPresence', section: 'color' },
  dehaze: { tool: 'dehaze', section: 'details' },
  sharpen: { tool: 'sharpening', section: 'details' },
  vignette: { tool: 'vignette', section: 'effects' },
};

const percent = (key: string, min = -100): KnobTarget => ({ key, step: 1, min, max: 100 });
const edge = (key: string): KnobTarget => ({ key, step: 0.25, min: 0, max: 100 });
const stops = (key: string): KnobTarget => ({ key, step: 0.05, min: -5, max: 5 });

export type MidiModule =
  | 'exposure'
  | 'shadowsHighlights'
  | 'whiteBalance'
  | 'rotate'
  | 'crop'
  | 'localContrast'
  | 'toneMapping'
  | 'velvia'
  | 'dehaze'
  | 'sharpen'
  | 'vignette';

export const MODULE_LABELS: Record<MidiModule, string> = {
  exposure: 'Belichtung',
  shadowsHighlights: 'Schatten und Lichter',
  whiteBalance: 'Weißabgleich',
  rotate: 'Drehen und Perspektive',
  crop: 'Zuschneiden',
  localContrast: 'Lokaler Kontrast',
  toneMapping: 'Tonwerte',
  velvia: 'Velvia',
  dehaze: 'Dunstentfernung',
  sharpen: 'Schärfen',
  vignette: 'Vignettierung',
};

// Encoder 1-8 per module. `null` leaves an encoder without function.
export const MODULE_KNOBS: Record<MidiModule, Array<KnobTarget | null>> = {
  exposure: [stops('exposure'), percent('blacks'), stops('brightness')],
  shadowsHighlights: [percent('shadows'), percent('highlights'), percent('whites'), percent('blacks')],
  whiteBalance: [percent('temperature'), percent('tint')],
  // Shear (encoder 4 in darktable) has no counterpart here.
  rotate: [
    { key: 'rotation', step: 0.1, min: -45, max: 45 },
    percent('transformVertical'),
    percent('transformHorizontal'),
  ],
  // Left, right, top, bottom edge; one step is 0.25 % of the image side.
  crop: [edge('cropLeft'), edge('cropRight'), edge('cropTop'), edge('cropBottom')],
  localContrast: [percent('clarity'), percent('structure')],
  toneMapping: [percent('contrast'), stops('brightness'), percent('whites'), percent('blacks')],
  velvia: [percent('velviaStrength', 0), percent('velviaBias', 0)],
  dehaze: [percent('dehaze')],
  sharpen: [percent('sharpness'), { key: 'sharpnessThreshold', step: 1, min: 0, max: 80 }],
  vignette: [
    percent('vignetteAmount'),
    percent('vignetteMidpoint', 0),
    percent('vignetteRoundness'),
    percent('vignetteFeather', 0),
  ],
};

// Encoders while no module is selected.
export const DEFAULT_KNOBS: Array<KnobTarget | null> = [
  stops('exposure'),
  percent('blacks'),
  percent('temperature'),
  percent('shadows'),
  percent('highlights'),
  percent('contrast'),
  percent('velviaStrength', 0),
  percent('sharpness'),
];

export type LayerAButton =
  | { kind: 'module'; module: MidiModule }
  | { kind: 'action'; action: ShortcutAction }
  | { kind: 'toggle'; toggle: MidiToggle }
  | { kind: 'modifier'; modifier: 'fast' | 'slow' };

export const LAYER_A_BUTTONS: Record<number, LayerAButton> = {
  // Upper row
  8: { kind: 'module', module: 'exposure' },
  9: { kind: 'module', module: 'shadowsHighlights' },
  10: { kind: 'module', module: 'whiteBalance' },
  11: { kind: 'module', module: 'rotate' },
  12: { kind: 'module', module: 'crop' },
  13: { kind: 'module', module: 'localContrast' },
  14: { kind: 'module', module: 'toneMapping' },
  // 15 (colour curve) has no counterpart yet
  // Lower row
  16: { kind: 'action', action: 'toggle_black_white' },
  17: { kind: 'module', module: 'velvia' },
  18: { kind: 'toggle', toggle: 'lensCorrection' },
  19: { kind: 'module', module: 'dehaze' },
  20: { kind: 'module', module: 'sharpen' },
  21: { kind: 'module', module: 'vignette' },
  22: { kind: 'modifier', modifier: 'fast' },
  23: { kind: 'modifier', modifier: 'slow' },
};

// Modules that work on the geometry open the crop panel when selected.
export const CROP_PANEL_MODULES: MidiModule[] = ['rotate', 'crop'];

// Kelvin white balance: one encoder step in Kelvin and in tint units.
export const KELVIN_STEP = 50;

export const FIRST_LAYER_A_ENCODER = 1;
export const LAYER_A_ENCODER_COUNT = 8;
export const FAST_FACTOR = 10;
export const SLOW_FACTOR = 0.1;
