import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { FolderOpen, Loader2 } from 'lucide-react';
import Button from '../ui/Button';
import WfModal, { useWT } from './WfModal';

interface Entry {
  id: string;
  name: string;
  description: string;
}

interface Catalog {
  camera: string;
  cameraName: string;
  films: Entry[];
  decades: Entry[];
}

interface Plan {
  recipe: string;
  output: string;
  outputJpeg: string;
  raw: number;
  jpeg: number;
  done: number;
  cancelled: boolean;
}

type Source = 'auto' | 'raw' | 'jpeg';

interface Progress {
  current: number;
  total: number;
}

export const rezeptbuch = {
  list: () => invoke<Catalog>('rezeptbuch_list'),
  preview: (folder: string, film: string, decade: string, source: Source) =>
    invoke<Plan>('rezeptbuch_preview', { folder, film, decade: decade || null, source }),
  run: (folder: string, film: string, decade: string, source: Source, exposure: number) =>
    invoke<Plan>('rezeptbuch_run', { folder, film, decade: decade || null, source, exposure }),
  cancel: () => invoke<void>('rezeptbuch_cancel'),
};

/** The folder to show after a run: RAW results if there are any, else the camera-JPEG results. */
const resultFolder = (plan: Plan) => (plan.raw > 0 || plan.jpeg === 0 ? plan.output : plan.outputJpeg);

interface Props {
  isOpen: boolean;
  onClose(): void;
  /** Folder that is open in the library, used as the first suggestion. */
  folder: string | null;
  onOpenFolder(path: string): void;
}

