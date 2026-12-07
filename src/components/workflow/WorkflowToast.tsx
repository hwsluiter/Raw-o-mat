import { useEffect, useState } from 'react';
import { createPortal } from 'react-dom';
import { modalRoot } from '../../utils/modalRoot';

let push: ((text: string) => void) | null = null;

export function showWorkflowToast(text: string) {
  push?.(text);
}

/** Small confirmation bubble, e.g. after setting a filing type. */
export default function WorkflowToast() {
  const [text, setText] = useState<string | null>(null);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    push = (t) => {
      setText(t);
      clearTimeout(timer);
      timer = setTimeout(() => setText(null), 1600);
    };
    return () => {
      push = null;
      clearTimeout(timer);
    };
  }, []);
  if (!text) return null;
  return createPortal(
    <div className="fixed bottom-20 left-1/2 -translate-x-1/2 z-[9500] bg-surface/90 text-text-primary px-4 py-2 rounded-lg shadow-xl pointer-events-none">
      {text}
    </div>,
    modalRoot(),
  );
}
