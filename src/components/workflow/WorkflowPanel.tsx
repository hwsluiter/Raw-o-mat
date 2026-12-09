import { useEffect, useMemo, useState } from 'react';
import { BookOpen, Download, Film, FolderInput, LayoutGrid, Loader2, ScanEye, Trash2 } from 'lucide-react';
import clsx from 'clsx';
import Button from '../ui/Button';
import { useLibraryStore } from '../../store/useLibraryStore';
import { useSettingsStore } from '../../store/useSettingsStore';
import { LibraryDisplayMode, ThumbnailSize } from '../../types/settings';
import WfModal, { HelpButton, useWT } from './WfModal';
import ImportModal from './ImportModal';
import MoveModal from './MoveModal';
import RezeptbuchModal from './RezeptbuchModal';
import { filingTargets, openFiling } from './FilingMenu';
import { activeProfile, Filing, formatBytes, TrashInfo, useWorkflowStore, wf } from './workflowStore';

interface Props {
  onLibraryRefresh(): void;
  onOpenFolder(path: string): void;
}

function TrashDialog({ isOpen, onClose }: { isOpen: boolean; onClose(): void }) {
  const wt = useWT();
  const [info, setInfo] = useState<TrashInfo | null>(null);
  const [done, setDone] = useState<TrashInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (!isOpen) return;
    setInfo(null);
    setDone(null);
    setError(null);
    wf.trashInfo().then(setInfo).catch((e) => setError(String(e)));
  }, [isOpen]);
  const empty = async () => {
    setBusy(true);
    try {
      setDone(await wf.trashEmpty());
    } catch (e: any) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <WfModal
      isOpen={isOpen}
      onClose={onClose}
      title={wt('trash.title')}
      chapter="papierkorb"
      footer={
        done ? (
          <Button onClick={onClose}>{wt('common.close')}</Button>
        ) : (
          <>
            <Button className="bg-bg-primary text-text-primary" onClick={onClose}>
              {wt('common.cancel')}
            </Button>
            <Button onClick={empty} disabled={busy || !info || info.expiredFiles === 0}>
              {wt('trash.confirm')}
            </Button>
          </>
        )
      }
    >
      {error && <p className="text-red-400 text-sm">{error}</p>}
      {!info && !error && <Loader2 className="animate-spin" size={18} />}
      {info && !done && (
        <div className="text-sm space-y-2">
          <p>{wt('trash.folder', { folder: info.root })}</p>
          <p>{wt('trash.total', { files: info.totalFiles, size: formatBytes(info.totalBytes) })}</p>
          <p className="font-semibold">
            {wt('trash.expired', { days: info.days, files: info.expiredFiles, size: formatBytes(info.expiredBytes) })}
          </p>
          <p className="text-amber-400">{wt('trash.warning')}</p>
        </div>
      )}
      {done && <p className="text-green-400">{wt('trash.done', { files: done.expiredFiles, size: formatBytes(done.expiredBytes) })}</p>}
    </WfModal>
  );
}

