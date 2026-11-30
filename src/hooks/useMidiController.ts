import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  ENCODER_STEP_BINDINGS,
  EncoderDecoder,
  MIDI_ACTION_EVENT,
  NOTE_BINDINGS,
  type MidiBinding,
  type MidiMessage,
} from '../utils/midiMap';

const NOTE_ON = 0x90;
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
    let disposed = false;
    let unlisten: (() => void) | undefined;

    listen<MidiMessage>('midi-message', ({ payload }) => {
      const kind = payload.status & 0xf0;
      if (kind === NOTE_ON && payload.data2 > 0) {
        const binding = NOTE_BINDINGS[payload.data1];
        if (binding) fire(binding);
      } else if (kind === CONTROL_CHANGE) {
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
