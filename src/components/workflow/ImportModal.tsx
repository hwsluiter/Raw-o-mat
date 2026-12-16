import { useEffect, useMemo, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { FolderOpen, Loader2 } from 'lucide-react';
import clsx from 'clsx';
import Button from '../ui/Button';
import WfModal, { useWT } from './WfModal';
import { activeProfile, ImportItem, ImportReport, Progress, useWorkflowStore, wf } from './workflowStore';

interface Props {
  isOpen: boolean;
  onClose(): void;
  onOpenFolder(path: string): void;
}

const buildName = (template: string, captured: string, camera: string, oldName: string) => {
  const dot = oldName.lastIndexOf('.');
  const stem = dot > 0 ? oldName.slice(0, dot) : oldName;
  const ext = dot > 0 ? oldName.slice(dot + 1) : '';
  let r = template;
  if (!camera) r = r.replace('_{camera}', '').replace('{camera}_', '');
  r = r
    .replace('{YYYY}', captured.slice(0, 4))
    .replace('{MM}', captured.slice(5, 7))
    .replace('{DD}', captured.slice(8, 10))
    .replace('{hh}', captured.slice(11, 13))
    .replace('{mm}', captured.slice(14, 16))
    .replace('{ss}', captured.slice(17, 19))
    .replace('{camera}', camera)
    .replace('{original_filename}', stem);
  return ext ? `${r}.${ext}` : r;
};

export default function ImportModal({ isOpen, onClose, onOpenFolder }: Props) {
  const wt = useWT();
  const config = useWorkflowStore((s) => s.config);
  const profile = activeProfile(config);
  const [source, setSource] = useState('');
  const [items, setItems] = useState<ImportItem[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [report, setReport] = useState<ImportReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (isOpen) {
      setSource(profile?.import.source ?? '');
      setItems(null);
      setReport(null);
      setError(null);
    }
  }, [isOpen]);

  useEffect(() => {
    const un = listen<Progress>('workflow-progress', (e) => setProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);

  const knownShorts = useMemo(() => profile?.import.cameras.map((c) => c.short).filter(Boolean) ?? [], [profile]);

  const loadPreview = async () => {
    setBusy(true);
    setError(null);
    setReport(null);
    try {
      const prev = await wf.importPreview(source);
      setItems(prev.items);
    } catch (e: any) {
      setError(String(e));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const chooseSource = async () => {
    const dir = await open({ directory: true, defaultPath: source || undefined });
    if (typeof dir === 'string') setSource(dir);
  };

  const setCameraFor = async (exif: string, short: string) => {
    if (!profile || !items) return;
    setItems(
      items.map((i) =>
        i.cameraExif === exif
          ? { ...i, cameraShort: short, newName: buildName(profile.import.template, i.captured, short, i.oldName) }
          : i,
      ),
    );
    if (exif) {
      await useWorkflowStore.getState().updateActive((p) => {
        const cameras = p.import.cameras.map((c) => (c.exifName === exif ? { ...c, exifName: '' } : c));
        const idx = cameras.findIndex((c) => c.short === short);
        if (idx >= 0) cameras[idx] = { ...cameras[idx], exifName: exif };
        else if (short) cameras.push({ short, exifName: exif });
        return { ...p, import: { ...p.import, cameras } };
      });
    }
  };

  const runImport = async (list: ImportItem[]) => {
    setBusy(true);
    setError(null);
    try {
      if (profile && source !== profile.import.source) {
        await useWorkflowStore.getState().updateActive((p) => ({ ...p, import: { ...p.import, source } }));
      }
      const r = await wf.importRun(list);
      setReport(r);
    } catch (e: any) {
      setError(String(e));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const selected = items?.filter((i) => i.selected) ?? [];
  const cameraGroups = useMemo(() => {
    const m = new Map<string, string>();
    items?.forEach((i) => m.set(i.cameraExif, i.cameraShort));
    return [...m.entries()];
  }, [items]);

  const statusText = (i: ImportItem) => {
    if (i.status === 'new') return wt('import.statusNew');
    const date = i.importedAt ? new Date(i.importedAt * 1000).toLocaleDateString() : '?';
    return i.status === 'trashed' ? wt('import.statusTrashed', { date }) : wt('import.statusImported', { date });
  };

  const footer = report ? (
    <>
      {report.failed.length > 0 && (
        <Button
          onClick={() => {
            const failed = new Set(report.failed.map((f) => f.src));
            runImport((items ?? []).filter((i) => failed.has(i.src)));
          }}
          disabled={busy}
        >
          {wt('import.retryFailed')}
        </Button>
      )}
      <Button onClick={onClose}>{wt('common.close')}</Button>
    </>
  ) : (
    <>
      <Button className="bg-bg-primary text-text-primary" onClick={onClose}>
        {wt('common.cancel')}
      </Button>
      {items ? (
        <Button onClick={() => runImport(selected)} disabled={busy || selected.length === 0}>
          {wt('import.start', { count: selected.length })}
        </Button>
      ) : (
        <Button onClick={loadPreview} disabled={busy || !source}>
          {wt('import.showList')}
        </Button>
      )}
    </>
  );

  return (
    <WfModal isOpen={isOpen} onClose={onClose} title={wt('import.title')} chapter="import" wide footer={footer}>
      <div className="flex items-center gap-2 mb-3">
        <span className="text-sm text-text-secondary w-16">{wt('import.source')}</span>
        <input
          className="flex-1 bg-bg-primary rounded-md px-2 py-1.5 text-sm"
          value={source}
          onChange={(e) => setSource(e.target.value)}
        />
        <button
          className="p-2 rounded-md hover:bg-bg-primary"
          onClick={chooseSource}
          data-tooltip={wt('common.choose')}
        >
          <FolderOpen size={16} />
        </button>
      </div>
      {profile && (
        <p className="text-xs text-text-secondary mb-3">
          {wt('import.targetInfo', { inbox: profile.inbox, profile: profile.name })}
        </p>
      )}
      {error && <p className="text-red-400 text-sm mb-3 whitespace-pre-wrap">{error}</p>}
      {busy && (
        <div className="flex items-center gap-2 text-sm text-text-secondary mb-3">
          <Loader2 size={16} className="animate-spin" />
          {progress && progress.total > 0 ? `${progress.current} / ${progress.total}` : wt('common.working')}
        </div>
      )}

      {report && (
        <div className="mb-4">
          {report.failed.length === 0 ? (
            <p className="text-green-400 font-semibold">
              {report.copied === 0
                ? wt('import.reportNothing')
                : report.verified
                  ? wt('import.reportOk', { ok: report.copied, total: report.copied })
                  : wt('import.reportCopied', { ok: report.copied })}
            </p>
          ) : (
            <>
              <p className="text-red-400 font-semibold">
                {wt('import.reportFailed', { failed: report.failed.length, total: report.total })}
              </p>
              <ul className="text-red-400 text-xs mt-2 space-y-1">
                {report.failed.map((f) => (
                  <li key={f.src}>
                    {f.src}: {f.error}
                  </li>
                ))}
              </ul>
            </>
          )}
          {report.duplicates > 0 && (
            <p className="text-sm text-text-secondary mt-1">
              {wt('import.reportDuplicates', { count: report.duplicates })}
            </p>
          )}
          <p className="text-sm text-text-secondary mt-2">{wt('import.formatHint')}</p>
          <div className="flex flex-wrap gap-2 mt-3">
            {report.folders.map((f) => (
              <Button
                key={f}
                className="bg-bg-primary text-text-primary text-sm"
                onClick={() => {
                  onOpenFolder(f);
                  onClose();
                }}
              >
                {wt('import.openFolder', { folder: f })}
              </Button>
            ))}
          </div>
        </div>
      )}

      {items && !report && (
        <>
          {cameraGroups.length > 0 && (
            <div className="mb-3 space-y-1">
              <p className="text-sm font-semibold">{wt('import.cameras')}</p>
              {cameraGroups.map(([exif, short]) => (
                <div key={exif} className="flex items-center gap-2 text-sm">
                  <span className="w-56 truncate text-text-secondary">{exif || wt('import.noExif')}</span>
                  <input
                    list="wf-camera-shorts"
                    className={clsx('bg-bg-primary rounded-md px-2 py-1 w-48', !short && 'ring-1 ring-amber-400')}
                    defaultValue={short}
                    placeholder={wt('import.shortPlaceholder')}
                    onBlur={(e) => e.target.value !== short && setCameraFor(exif, e.target.value.trim())}
                  />
                </div>
              ))}
              <datalist id="wf-camera-shorts">
                {knownShorts.map((s) => (
                  <option key={s} value={s} />
                ))}
              </datalist>
            </div>
          )}
          <div className="flex items-center gap-3 text-sm mb-2">
            <span>{wt('import.countInfo', { total: items.length, selected: selected.length })}</span>
            <button
              className="underline"
              onClick={() => setItems(items.map((i) => ({ ...i, selected: i.status === 'new' })))}
            >
              {wt('import.selectNew')}
            </button>
            <button className="underline" onClick={() => setItems(items.map((i) => ({ ...i, selected: false })))}>
              {wt('import.selectNone')}
            </button>
          </div>
          <table className="w-full text-xs">
            <thead className="text-text-secondary text-left">
              <tr>
                <th className="w-6"></th>
                <th>{wt('import.colOld')}</th>
                <th>{wt('import.colNew')}</th>
                <th>{wt('import.colStatus')}</th>
              </tr>
            </thead>
            <tbody>
              {items.map((i, idx) => (
                <tr key={i.src} className={clsx(i.status !== 'new' && 'text-text-secondary')}>
                  <td>
                    <input
                      type="checkbox"
                      checked={i.selected}
                      onChange={(e) =>
                        setItems(items.map((x, j) => (j === idx ? { ...x, selected: e.target.checked } : x)))
                      }
                    />
                  </td>
                  <td className="pr-2">{i.oldName}</td>
                  <td className="pr-2">{i.newName}</td>
                  <td>{statusText(i)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </WfModal>
  );
}
