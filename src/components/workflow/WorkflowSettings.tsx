import { ReactNode, useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { ArrowDown, ArrowUp, BookOpen, FolderOpen, Loader2, Plus, Trash2 } from 'lucide-react';
import Button from '../ui/Button';
import Switch from '../ui/Switch';
import UsageSection from './UsageSection';
import WfModal, { HelpButton, useWT } from './WfModal';
import {
  activeProfile,
  Dest,
  DupGroup,
  Profile,
  Progress,
  ScanReport,
  useWorkflowStore,
  wf,
  WorkflowConfig,
} from './workflowStore';

const DESTS: Dest[] = ['finalRaw', 'final', 'main', 'backlog', 'trash', 'stay'];

function Section({ title, chapter, children }: { title: string; chapter: string; children: ReactNode }) {
  return (
    <section className="p-5 bg-surface rounded-xl space-y-3">
      <div className="flex items-center">
        <h3 className="text-lg font-semibold flex-1">{title}</h3>
        <HelpButton chapter={chapter} />
      </div>
      {children}
    </section>
  );
}

function PathField({ label, value, onChange }: { label: string; value: string; onChange(v: string): void }) {
  const wt = useWT();
  return (
    <div className="flex items-center gap-2">
      <span className="text-sm w-56 shrink-0 text-text-secondary">{label}</span>
      <input className="flex-1 bg-bg-primary rounded-md px-2 py-1.5 text-sm" value={value} onChange={(e) => onChange(e.target.value)} />
      <button
        className="p-2 rounded-md hover:bg-bg-primary"
        data-tooltip={wt('common.choose')}
        onClick={async () => {
          const dir = await open({ directory: true, defaultPath: value || undefined });
          if (typeof dir === 'string') onChange(dir);
        }}
      >
        <FolderOpen size={16} />
      </button>
    </div>
  );
}

function TextField({ label, value, onChange }: { label: string; value: string; onChange(v: string): void }) {
  return (
    <div className="flex items-center gap-2">
      <span className="text-sm w-56 shrink-0 text-text-secondary">{label}</span>
      <input className="flex-1 bg-bg-primary rounded-md px-2 py-1.5 text-sm" value={value} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}

function DuplicatesDialog({ isOpen, onClose }: { isOpen: boolean; onClose(): void }) {
  const wt = useWT();
  const [groups, setGroups] = useState<DupGroup[] | null>(null);
  const [excluded, setExcluded] = useState<Set<number>>(new Set());
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);
  useEffect(() => {
    if (!isOpen) return;
    setGroups(null);
    setMsg(null);
    setExcluded(new Set());
    setBusy(true);
    wf.duplicates()
      .then(setGroups)
      .catch((e) => setMsg(String(e)))
      .finally(() => setBusy(false));
  }, [isOpen]);
  const setKeep = (gi: number, path: string) =>
    setGroups((gs) => gs!.map((g, i) => (i === gi ? { ...g, files: g.files.map((f) => ({ ...f, keep: f.path === path })) } : g)));
  const apply = async () => {
    if (!groups) return;
    setBusy(true);
    try {
      const chosen = groups.filter((g, i) => !excluded.has(i) && g.files.some((f) => f.keep));
      const r = await wf.duplicatesApply(chosen);
      setMsg(wt('dups.applied', { count: r.trashed }) + (r.errors.length ? `\n${r.errors.join('\n')}` : ''));
      setGroups(null);
    } catch (e: any) {
      setMsg(String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <WfModal
      isOpen={isOpen}
      onClose={onClose}
      title={wt('dups.title')}
      chapter="bestand"
      wide
      footer={
        <>
          <Button className="bg-bg-primary text-text-primary" onClick={onClose}>
            {wt('common.close')}
          </Button>
          {groups && groups.length > 0 && (
            <Button onClick={apply} disabled={busy}>
              {wt('dups.apply')}
            </Button>
          )}
        </>
      }
    >
      {busy && <Loader2 className="animate-spin" size={18} />}
      {msg && <p className="text-sm whitespace-pre-wrap mb-3">{msg}</p>}
      {groups && groups.length === 0 && <p className="text-sm">{wt('dups.none')}</p>}
      {groups && groups.length > 0 && (
        <>
          <p className="text-sm text-text-secondary mb-3">{wt('dups.hint', { count: groups.length })}</p>
          <div className="space-y-3">
            {groups.map((g, gi) => (
              <div key={gi} className="p-3 rounded-md bg-bg-primary text-xs">
                <label className="flex items-center gap-2 mb-1 font-semibold text-sm">
                  <input
                    type="checkbox"
                    checked={!excluded.has(gi)}
                    onChange={(e) => {
                      const s = new Set(excluded);
                      if (e.target.checked) s.delete(gi);
                      else s.add(gi);
                      setExcluded(s);
                    }}
                  />
                  {g.sure ? wt('dups.sure') : wt('dups.suspect')} · {g.area}
                </label>
                {g.files.map((f) => (
                  <label key={f.path} className="flex items-center gap-2 pl-6">
                    <input type="radio" name={`dup-${gi}`} checked={f.keep} onChange={() => setKeep(gi, f.path)} />
                    <span className="break-all">{f.path}</span>
                    <span className="text-text-secondary">
                      {'★'.repeat(Math.max(0, f.rating))} {wt(`dups.class.${f.class}`)}
                    </span>
                  </label>
                ))}
              </div>
            ))}
          </div>
        </>
      )}
    </WfModal>
  );
}

export default function WorkflowSettings() {
  const wt = useWT();
  const stored = useWorkflowStore((s) => s.config);
  const [draft, setDraft] = useState<WorkflowConfig | null>(null);
  const [saved, setSaved] = useState(false);
  const [scan, setScan] = useState<{ busy: boolean; progress?: Progress; report?: ScanReport; error?: string }>({ busy: false });
  const [dupOpen, setDupOpen] = useState(false);

  useEffect(() => {
    if (stored) setDraft(structuredClone(stored));
    else useWorkflowStore.getState().load();
  }, [stored]);

  useEffect(() => {
    const un = listen<Progress>('workflow-progress', (e) => {
      if (e.payload.phase.startsWith('scan')) setScan((s) => ({ ...s, progress: e.payload }));
    });
    return () => {
      un.then((f) => f());
    };
  }, []);

  if (!draft) return <Loader2 className="animate-spin" />;
  const profile = activeProfile(draft)!;
  const setP = (fn: (p: Profile) => Profile) => {
    setSaved(false);
    setDraft({ ...draft, profiles: draft.profiles.map((p) => (p.name === profile.name ? fn(p) : p)) });
  };
  const setImport = (patch: Partial<Profile['import']>) => setP((p) => ({ ...p, import: { ...p.import, ...patch } }));
  const save = async () => {
    await useWorkflowStore.getState().save(draft);
    setSaved(true);
  };
  const uniqueName = (base: string) => {
    let n = base;
    let i = 2;
    while (draft.profiles.some((p) => p.name === n)) n = `${base} ${i++}`;
    return n;
  };

  const runScan = async () => {
    await useWorkflowStore.getState().save(draft);
    setScan({ busy: true });
    try {
      const report = await wf.inventoryScan();
      setScan({ busy: false, report });
    } catch (e: any) {
      setScan({ busy: false, error: String(e) });
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-3">
        <Button onClick={save}>{wt('settings.save')}</Button>
        {saved && <span className="text-sm text-green-400">{wt('settings.saved')}</span>}
        <span className="flex-1" />
        <Button className="bg-surface text-text-primary" onClick={() => useWorkflowStore.getState().set({ manualChapter: 'inhalt' })}>
          <BookOpen size={16} />
          {wt('panel.manual')}
        </Button>
      </div>

      <Section title={wt('settings.profiles')} chapter="profile">
        <div className="flex items-center gap-2 flex-wrap">
          <select
            className="bg-bg-primary rounded-md px-2 py-1.5 text-sm"
            value={draft.activeProfile}
            onChange={(e) => setDraft({ ...draft, activeProfile: e.target.value })}
          >
            {draft.profiles.map((p) => (
              <option key={p.name}>{p.name}</option>
            ))}
          </select>
          <Button
            className="bg-bg-primary text-text-primary text-sm"
            onClick={() => {
              const name = uniqueName(`${profile.name} Kopie`);
              setDraft({ ...draft, activeProfile: name, profiles: [...draft.profiles, { ...structuredClone(profile), name }] });
            }}
          >
            {wt('settings.copyProfile')}
          </Button>
          <Button
            className="bg-bg-primary text-text-primary text-sm"
            onClick={async () => {
              const fresh = await wf.defaultProfile(false);
              const name = uniqueName(wt('settings.newProfileName'));
              setDraft({ ...draft, activeProfile: name, profiles: [...draft.profiles, { ...fresh, name }] });
            }}
          >
            {wt('settings.newProfile')}
          </Button>
          <Button
            className="bg-bg-primary text-text-primary text-sm"
            disabled={draft.profiles.length < 2}
            onClick={() => {
              if (!window.confirm(wt('settings.deleteProfileConfirm', { name: profile.name }))) return;
              const rest = draft.profiles.filter((p) => p.name !== profile.name);
              setDraft({ ...draft, profiles: rest, activeProfile: rest[0].name });
            }}
          >
            {wt('settings.deleteProfile')}
          </Button>
        </div>
        <TextField
          label={wt('settings.profileName')}
          value={profile.name}
          onChange={(v) => {
            if (!v.trim() || draft.profiles.some((p) => p.name === v && p !== profile)) return;
            setDraft({
              ...draft,
              activeProfile: v,
              profiles: draft.profiles.map((p) => (p.name === profile.name ? { ...p, name: v } : p)),
            });
          }}
        />
        <p className="text-xs text-text-secondary">{wt('settings.profileHint')}</p>
      </Section>

      <Section title={wt('settings.folders')} chapter="einstellungen">
        <PathField label={wt('settings.inbox')} value={profile.inbox} onChange={(v) => setP((p) => ({ ...p, inbox: v }))} />
        <PathField label={wt('settings.archiveRoot')} value={profile.archiveRoot} onChange={(v) => setP((p) => ({ ...p, archiveRoot: v }))} />
        <PathField label={wt('settings.projectsRoot')} value={profile.projectsRoot} onChange={(v) => setP((p) => ({ ...p, projectsRoot: v }))} />
        <PathField label={wt('settings.trashRoot')} value={profile.trashRoot} onChange={(v) => setP((p) => ({ ...p, trashRoot: v }))} />
        <TextField label={wt('settings.backlogName')} value={profile.backlogName} onChange={(v) => setP((p) => ({ ...p, backlogName: v }))} />
        <TextField label={wt('settings.finalName')} value={profile.finalName} onChange={(v) => setP((p) => ({ ...p, finalName: v }))} />
        <TextField label={wt('settings.finalRawName')} value={profile.finalRawName} onChange={(v) => setP((p) => ({ ...p, finalRawName: v }))} />
        <TextField label={wt('settings.monthFormat')} value={profile.monthFormat} onChange={(v) => setP((p) => ({ ...p, monthFormat: v }))} />
      </Section>

      <Section title={wt('settings.import')} chapter="import">
        <PathField label={wt('import.source')} value={profile.import.source} onChange={(v) => setImport({ source: v })} />
        <TextField label={wt('settings.template')} value={profile.import.template} onChange={(v) => setImport({ template: v })} />
        <p className="text-xs text-text-secondary">{wt('settings.templateHint')}</p>
        <Switch label={wt('settings.verify')} checked={profile.import.verify} onChange={(v) => setImport({ verify: v })} />
        <Switch label={wt('settings.skipTrashed')} checked={profile.import.skipTrashed} onChange={(v) => setImport({ skipTrashed: v })} />
        <Switch label={wt('settings.filterEnabled')} checked={profile.import.filterEnabled} onChange={(v) => setImport({ filterEnabled: v })} />
        {profile.import.filterEnabled && (
          <TextField label={wt('settings.filter')} value={profile.import.filter} onChange={(v) => setImport({ filter: v })} />
        )}
        <Switch label={wt('settings.dateRange')} checked={profile.import.dateRangeEnabled} onChange={(v) => setImport({ dateRangeEnabled: v })} />
        {profile.import.dateRangeEnabled && (
          <div className="flex gap-3 text-sm">
            <input type="date" className="bg-bg-primary rounded-md px-2 py-1" value={profile.import.dateFrom} onChange={(e) => setImport({ dateFrom: e.target.value })} />
            <input type="date" className="bg-bg-primary rounded-md px-2 py-1" value={profile.import.dateTo} onChange={(e) => setImport({ dateTo: e.target.value })} />
          </div>
        )}
        <p className="text-sm font-semibold pt-2">{wt('settings.cameraList')}</p>
        <table className="text-sm w-full">
          <thead className="text-text-secondary text-left">
            <tr>
              <th>{wt('settings.cameraShort')}</th>
              <th>{wt('settings.cameraExif')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {profile.import.cameras.map((c, i) => (
              <tr key={i}>
                <td className="pr-2">
                  <input
                    className="bg-bg-primary rounded-md px-2 py-1 w-40"
                    value={c.short}
                    onChange={(e) => setImport({ cameras: profile.import.cameras.map((x, j) => (j === i ? { ...x, short: e.target.value } : x)) })}
                  />
                </td>
                <td className="pr-2">
                  <input
                    className="bg-bg-primary rounded-md px-2 py-1 w-full"
                    value={c.exifName}
                    placeholder={wt('settings.cameraExifPlaceholder')}
                    onChange={(e) => setImport({ cameras: profile.import.cameras.map((x, j) => (j === i ? { ...x, exifName: e.target.value } : x)) })}
                  />
                </td>
                <td>
                  <button className="p-1 hover:text-red-400" onClick={() => setImport({ cameras: profile.import.cameras.filter((_, j) => j !== i) })}>
                    <Trash2 size={14} />
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        <Button className="bg-bg-primary text-text-primary text-sm" onClick={() => setImport({ cameras: [...profile.import.cameras, { short: '', exifName: '' }] })}>
          <Plus size={14} />
          {wt('settings.addCamera')}
        </Button>
      </Section>

      <Section title={wt('settings.rules')} chapter="umzug">
        <table className="text-sm">
          <thead className="text-text-secondary text-left">
            <tr>
              <th className="pr-4">{wt('settings.rating')}</th>
              <th className="pr-4">RAW</th>
              <th>JPG</th>
            </tr>
          </thead>
          <tbody>
            {profile.rules.map((r, i) => (
              <tr key={r.rating}>
                <td className="pr-4">{r.rating === -1 ? wt('settings.rejected') : '★'.repeat(r.rating)}</td>
                {(['raw', 'jpg'] as const).map((k) => (
                  <td key={k} className="pr-4 py-0.5">
                    <select
                      className="bg-bg-primary rounded-md px-2 py-1"
                      value={r[k]}
                      onChange={(e) => setP((p) => ({ ...p, rules: p.rules.map((x, j) => (j === i ? { ...x, [k]: e.target.value as Dest } : x)) }))}
                    >
                      {DESTS.map((d) => (
                        <option key={d} value={d}>
                          {wt(`dest.${d}`)}
                        </option>
                      ))}
                    </select>
                  </td>
                ))}
              </tr>
            ))}
            <tr>
              <td className="pr-4 text-text-secondary">{wt('settings.unrated')}</td>
              <td colSpan={2} className="text-text-secondary">
                {wt('dest.stay')}
              </td>
            </tr>
          </tbody>
        </table>
        <Switch
          label={wt('settings.missingPartner')}
          checked={profile.missingPartnerToMain}
          onChange={(v) => setP((p) => ({ ...p, missingPartnerToMain: v }))}
        />
      </Section>

      <Section title={wt('settings.filingTypes')} chapter="ablagearten">
        <p className="text-sm font-semibold">{wt('settings.projects')}</p>
        <table className="text-sm w-full">
          <thead className="text-text-secondary text-left">
            <tr>
              <th>{wt('settings.projectName')}</th>
              <th>{wt('settings.projectFolder')}</th>
              <th>{wt('settings.projectPage')}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {profile.projects.map((pr, i) => {
              const upd = (patch: Partial<typeof pr>) =>
                setP((p) => ({ ...p, projects: p.projects.map((x, j) => (j === i ? { ...x, ...patch } : x)) }));
              const move = (d: number) =>
                setP((p) => {
                  const list = [...p.projects];
                  const t = i + d;
                  if (t < 0 || t >= list.length) return p;
                  [list[i], list[t]] = [list[t], list[i]];
                  return { ...p, projects: list };
                });
              return (
                <tr key={i}>
                  <td className="pr-2">
                    <input className="bg-bg-primary rounded-md px-2 py-1 w-40" value={pr.name} onChange={(e) => upd({ name: e.target.value })} />
                  </td>
                  <td className="pr-2">
                    <input
                      className="bg-bg-primary rounded-md px-2 py-1 w-full"
                      value={pr.folder}
                      placeholder={`${profile.projectsRoot}\\${pr.name}`}
                      onChange={(e) => upd({ folder: e.target.value })}
                    />
                  </td>
                  <td className="pr-2">
                    <select className="bg-bg-primary rounded-md px-2 py-1" value={pr.page || 1} onChange={(e) => upd({ page: Number(e.target.value) })}>
                      <option value={1}>1</option>
                      <option value={2}>2</option>
                    </select>
                  </td>
                  <td className="whitespace-nowrap">
                    <button className="p-1" onClick={() => move(-1)}>
                      <ArrowUp size={14} />
                    </button>
                    <button className="p-1" onClick={() => move(1)}>
                      <ArrowDown size={14} />
                    </button>
                    <button className="p-1 hover:text-red-400" onClick={() => setP((p) => ({ ...p, projects: p.projects.filter((_, j) => j !== i) }))}>
                      <Trash2 size={14} />
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
        <Button
          className="bg-bg-primary text-text-primary text-sm"
          onClick={() => setP((p) => ({ ...p, projects: [...p.projects, { name: '', folder: '', page: 1 }] }))}
        >
          <Plus size={14} />
          {wt('settings.addProject')}
        </Button>
        <p className="text-sm font-semibold pt-3">{wt('settings.events')}</p>
        {profile.events.length === 0 && <p className="text-xs text-text-secondary">{wt('settings.noEvents')}</p>}
        <ul className="text-sm space-y-1">
          {[...profile.events]
            .sort((a, b) => b.lastUsed - a.lastUsed)
            .map((ev) => (
              <li key={ev.name} className="flex items-center gap-2">
                <span className="flex-1">{ev.name}</span>
                <button className="p-1 hover:text-red-400" onClick={() => setP((p) => ({ ...p, events: p.events.filter((x) => x.name !== ev.name) }))}>
                  <Trash2 size={14} />
                </button>
              </li>
            ))}
        </ul>
      </Section>

      <Section title={wt('settings.inventory')} chapter="bestand">
        <p className="text-sm text-text-secondary">{wt('settings.scanFolders')}</p>
        {profile.scanFolders.map((f, i) => (
          <div key={i} className="flex items-center gap-2">
            <div className="flex-1">
              <PathField
                label={`${i + 1}.`}
                value={f}
                onChange={(v) => setP((p) => ({ ...p, scanFolders: p.scanFolders.map((x, j) => (j === i ? v : x)) }))}
              />
            </div>
            <button className="p-1 hover:text-red-400" onClick={() => setP((p) => ({ ...p, scanFolders: p.scanFolders.filter((_, j) => j !== i) }))}>
              <Trash2 size={14} />
            </button>
          </div>
        ))}
        <Button className="bg-bg-primary text-text-primary text-sm" onClick={() => setP((p) => ({ ...p, scanFolders: [...p.scanFolders, ''] }))}>
          <Plus size={14} />
          {wt('settings.addScanFolder')}
        </Button>
        <p className="text-sm text-text-secondary pt-2">{wt('settings.keepRank')}</p>
        <ol className="text-sm list-decimal pl-5">
          {profile.keepRank.map((r, i) => (
            <li key={r}>
              <span className="inline-flex items-center gap-1">
                {wt(`dups.class.${r}`)}
                <button
                  className="p-0.5"
                  onClick={() =>
                    setP((p) => {
                      const l = [...p.keepRank];
                      if (i > 0) [l[i - 1], l[i]] = [l[i], l[i - 1]];
                      return { ...p, keepRank: l };
                    })
                  }
                >
                  <ArrowUp size={12} />
                </button>
              </span>
            </li>
          ))}
        </ol>
        <div className="flex items-center gap-2">
          <span className="text-sm w-56 text-text-secondary">{wt('settings.trashDays')}</span>
          <input
            type="number"
            min={0}
            className="w-24 bg-bg-primary rounded-md px-2 py-1 text-sm"
            value={profile.trashDays}
            onChange={(e) => setP((p) => ({ ...p, trashDays: Math.max(0, Number(e.target.value) || 0) }))}
          />
        </div>
        <div className="flex gap-2 flex-wrap pt-2">
          <Button onClick={runScan} disabled={scan.busy}>
            {wt('settings.initInventory')}
          </Button>
          {scan.busy && (
            <Button className="bg-bg-primary text-text-primary" onClick={() => wf.inventoryCancel()}>
              {wt('common.cancel')}
            </Button>
          )}
          <Button className="bg-bg-primary text-text-primary" onClick={() => setDupOpen(true)} disabled={scan.busy}>
            {wt('settings.findDuplicates')}
          </Button>
        </div>
        {scan.busy && (
          <p className="text-sm text-text-secondary flex items-center gap-2">
            <Loader2 size={14} className="animate-spin" />
            {scan.progress?.phase === 'scan' && scan.progress.total > 0
              ? wt('settings.scanProgress', { current: scan.progress.current, total: scan.progress.total })
              : wt('settings.scanListing', { folder: scan.progress?.name ?? '' })}
          </p>
        )}
        {scan.report && (
          <p className="text-sm">
            {scan.report.cancelled
              ? wt('settings.scanCancelled', { added: scan.report.added })
              : wt('settings.scanDone', { ...scan.report })}
          </p>
        )}
        {scan.error && <p className="text-sm text-red-400">{scan.error}</p>}
      </Section>

      <UsageSection />
      <DuplicatesDialog isOpen={dupOpen} onClose={() => setDupOpen(false)} />
    </div>
  );
}