export default function RezeptbuchModal({ isOpen, onClose, folder: libraryFolder, onOpenFolder }: Props) {
  const wt = useWT();
  const [catalog, setCatalog] = useState<Catalog | null>(null);
  const [folder, setFolder] = useState('');
  const [film, setFilm] = useState('');
  const [decade, setDecade] = useState('');
  const [source, setSource] = useState<Source>('auto');
  const [exposure, setExposure] = useState(0);
  const [plan, setPlan] = useState<Plan | null>(null);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [result, setResult] = useState<Plan | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    setResult(null);
    setError(null);
    setProgress(null);
    if (!folder && libraryFolder) setFolder(libraryFolder);
    if (!catalog) {
      rezeptbuch
        .list()
        .then((c) => {
          setCatalog(c);
          const first = c.films.find((f) => f.id === 'negativ-warm') ?? c.films[0];
          if (first) setFilm(first.id);
        })
        .catch((e) => setError(String(e)));
    }
  }, [isOpen]);

  // A finished run belongs to the old choice: hide it as soon as something changes.
  useEffect(() => {
    if (!busy) setResult(null);
  }, [folder, film, decade, source]);

  // Count what a run would do whenever the choice changes.
  useEffect(() => {
    if (!isOpen || !folder || !film || busy) {
      setPlan(null);
      return;
    }
    let current = true;
    rezeptbuch
      .preview(folder, film, decade, source)
      .then((p) => current && (setPlan(p), setError(null)))
      .catch((e) => current && (setPlan(null), setError(String(e))));
    return () => {
      current = false;
    };
  }, [isOpen, folder, film, decade, source, result]);

  useEffect(() => {
    if (!busy) return;
    const off = listen<Progress>('batch-export-progress', (e) => setProgress(e.payload));
    return () => {
      off.then((f) => f());
    };
  }, [busy]);

  const filmEntry = useMemo(() => catalog?.films.find((f) => f.id === film), [catalog, film]);
  const decadeEntry = useMemo(() => catalog?.decades.find((d) => d.id === decade), [catalog, decade]);
  const todo = plan ? plan.raw + plan.jpeg : 0;

  const choose = async () => {
    const dir = await open({ directory: true, defaultPath: folder || undefined });
    if (typeof dir === 'string') setFolder(dir);
  };

  const run = async () => {
    setBusy(true);
    setError(null);
    setResult(null);
    setProgress(null);
    try {
      setResult(await rezeptbuch.run(folder, film, decade, source, exposure));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const close = () => {
    if (busy) return;
    onClose();
  };

  const selectClass = 'w-full bg-bg-primary rounded-md px-2 py-1.5 text-sm';

  return (
    <WfModal
      isOpen={isOpen}
      onClose={close}
      title={catalog ? wt('rezeptbuch.titleCamera', { camera: catalog.cameraName }) : wt('rezeptbuch.title')}
      chapter="rezeptbuch"
      footer={
        busy ? (
          <Button className="bg-bg-primary text-text-primary" onClick={() => rezeptbuch.cancel()}>
            {wt('common.cancel')}
          </Button>
        ) : (
          <>
            {result && (
              <Button
                className="bg-bg-primary text-text-primary"
                onClick={() => (onOpenFolder(resultFolder(result)), onClose())}
              >
                {wt('rezeptbuch.openResult')}
              </Button>
            )}
            <Button className="bg-bg-primary text-text-primary" onClick={onClose}>
              {wt('common.close')}
            </Button>
            <Button onClick={run} disabled={!plan || todo === 0}>
              {wt('rezeptbuch.run')}
            </Button>
          </>
        )
      }
    >
      <div className="space-y-4 text-sm">
        <p className="text-text-secondary">{wt('rezeptbuch.intro')}</p>

        <div className="space-y-1">
          <label className="text-xs text-text-secondary">{wt('rezeptbuch.folder')}</label>
          <div className="flex gap-2">
            <input
              className="flex-1 bg-bg-primary rounded-md px-2 py-1.5 text-sm"
              value={folder}
              onChange={(e) => setFolder(e.target.value)}
              disabled={busy}
            />
            <Button className="bg-bg-primary text-text-primary" onClick={choose} disabled={busy}>
              <FolderOpen size={16} />
              {wt('common.choose')}
            </Button>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs text-text-secondary">{wt('rezeptbuch.film')}</label>
            <select className={selectClass} value={film} onChange={(e) => setFilm(e.target.value)} disabled={busy}>
              {catalog?.films.map((f) => (
                <option key={f.id} value={f.id}>
                  {f.name}
                </option>
              ))}
            </select>
          </div>
          <div className="space-y-1">
            <label className="text-xs text-text-secondary">{wt('rezeptbuch.decade')}</label>
            <select className={selectClass} value={decade} onChange={(e) => setDecade(e.target.value)} disabled={busy}>
              <option value="">{wt('rezeptbuch.noDecade')}</option>
              {catalog?.decades.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
          </div>
        </div>
        {(filmEntry || decadeEntry) && (
          <p className="text-xs text-text-secondary">
            {[filmEntry?.description, decadeEntry?.description].filter(Boolean).join(' ')}
          </p>
        )}

        <div className="grid grid-cols-2 gap-3">
          <div className="space-y-1">
            <label className="text-xs text-text-secondary">{wt('rezeptbuch.source')}</label>
            <select
              className={selectClass}
              value={source}
              onChange={(e) => setSource(e.target.value as Source)}
              disabled={busy}
            >
              <option value="auto">{wt('rezeptbuch.sourceAuto')}</option>
              <option value="raw">{wt('rezeptbuch.sourceRaw')}</option>
              <option value="jpeg">{wt('rezeptbuch.sourceJpeg')}</option>
            </select>
          </div>
          <div className="space-y-1">
            <label className="text-xs text-text-secondary">
              {wt('rezeptbuch.exposure', { value: (exposure > 0 ? '+' : '') + exposure.toFixed(1) })}
            </label>
            <input
              type="range"
              className="w-full"
              min={-2}
              max={2}
              step={0.1}
              value={exposure}
              onChange={(e) => setExposure(Number(e.target.value))}
              onDoubleClick={() => setExposure(0)}
              disabled={busy}
            />
          </div>
        </div>

        {plan && !busy && !result && (
          <div className="rounded-md bg-bg-primary px-3 py-2 space-y-1">
            <p>{wt('rezeptbuch.plan', { raw: plan.raw, jpeg: plan.jpeg, done: plan.done })}</p>
            {(plan.raw > 0 || plan.jpeg === 0) && (
              <p className="text-xs text-text-secondary break-all">{wt('rezeptbuch.target', { path: plan.output })}</p>
            )}
            {plan.jpeg > 0 && (
              <p className="text-xs text-text-secondary break-all">
                {wt('rezeptbuch.targetJpeg', { path: plan.outputJpeg })}
              </p>
            )}
            {todo === 0 && <p className="text-amber-400">{wt('rezeptbuch.nothing')}</p>}
          </div>
        )}

        {busy && (
          <div className="flex items-center gap-2">
            <Loader2 className="animate-spin" size={16} />
            <span>
              {progress
                ? wt('rezeptbuch.progress', { current: progress.current, total: progress.total })
                : wt('common.working')}
            </span>
          </div>
        )}

        {result && (
          <div className="rounded-md bg-bg-primary px-3 py-2 space-y-1">
            {result.cancelled ? (
              <p className="text-amber-400">{wt('rezeptbuch.cancelled')}</p>
            ) : (
              <p className="text-green-400">{wt('rezeptbuch.done', { count: result.raw + result.jpeg })}</p>
            )}
            <p className="text-xs text-text-secondary break-all">{resultFolder(result)}</p>
          </div>
        )}

        {error && <p className="text-red-400 break-all">{error}</p>}
        <p className="text-xs text-text-secondary">{wt('rezeptbuch.safe')}</p>
      </div>
    </WfModal>
  );
}
