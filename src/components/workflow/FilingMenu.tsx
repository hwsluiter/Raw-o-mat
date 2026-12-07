import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import clsx from 'clsx';
import { useUIStore } from '../../store/useUIStore';
import { useLibraryStore } from '../../store/useLibraryStore';
import { useEditorStore } from '../../store/useEditorStore';
import { modalRoot } from '../../utils/modalRoot';
import { useWT } from './WfModal';
import { activeProfile, useWorkflowStore, wf } from './workflowStore';
import { showWorkflowToast } from './WorkflowToast';

/** Paths the filing applies to: the selection, else the active image. */
export function filingTargets(): string[] {
  const { multiSelectedPaths, libraryActivePath } = useLibraryStore.getState();
  if (multiSelectedPaths.length > 0) return multiSelectedPaths;
  const editorPath = useEditorStore.getState().selectedImage?.path;
  const p = libraryActivePath ?? editorPath;
  return p ? [p] : [];
}

export async function applyFiling(kind: 'S' | 'E' | 'P', name?: string) {
  const paths = filingTargets();
  if (paths.length === 0) return;
  await wf.setFiling(paths, kind, name);
  const st = useWorkflowStore.getState();
  if (kind === 'E') await st.load();
  st.set({ filingMenu: null, filingVersion: st.filingVersion + 1 });
  showWorkflowToast(
    kind === 'S' ? `S · ${paths.length}` : `${kind} ${name} · ${paths.length}`,
  );
}

export function openFiling(kind: 'S' | 'E' | 'P') {
  if (kind === 'S') {
    applyFiling('S');
    return;
  }
  if (filingTargets().length === 0) return;
  useWorkflowStore.getState().set({ filingMenu: { kind, page: 1 } });
}

const isTyping = (el: Element | null) =>
  !!el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || (el as HTMLElement).isContentEditable);

export function projectPages(names: { name: string; page: number }[]) {
  const sorted = [...names];
  const p1 = sorted.filter((p) => p.page !== 2).slice(0, 9);
  const overflow = sorted.filter((p) => p.page !== 2).slice(9);
  const p2 = [...sorted.filter((p) => p.page === 2), ...overflow].slice(0, 9);
  return [p1, p2];
}

/** S, E and P in the library (grid and culling view); digits while a menu is open. */
export function useWorkflowKeys() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const ui = useUIStore.getState();
      if (ui.activeView !== 'library') return;
      if (isTyping(document.activeElement)) return;
      const st = useWorkflowStore.getState();
      const menu = st.filingMenu;
      if (menu) {
        if (e.key === 'Escape') {
          st.set({ filingMenu: null });
        } else if (/^[0-9]$/.test(e.key) || e.key === 'Tab' || e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
          window.dispatchEvent(new CustomEvent('workflow-menu-key', { detail: e.key }));
        } else {
          return;
        }
        e.preventDefault();
        e.stopPropagation();
        e.stopImmediatePropagation();
        return;
      }
      if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
      if (document.querySelector('[aria-modal="true"]')) return;
      const k = e.code === 'KeyS' ? 'S' : e.code === 'KeyE' ? 'E' : e.code === 'KeyP' ? 'P' : null;
      if (!k) return;
      e.preventDefault();
      e.stopPropagation();
      e.stopImmediatePropagation();
      openFiling(k);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
}

export default function FilingMenuOverlay() {
  const wt = useWT();
  const menu = useWorkflowStore((s) => s.filingMenu);
  const config = useWorkflowStore((s) => s.config);
  const profile = activeProfile(config);
  const [newName, setNewName] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const events = [...(profile?.events ?? [])].sort((a, b) => b.lastUsed - a.lastUsed).slice(0, 9);
  const pages = projectPages(profile?.projects ?? []);
  const entries =
    menu?.kind === 'E' ? events.map((e) => e.name) : (pages[(menu?.page ?? 1) - 1] ?? []).map((p) => p.name);

  useEffect(() => {
    if (!menu) {
      setNewName(null);
      return;
    }
    if (menu.kind === 'E' && events.length === 0) setNewName('');
  }, [menu?.kind]);

  useEffect(() => {
    if (newName !== null) inputRef.current?.focus();
  }, [newName !== null]);

  useEffect(() => {
    const onMenuKey = (e: Event) => {
      const key = (e as CustomEvent<string>).detail;
      if (!menu) return;
      if (key === '0' && menu.kind === 'E') {
        setNewName('');
        return;
      }
      if (key === 'Tab' || key === 'ArrowRight' || key === 'ArrowLeft') {
        if (menu.kind === 'P' && pages[1].length > 0)
          useWorkflowStore.getState().set({ filingMenu: { ...menu, page: menu.page === 1 ? 2 : 1 } });
        return;
      }
      const idx = Number(key) - 1;
      if (idx >= 0 && idx < entries.length) applyFiling(menu.kind, entries[idx]);
    };
    window.addEventListener('workflow-menu-key', onMenuKey);
    return () => window.removeEventListener('workflow-menu-key', onMenuKey);
  }, [menu, entries.join('|')]);

  if (!menu) return null;
  const close = () => useWorkflowStore.getState().set({ filingMenu: null });

  return createPortal(
    <div className="fixed inset-0 z-[9000] flex items-center justify-center bg-black/20" onClick={close}>
      <div className="bg-surface rounded-lg shadow-xl p-4 w-80 text-text-primary" onClick={(e) => e.stopPropagation()}>
        <p className="font-semibold mb-2">
          {menu.kind === 'E' ? wt('filing.eventTitle') : wt('filing.projectTitle', { page: menu.page })}
        </p>
        {newName !== null ? (
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (newName.trim()) applyFiling('E', newName.trim());
            }}
          >
            <input
              ref={inputRef}
              className="w-full bg-bg-primary rounded-md px-2 py-1.5"
              placeholder={wt('filing.eventNamePlaceholder')}
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              onKeyDown={(e) => e.key === 'Escape' && close()}
            />
            <p className="text-xs text-text-secondary mt-2">{wt('filing.enterHint')}</p>
          </form>
        ) : (
          <ul className="space-y-1">
            {entries.map((name, i) => (
              <li key={name}>
                <button
                  className="w-full text-left px-2 py-1 rounded-md hover:bg-bg-primary flex gap-3"
                  onClick={() => applyFiling(menu.kind, name)}
                >
                  <span className="text-accent font-mono">{i + 1}</span>
                  {name}
                </button>
              </li>
            ))}
            {menu.kind === 'E' && (
              <li>
                <button
                  className="w-full text-left px-2 py-1 rounded-md hover:bg-bg-primary flex gap-3"
                  onClick={() => setNewName('')}
                >
                  <span className="text-accent font-mono">0</span>
                  {wt('filing.newEvent')}
                </button>
              </li>
            )}
            {menu.kind === 'P' && entries.length === 0 && (
              <li className="text-sm text-text-secondary">{wt('filing.noProjects')}</li>
            )}
          </ul>
        )}
        {menu.kind === 'P' && pages[1].length > 0 && (
          <div className="flex gap-2 mt-3">
            {[1, 2].map((pg) => (
              <button
                key={pg}
                className={clsx('px-2 py-0.5 rounded-md text-sm', menu.page === pg ? 'bg-accent text-button-text' : 'bg-bg-primary')}
                onClick={() => useWorkflowStore.getState().set({ filingMenu: { ...menu, page: pg } })}
              >
                {wt('filing.page', { page: pg })}
              </button>
            ))}
            <span className="text-xs text-text-secondary self-center">{wt('filing.tabHint')}</span>
          </div>
        )}
      </div>
    </div>,
    modalRoot(),
  );
}
