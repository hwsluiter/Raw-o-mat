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
