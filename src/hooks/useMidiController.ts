import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import { toast } from 'react-toastify';
import {
  CROP_PANEL_MODULES,
  DEFAULT_KNOBS,
  ENCODER_STEP_BINDINGS,
  EncoderDecoder,
  FAST_FACTOR,
  FIRST_LAYER_A_ENCODER,
  LAYER_A_BUTTONS,
  LAYER_A_ENCODER_COUNT,
  MIDI_ACTION_EVENT,
  MIDI_ADJUST_EVENT,
  MIDI_TOGGLE_EVENT,
  MODULE_KNOBS,
  MODULE_LABELS,
  NOTE_BINDINGS,
  SLOW_FACTOR,
  type MidiAdjustDetail,
  type MidiBinding,
  type MidiMessage,
  type MidiModule,
} from '../utils/midiMap';

const NOTE_ON = 0x90;
const NOTE_OFF = 0x80;
const CONTROL_CHANGE = 0xb0;
const MAX_STEPS_PER_MESSAGE = 4;

const fire = (binding: MidiBinding) => {
  if (binding.kind === 'action') {
    window.dispatchEvent(new CustomEvent(MIDI_ACTION_EVENT, { detail: binding.action }));
  } else {
    window.dispatchEvent(new KeyboardEvent('keydown', { code: binding.code, key: binding.code, bubbles: true }));
  }
};

// Raw-o-mat: turns messages from a MIDI controller into editor actions.
export const useMidiController = () => {
  useEffect(() => {
    const decoder = new EncoderDecoder();
    let activeModule: MidiModule | null = null;
    let speed = 1;

    const announce = (text: string) =>
      toast.info(text, { toastId: 'rawomat-midi-module', autoClose: 1200, hideProgressBar: true });

    const pressLayerA = (note: number, pressed: boolean) => {
      const button = LAYER_A_BUTTONS[note];
      if (!button) return false;
      if (button.kind === 'modifier') {
        speed = pressed ? (button.modifier === 'fast' ? FAST_FACTOR : SLOW_FACTOR) : 1;
      } else if (!pressed) {
        return true;
      } else if (button.kind === 'module') {
        activeModule = activeModule === button.module ? null : button.module;
        announce(activeModule ? MODULE_LABELS[activeModule] : 'Basis-Regler');
        if (activeModule && CROP_PANEL_MODULES.includes(activeModule)) {
          fire({ kind: 'action', action: 'toggle_crop_panel' });
        }
      } else if (button.kind === 'action') {
        fire({ kind: 'action', action: button.action });
      } else {
        window.dispatchEvent(new CustomEvent(MIDI_TOGGLE_EVENT, { detail: button.toggle }));
      }
      return true;
    };

    const turnLayerA = (controller: number, value: number) => {
      const index = controller - FIRST_LAYER_A_ENCODER;
      if (index < 0 || index >= LAYER_A_ENCODER_COUNT) return false;
      const target = (activeModule ? MODULE_KNOBS[activeModule] : DEFAULT_KNOBS)[index];
      const delta = decoder.delta(controller, value);
      if (target && delta !== 0) {
        const detail: MidiAdjustDetail = { ...target, delta: delta * target.step * speed };
        window.dispatchEvent(new CustomEvent(MIDI_ADJUST_EVENT, { detail }));
      }
      return true;
    };
    let disposed = false;
    let unlisten: (() => void) | undefined;

    listen<MidiMessage>('midi-message', ({ payload }) => {
      const kind = payload.status & 0xf0;
      const isNote = kind === NOTE_ON || kind === NOTE_OFF;
      if (isNote && pressLayerA(payload.data1, kind === NOTE_ON && payload.data2 > 0)) return;
      if (kind === NOTE_ON && payload.data2 > 0) {
        const binding = NOTE_BINDINGS[payload.data1];
        if (binding) fire(binding);
      } else if (kind === CONTROL_CHANGE) {
        if (turnLayerA(payload.data1, payload.data2)) return;
        const bindings = ENCODER_STEP_BINDINGS[payload.data1];
        if (!bindings) return;
        const delta = decoder.delta(payload.data1, payload.data2);
        const steps = Math.min(Math.abs(delta), MAX_STEPS_PER_MESSAGE);
        for (let i = 0; i < steps; i++) fire(delta < 0 ? bindings[0] : bindings[1]);
      }
    })
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch(() => {});

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
};