export default function WorkflowPanel({ onLibraryRefresh, onOpenFolder }: Props) {
  const wt = useWT();
  const config = useWorkflowStore((s) => s.config);
  const dialog = useWorkflowStore((s) => s.dialog);
  const filingVersion = useWorkflowStore((s) => s.filingVersion);
  const setWf = useWorkflowStore((s) => s.set);
  const currentFolder = useLibraryStore((s) => s.currentFolderPath);
  const selection = useLibraryStore((s) => s.multiSelectedPaths);
  const activePath = useLibraryStore((s) => s.libraryActivePath);
  const appSettings = useSettingsStore((s) => s.appSettings);
  const handleSettingsChange = useSettingsStore((s) => s.handleSettingsChange);
  const profile = activeProfile(config);
  const [filings, setFilings] = useState<Record<string, Filing>>({});
  const [movePaths, setMovePaths] = useState<string[]>([]);

  useEffect(() => {
    if (!config) useWorkflowStore.getState().load();
  }, [config]);

  useEffect(() => {
    const targets = filingTargets();
    if (targets.length === 0 || targets.length > 500) {
      setFilings({});
      return;
    }
    wf.getFiling(targets).then(setFilings).catch(() => setFilings({}));
  }, [selection, activePath, filingVersion]);

  const summary = useMemo(() => {
    const counts = new Map<string, number>();
    Object.values(filings).forEach((f) => {
      const label = f.kind === 'S' ? wt('filing.standard') : `${f.kind === 'E' ? wt('filing.event') : wt('filing.project')}: ${f.name}`;
      counts.set(label, (counts.get(label) ?? 0) + 1);
    });
    return [...counts.entries()];
  }, [filings]);

  const displayMode = appSettings?.libraryDisplayMode ?? LibraryDisplayMode.Grid;
  const setView = (mode: LibraryDisplayMode, small: boolean) => {
    if (!appSettings) return;
    handleSettingsChange({
      ...appSettings,
      libraryDisplayMode: mode,
      ...(small ? { thumbnailSize: ThumbnailSize.Small } : {}),
    });
  };

  const isFolderOpen = !!currentFolder && !currentFolder.startsWith('Album: ');

  return (
    <div className="flex flex-col h-full p-4 gap-5 overflow-y-auto custom-scrollbar text-text-primary">
      <div className="flex items-center gap-2">
        <h3 className="text-lg font-semibold flex-1">{wt('panel.title')}</h3>
        <HelpButton chapter="ueberblick" />
      </div>

      <section className="space-y-2">
        <label className="text-xs text-text-secondary">{wt('panel.profile')}</label>
        <select
          className="w-full bg-bg-primary rounded-md px-2 py-1.5 text-sm"
          value={config?.activeProfile ?? ''}
          onChange={(e) => config && useWorkflowStore.getState().save({ ...config, activeProfile: e.target.value })}
        >
          {config?.profiles.map((p) => (
            <option key={p.name} value={p.name}>
              {p.name}
            </option>
          ))}
        </select>
        {profile && <p className="text-xs text-text-secondary break-all">{wt('panel.profileInfo', { inbox: profile.inbox })}</p>}
      </section>

      <section className="space-y-2">
        <div className="flex items-center">
          <h4 className="text-sm font-semibold flex-1">{wt('panel.import')}</h4>
          <HelpButton chapter="import" />
        </div>
        <Button className="w-full" onClick={() => setWf({ dialog: 'import' })}>
          <Download size={16} />
          {wt('panel.importButton')}
        </Button>
      </section>

      <section className="space-y-2">
        <div className="flex items-center">
          <h4 className="text-sm font-semibold flex-1">{wt('panel.views')}</h4>
          <HelpButton chapter="bewerten" />
        </div>
        <div className="grid grid-cols-2 gap-2">
          <button
            className={clsx(
              'flex items-center justify-center gap-2 py-2 rounded-md text-sm',
              displayMode === LibraryDisplayMode.Cull ? 'bg-accent text-button-text' : 'bg-bg-primary hover:bg-surface',
            )}
            onClick={() => setView(LibraryDisplayMode.Cull, false)}
          >
            <ScanEye size={16} />
            {wt('panel.cullView')}
          </button>
          <button
            className={clsx(
              'flex items-center justify-center gap-2 py-2 rounded-md text-sm',
              displayMode === LibraryDisplayMode.Grid ? 'bg-accent text-button-text' : 'bg-bg-primary hover:bg-surface',
            )}
            onClick={() => setView(LibraryDisplayMode.Grid, true)}
          >
            <LayoutGrid size={16} />
            {wt('panel.sortView')}
          </button>
        </div>
      </section>

      <section className="space-y-2">
        <div className="flex items-center">
          <h4 className="text-sm font-semibold flex-1">{wt('panel.filing')}</h4>
          <HelpButton chapter="ablagearten" />
        </div>
        <div className="grid grid-cols-3 gap-2">
          {(['S', 'E', 'P'] as const).map((k) => (
            <button
              key={k}
              className="py-2 rounded-md bg-bg-primary hover:bg-surface text-sm font-semibold"
              data-tooltip={wt(`filing.tooltip${k}`)}
              onClick={() => openFiling(k)}
            >
              {k}
            </button>
          ))}
        </div>
        {summary.length > 0 ? (
          <ul className="text-xs text-text-secondary">
            {summary.map(([label, n]) => (
              <li key={label}>
                {label}: {n}
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-xs text-text-secondary">{wt('panel.noSelection')}</p>
        )}
      </section>

      <section className="space-y-2">
        <div className="flex items-center">
          <h4 className="text-sm font-semibold flex-1">{wt('panel.move')}</h4>
          <HelpButton chapter="umzug" />
        </div>
        <Button
          className="w-full"
          disabled={!isFolderOpen}
          onClick={() => {
            setMovePaths(useLibraryStore.getState().multiSelectedPaths);
            setWf({ dialog: 'move' });
          }}
        >
          <FolderInput size={16} />
          {selection.length > 1 ? wt('panel.moveSelected', { count: selection.length }) : wt('panel.moveFolder')}
        </Button>
        {!isFolderOpen && <p className="text-xs text-text-secondary">{wt('panel.openFolderFirst')}</p>}
      </section>

      <section className="space-y-2">
        <div className="flex items-center">
          <h4 className="text-sm font-semibold flex-1">{wt('panel.rezeptbuch')}</h4>
          <HelpButton chapter="rezeptbuch" />
        </div>
        <Button className="w-full" onClick={() => setWf({ dialog: 'rezeptbuch' })}>
          <Film size={16} />
          {wt('panel.rezeptbuchButton')}
        </Button>
      </section>

      <section className="space-y-2">
        <Button className="w-full bg-bg-primary text-text-primary" onClick={() => setWf({ dialog: 'trash' })}>
          <Trash2 size={16} />
          {wt('panel.emptyTrash')}
        </Button>
        <Button className="w-full bg-bg-primary text-text-primary" onClick={() => setWf({ manualChapter: 'inhalt' })}>
          <BookOpen size={16} />
          {wt('panel.manual')}
        </Button>
      </section>

      <ImportModal isOpen={dialog === 'import'} onClose={() => setWf({ dialog: null })} onOpenFolder={onOpenFolder} />
      <MoveModal
        isOpen={dialog === 'move'}
        onClose={() => setWf({ dialog: null })}
        folder={isFolderOpen ? currentFolder : null}
        paths={movePaths.length > 1 ? movePaths : []}
        onDone={onLibraryRefresh}
      />
      <TrashDialog isOpen={dialog === 'trash'} onClose={() => setWf({ dialog: null })} />
      <RezeptbuchModal
        isOpen={dialog === 'rezeptbuch'}
        onClose={() => setWf({ dialog: null })}
        folder={isFolderOpen ? currentFolder : null}
        onOpenFolder={onOpenFolder}
      />
    </div>
  );
}
