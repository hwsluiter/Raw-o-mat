import { ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';
import { HelpCircle, X } from 'lucide-react';
import clsx from 'clsx';
import { useModalGate } from '../../store/useUIStore';
import { modalRoot } from '../../utils/modalRoot';
import { useWorkflowStore } from './workflowStore';

/** Translation helper for the workflow texts (keys below `workflow.`). */
export function useWT() {
  const { t } = useTranslation();
  return (key: string, opts?: Record<string, unknown>) => (t as any)(`workflow.${key}`, opts) as string;
}

export function HelpButton({ chapter, className }: { chapter: string; className?: string }) {
  const wt = useWT();
  return (
    <button
      className={clsx('p-1 rounded-md text-text-secondary hover:text-text-primary hover:bg-surface', className)}
      data-tooltip={wt('help.open')}
      onClick={() => useWorkflowStore.getState().set({ manualChapter: chapter })}
    >
      <HelpCircle size={16} />
    </button>
  );
}

interface WfModalProps {
  isOpen: boolean;
  onClose(): void;
  title: string;
  chapter?: string;
  wide?: boolean;
  children: ReactNode;
  footer?: ReactNode;
}

export default function WfModal({ isOpen, onClose, title, chapter, wide, children, footer }: WfModalProps) {
  useModalGate(isOpen, onClose);
  if (!isOpen) return null;
  return createPortal(
    <div
      className="fixed inset-0 flex items-center justify-center z-[9999] bg-black/40 backdrop-blur-xs"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
    >
      <div
        className={clsx(
          'bg-surface rounded-lg shadow-xl text-text-primary flex flex-col max-h-[90vh]',
          wide ? 'w-[min(1100px,95vw)]' : 'w-[min(560px,95vw)]',
        )}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 px-5 pt-4 pb-3 border-b border-bg-primary">
          <h2 className="text-lg font-semibold flex-1">{title}</h2>
          {chapter && <HelpButton chapter={chapter} />}
          <button className="p-1 rounded-md text-text-secondary hover:text-text-primary" onClick={onClose}>
            <X size={18} />
          </button>
        </div>
        <div className="flex-1 overflow-y-auto px-5 py-4 custom-scrollbar">{children}</div>
        {footer && <div className="flex justify-end gap-3 px-5 py-3 border-t border-bg-primary">{footer}</div>}
      </div>
    </div>,
    modalRoot(),
  );
}
