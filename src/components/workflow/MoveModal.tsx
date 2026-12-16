import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { Loader2 } from 'lucide-react';
import Button from '../ui/Button';
import WfModal, { useWT } from './WfModal';
import { MovePlan, MoveResult, Progress, wf } from './workflowStore';

interface Props {
  isOpen: boolean;
  onClose(): void;
  folder: string | null;
  paths: string[];
  onDone(): void;
}

function List({ title, items, tone }: { title: string; items: string[]; tone?: string }) {
  if (items.length === 0) return null;
  return (
    <div className="mt-2">
      <p className={`text-sm font-semibold ${tone ?? ''}`}>
        {title} ({items.length})
      </p>
      <ul className="text-xs text-text-secondary max-h-32 overflow-y-auto">
        {items.map((s) => (
          <li key={s}>{s}</li>
        ))}
      </ul>
    </div>
  );
}

export default function MoveModal({ isOpen, onClose, folder, paths, onDone }: Props) {
  const wt = useWT();
  const [plan, setPlan] = useState<MovePlan | null>(null);
  const [result, setResult] = useState<MoveResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [eventTargets, setEventTargets] = useState<Record<string, string>>({});
  const [progress, setProgress] = useState<Progress | null>(null);

  const request = () => ({ folder: folder ?? '', paths, eventTargets });

  const loadPlan = async (targets = eventTargets) => {
    if (!folder) return;
    setBusy(true);
    setError(null);
    try {
      setPlan(await wf.movePlan({ folder, paths, eventTargets: targets }));
    } catch (e: any) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    if (isOpen) {
      setPlan(null);
      setResult(null);
      setEventTargets({});
      loadPlan({});
    }
  }, [isOpen]);

  useEffect(() => {
    const un = listen<Progress>('workflow-progress', (e) => setProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);

  // Results add up when the move runs again to settle images edited in both places.
  // the second run meets the partner files of the first again: list each file once
  const both = (a: string[], b: string[]) => [...new Set([...a, ...b])];
  const merge = (a: MoveResult | null, b: MoveResult): MoveResult =>
    a
      ? {
          ...b,
          groupsDone: a.groupsDone + b.groupsDone,
          filesCopied: a.filesCopied + b.filesCopied,
          trashedFiles: a.trashedFiles + b.trashedFiles,
          alreadyArchived: a.alreadyArchived + b.alreadyArchived,
          collisions: both(a.collisions, b.collisions),
          renamed: both(a.renamed, b.renamed),
          finalReplaced: both(a.finalReplaced, b.finalReplaced),
          promoted: both(a.promoted, b.promoted),
          editsTaken: both(a.editsTaken, b.editsTaken),
          errors: [...a.errors, ...b.errors],
        }
      : b;

  const run = async (editChoice = '') => {
    setBusy(true);
    setError(null);
    try {
      const next = await wf.moveRun({ ...request(), editChoice });
      setResult((previous) => merge(editChoice ? previous : null, next));
      onDone();
    } catch (e: any) {
      setError(String(e));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const destLabel = (label: string) => wt(`dest.${label.charAt(0).toLowerCase()}${label.slice(1)}`);
  const conflictsOpen = plan?.eventConflicts.some((c) => !(c.name in eventTargets)) ?? false;
  const nothing = plan && plan.lines.length === 0 && plan.trashFiles === 0;

  const footer = result ? (
    <Button onClick={onClose}>{wt('common.close')}</Button>
  ) : (
    <>
      <Button className="bg-bg-primary text-text-primary" onClick={onClose}>
        {wt('common.cancel')}
      </Button>
      <Button onClick={() => run()} disabled={busy || !plan || conflictsOpen || !!nothing}>
        {wt('move.start')}
      </Button>
    </>
  );

  return (
    <WfModal isOpen={isOpen} onClose={onClose} title={wt('move.title')} chapter="umzug" wide footer={footer}>
      <p className="text-xs text-text-secondary mb-3">
        {wt('move.source', { folder: folder ?? '-' })}{' '}
        {paths.length > 0 ? wt('move.onlySelected', { count: paths.length }) : wt('move.wholeFolder')}
      </p>
      {error && <p className="text-red-400 text-sm mb-3 whitespace-pre-wrap">{error}</p>}
      {busy && (
        <div className="flex items-center gap-2 text-sm text-text-secondary mb-3">
          <Loader2 size={16} className="animate-spin" />
          {progress && progress.total > 0 ? `${progress.current} / ${progress.total}` : wt('common.working')}
        </div>
      )}

      {plan && !result && (
        <>
          {plan.eventConflicts.map((c) => (
            <div key={c.name} className="mb-3 p-3 rounded-md bg-bg-primary text-sm">
              <p className="mb-2">{wt('move.eventConflict', { name: c.name })}</p>
              <label className="flex items-center gap-2">
                <input
                  type="radio"
                  name={`ev-${c.name}`}
                  checked={eventTargets[c.name] === ''}
                  onChange={() => {
                    const t = { ...eventTargets, [c.name]: '' };
                    setEventTargets(t);
                  }}
                />
                {wt('move.eventNew', { folder: c.planned })}
              </label>
              {c.existing.map((ex) => (
                <label key={ex} className="flex items-center gap-2">
                  <input
                    type="radio"
                    name={`ev-${c.name}`}
                    checked={eventTargets[c.name] === ex}
                    onChange={() => {
                      const t = { ...eventTargets, [c.name]: ex };
                      setEventTargets(t);
                      loadPlan(t);
                    }}
                  />
                  {ex}
                </label>
              ))}
            </div>
          ))}
          {nothing ? (
            <p className="text-sm">{wt('move.nothing')}</p>
          ) : (
            <table className="w-full text-sm">
              <thead className="text-text-secondary text-left">
                <tr>
                  <th>{wt('move.colTarget')}</th>
                  <th>{wt('move.colKind')}</th>
                  <th className="text-right">{wt('move.colPairs')}</th>
                  <th className="text-right">{wt('move.colFiles')}</th>
                </tr>
              </thead>
              <tbody>
                {plan.lines.map((l) => (
                  <tr key={l.target}>
                    <td className="pr-2 break-all">{l.target}</td>
                    <td className="pr-2">{destLabel(l.label)}</td>
                    <td className="text-right">{l.groups}</td>
                    <td className="text-right">{l.files}</td>
                  </tr>
                ))}
                {plan.trashFiles > 0 && (
                  <tr>
                    <td className="pr-2">{wt('move.trash')}</td>
                    <td />
                    <td className="text-right">{plan.trashGroups}</td>
                    <td className="text-right">{plan.trashFiles}</td>
                  </tr>
                )}
              </tbody>
            </table>
          )}
          <p className="text-xs text-text-secondary mt-3">{wt('move.confirmHint')}</p>
          {plan.unrated > 0 && (
            <p className="text-sm text-amber-400 mt-2">{wt('move.unrated', { count: plan.unrated })}</p>
          )}
        </>
      )}

      {result && (
        <div className="text-sm">
          <p className={result.errors.length ? 'text-amber-400 font-semibold' : 'text-green-400 font-semibold'}>
            {wt('move.resultDone', {
              groups: result.groupsDone,
              files: result.filesCopied,
              trashed: result.trashedFiles,
            })}
          </p>
          {result.alreadyArchived > 0 && <p>{wt('move.alreadyArchived', { count: result.alreadyArchived })}</p>}
          <List title={wt('move.editsTaken')} items={result.editsTaken} />
          {result.editConflicts.length > 0 && (
            <div className="my-3 p-3 rounded-md bg-bg-primary">
              <List title={wt('move.editConflicts')} items={result.editConflicts} tone="text-amber-400" />
              <p className="mt-2">{wt('move.editConflictsHint')}</p>
              <div className="flex gap-2 mt-2">
                <Button onClick={() => run('take')} disabled={busy}>
                  {wt('move.editTake')}
                </Button>
                <Button className="bg-surface text-text-primary" onClick={() => run('keep')} disabled={busy}>
                  {wt('move.editKeep')}
                </Button>
              </div>
            </div>
          )}
          <List title={wt('move.promoted')} items={result.promoted} />
          <List title={wt('move.collisions')} items={result.collisions} />
          <List title={wt('move.renamed')} items={result.renamed} tone="text-amber-400" />
          <List title={wt('move.finalReplaced')} items={result.finalReplaced} />
          <List title={wt('move.errors')} items={result.errors} tone="text-red-400" />
          {result.errors.length > 0 && <p className="text-red-400 mt-1">{wt('move.errorsKept')}</p>}
          {result.unrated > 0 && <p className="text-amber-400 mt-2">{wt('move.unrated', { count: result.unrated })}</p>}
          <List title={wt('move.foreign')} items={result.foreign} />
        </div>
      )}
    </WfModal>
  );
}
