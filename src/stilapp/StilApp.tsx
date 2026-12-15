/* eslint-disable i18next/no-literal-string -- the Stil-App is German only */
// Stil-App: the phone app. One picture, a row of looks with small previews,
// one strength slider and one save button. Nothing else from the editor.
import { Component, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { FolderOpen, Save } from 'lucide-react';
import { Adjustments, INITIAL_ADJUSTMENTS, normalizeLoadedAdjustments } from '../utils/adjustments';
import { mixAdjustments } from '../utils/presetMix';
import { amountLabel, outputFileName, saveMessage, StilNote } from './stilText';
import './StilApp.css';

interface Style {
  id: string;
  name: string;
  description: string;
  adjustments: Record<string, unknown>;
}

interface Group {
  id: string;
  name: string;
  styles: Style[];
}

interface OpenImage {
  path: string;
  name: string;
  base: Adjustments;
}

interface Saved {
  location: string;
  name: string;
}

// VITE_STIL_TEST_GROESSE=412x892 pins the screen to a phone's size for
// automated tests on a computer. It is never set in a normal build.
const TEST_FRAME: CSSProperties | undefined = (() => {
  const [width, height] = String(import.meta.env.VITE_STIL_TEST_GROESSE ?? '')
    .split('x')
    .map(Number);
  return width > 0 && height > 0 ? { right: 'auto', bottom: 'auto', width, height } : undefined;
})();

const NO_STYLE = '';
const THUMB_ADJUSTMENT_DROP = ['masks', 'aiPatches'] as const;

const errorText = (error: unknown): string =>
  typeof error === 'string' ? error : error instanceof Error ? `${error.message}\n${error.stack ?? ''}` : String(error);

const toUrl = (data: unknown): string =>
  URL.createObjectURL(new Blob([new Uint8Array(data as ArrayBuffer)], { type: 'image/jpeg' }));

const styleAdjustments = (image: OpenImage, style: Style | null, amount: number): Adjustments => {
  if (!style) return image.base;
  const patch: Record<string, unknown> = { ...style.adjustments };
  for (const key of THUMB_ADJUSTMENT_DROP) delete patch[key];
  return { ...image.base, ...mixAdjustments(patch, amount, image.base) };
};

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const area = document.createElement('textarea');
    area.value = text;
    document.body.appendChild(area);
    area.select();
    let done = false;
    try {
      done = document.execCommand('copy');
    } catch {
      done = false;
    }
    area.remove();
    return done;
  }
}

function CrashScreen({ report }: { report: string }) {
  const [copied, setCopied] = useState<boolean | null>(null);
  return (
    <div className="stil-root">
      <div className="stil-crash">
        <strong style={{ fontSize: 18 }}>Die App ist auf einen Fehler gestoßen</strong>
        <span>Der Bericht unten hilft beim Beheben. Bitte kopieren und an Claude weitergeben.</span>
        <pre>{report}</pre>
        <button className="stil-btn stil-btn-main" onClick={async () => setCopied(await copyText(report))}>
          Fehlerbericht kopieren
        </button>
        {copied !== null && (
          <span>{copied ? 'Kopiert.' : 'Kopieren ging nicht. Bitte den Text oben lange antippen und markieren.'}</span>
        )}
        <button className="stil-btn" onClick={() => window.location.reload()}>
          App neu starten
        </button>
      </div>
    </div>
  );
}

class CrashGuard extends Component<{ children: ReactNode }, { report: string | null }> {
  state = { report: null as string | null };

  static getDerivedStateFromError(error: unknown) {
    return { report: errorText(error) };
  }

  componentDidMount() {
    window.addEventListener('error', this.onError);
    window.addEventListener('unhandledrejection', this.onRejection);
  }

  componentWillUnmount() {
    window.removeEventListener('error', this.onError);
    window.removeEventListener('unhandledrejection', this.onRejection);
  }

  onError = (event: ErrorEvent) => {
    // Layout observers report a harmless notice through this channel.
    if (String(event.message).includes('ResizeObserver')) return;
    this.setState({ report: `${event.message}\n${event.filename}:${event.lineno}\n${errorText(event.error)}` });
  };

  onRejection = (event: PromiseRejectionEvent) => {
    this.setState({ report: errorText(event.reason) });
  };

  render() {
    return this.state.report ? <CrashScreen report={this.state.report} /> : this.props.children;
  }
}

function StilScreen() {
  const [groups, setGroups] = useState<Group[]>([]);
  const [groupId, setGroupId] = useState('');
  const [image, setImage] = useState<OpenImage | null>(null);
  const [styleId, setStyleId] = useState(NO_STYLE);
  const [amount, setAmount] = useState(100);
  const [previewUrl, setPreviewUrl] = useState<string | null>(null);
  const [originalUrl, setOriginalUrl] = useState<string | null>(null);
  const [thumbs, setThumbs] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState('');
  const [comparing, setComparing] = useState(false);
  const [note, setNote] = useState<StilNote | null>(null);
  const [copied, setCopied] = useState(false);

  const stageRef = useRef<HTMLDivElement | null>(null);
  const groupIdRef = useRef(groupId);
  groupIdRef.current = groupId;
  const originalUrlRef = useRef<string | null>(null);
  const stripRef = useRef<HTMLDivElement | null>(null);

  // The worker below reads the newest values through this ref, so a job that
  // starts late never renders an outdated look.
  const live = useRef({ image, styleId, amount, groups, thumbs, epoch: 0 });
  live.current.image = image;
  live.current.styleId = styleId;
  live.current.amount = amount;
  live.current.groups = groups;
  live.current.thumbs = thumbs;

  const jobs = useRef({
    running: false,
    previewWanted: false,
    saveWanted: false,
    thumbQueue: [] as Style[],
  });

  const allStyles = useMemo(() => groups.flatMap((g) => g.styles), [groups]);
  const activeGroup = groups.find((g) => g.id === groupId) ?? groups[0] ?? null;
  const activeStyle = allStyles.find((s) => s.id === styleId) ?? null;

  const findStyle = (id: string) => live.current.groups.flatMap((g) => g.styles).find((s) => s.id === id) ?? null;

  const previewSize = () => {
    const stage = stageRef.current;
    const side = stage ? Math.max(stage.clientWidth, stage.clientHeight) : 480;
    return Math.min(1600, Math.max(720, Math.round(side * Math.min(window.devicePixelRatio || 1, 3))));
  };

  const pump = useCallback(async () => {
    const queue = jobs.current;
    if (queue.running) return;
    queue.running = true;
    try {
      for (;;) {
        const { image: current, epoch } = live.current;
        if (!current) {
          queue.previewWanted = false;
          queue.saveWanted = false;
          queue.thumbQueue = [];
          break;
        }

        if (queue.saveWanted) {
          queue.saveWanted = false;
          const style = findStyle(live.current.styleId);
          setBusy('Speichert …');
          try {
            const saved = await invoke<Saved>('stil_save', {
              path: current.path,
              jsAdjustments: styleAdjustments(current, style, live.current.amount),
              fileName: outputFileName(current.name, style?.name ?? null),
            });
            setNote(saveMessage(saved.location, saved.name));
          } catch (error) {
            setNote({ kind: 'bad', text: 'Speichern hat nicht geklappt.', detail: errorText(error) });
          }
          setBusy('');
          continue;
        }

        if (queue.previewWanted) {
          queue.previewWanted = false;
          const wantedStyle = live.current.styleId;
          const style = findStyle(wantedStyle);
          setBusy('Rechnet …');
          try {
            const data = await invoke('stil_preview', {
              jsAdjustments: styleAdjustments(current, style, live.current.amount),
              maxDim: previewSize(),
            });
            if (epoch !== live.current.epoch) continue;
            const url = toUrl(data);
            setPreviewUrl((old) => {
              if (old && old !== originalUrlRef.current) URL.revokeObjectURL(old);
              return url;
            });
            if (wantedStyle === NO_STYLE) {
              originalUrlRef.current = url;
              setOriginalUrl(url);
            }
          } catch (error) {
            if (epoch === live.current.epoch) {
              setNote({ kind: 'bad', text: 'Die Vorschau konnte nicht berechnet werden.', detail: errorText(error) });
            }
          }
          if (!queue.previewWanted && !queue.saveWanted) setBusy('');
          continue;
        }

        const next = queue.thumbQueue.shift();
        if (!next) break;
        if (live.current.thumbs[next.id]) continue;
        try {
          const data = await invoke('generate_preset_preview', {
            jsAdjustments: styleAdjustments(current, next, 100),
          });
          if (epoch !== live.current.epoch) continue;
          const url = toUrl(data);
          live.current.thumbs = { ...live.current.thumbs, [next.id]: url };
          setThumbs((old) => ({ ...old, [next.id]: url }));
        } catch (error) {
          console.warn('Stil-App: preview tile failed', next.name, error);
        }
      }
    } finally {
      queue.running = false;
      setBusy('');
    }
  }, []);

  const wantPreview = useCallback(() => {
    jobs.current.previewWanted = true;
    void pump();
  }, [pump]);

  const queueThumbs = useCallback(
    (group: Group | null) => {
      if (!group) return;
      jobs.current.thumbQueue = group.styles.filter((s) => !live.current.thumbs[s.id]);
      void pump();
    },
    [pump],
  );

  useEffect(() => {
    // The program waits for this before it shows its window on a computer.
    invoke('frontend_ready').catch(() => undefined);
    invoke<Group[]>('stil_catalog')
      .then((list) => {
        setGroups(list);
        setGroupId((current) => current || list[0]?.id || '');
      })
      .catch((error) =>
        setNote({ kind: 'bad', text: 'Die Stile konnten nicht geladen werden.', detail: errorText(error) }),
      );
  }, []);

  const openPicture = useCallback(async () => {
    let picked: unknown;
    try {
      // VITE_STIL_TEST_BILD names a file for automated tests, where no one can
      // operate the system's file dialog. It is never set in a normal build.
      picked = import.meta.env.VITE_STIL_TEST_BILD || (await open({ multiple: false, title: 'RAW-Bild wählen' }));
    } catch (error) {
      setNote({ kind: 'bad', text: 'Die Dateiauswahl ließ sich nicht öffnen.', detail: errorText(error) });
      return;
    }
    const source = Array.isArray(picked) ? picked[0] : picked;
    if (typeof source !== 'string' || !source) return;

    live.current.epoch += 1;
    jobs.current.thumbQueue = [];
    jobs.current.previewWanted = false;
    setNote(null);
    setBusy('Bild wird geladen …');
    try {
      const opened = await invoke<{ path: string; name: string }>('stil_open', { source });
      await invoke('load_image', { path: opened.path });
      const defaults = await invoke<{ adjustments: Adjustments }>('get_default_adjustments', { path: opened.path });
      const base: Adjustments = {
        ...structuredClone(INITIAL_ADJUSTMENTS),
        ...normalizeLoadedAdjustments(defaults.adjustments),
      };
      Object.values(live.current.thumbs).forEach((url) => URL.revokeObjectURL(url));
      live.current.thumbs = {};
      live.current.epoch += 1;
      if (originalUrlRef.current) URL.revokeObjectURL(originalUrlRef.current);
      originalUrlRef.current = null;
      setThumbs({});
      setOriginalUrl(null);
      setPreviewUrl(null);
      setStyleId(NO_STYLE);
      setAmount(100);
      const next = { path: opened.path, name: opened.name, base };
      live.current.image = next;
      live.current.styleId = NO_STYLE;
      live.current.amount = 100;
      setImage(next);
      jobs.current.previewWanted = true;
      const group = live.current.groups.find((g) => g.id === groupIdRef.current) ?? live.current.groups[0] ?? null;
      jobs.current.thumbQueue = group ? [...group.styles] : [];
      void pump();
    } catch (error) {
      setBusy('');
      setNote({
        kind: 'bad',
        text: 'Dieses Bild konnte nicht geöffnet werden. Unterstützt werden RAW-Dateien (z. B. DNG, PEF, RW2, ORF, CR2, ARW, NEF) und JPG.',
        detail: errorText(error),
      });
    }
  }, [pump]);

  const pickGroup = (group: Group) => {
    setGroupId(group.id);
    stripRef.current?.scrollTo({ left: 0 });
    queueThumbs(group);
  };

  const pickStyle = (id: string) => {
    if (!image) return;
    live.current.styleId = id;
    live.current.amount = 100;
    setStyleId(id);
    setAmount(100);
    setNote(null);
    wantPreview();
  };

  const changeAmount = (value: number) => {
    live.current.amount = value;
    setAmount(value);
    wantPreview();
  };

  const save = () => {
    if (!image) return;
    setNote(null);
    jobs.current.saveWanted = true;
    void pump();
  };

  // The phone's back button: first close a message, otherwise leave the app.
  const noteRef = useRef(note);
  noteRef.current = note;
  useEffect(() => {
    const target = window as unknown as { __handleAndroidBack?: () => string };
    target.__handleAndroidBack = () => {
      if (noteRef.current) {
        setNote(null);
        return 'stay';
      }
      return 'leave';
    };
    return () => {
      delete target.__handleAndroidBack;
    };
  }, []);

  const showOriginal = comparing && originalUrl && styleId !== NO_STYLE;
  const shownUrl = showOriginal ? originalUrl : previewUrl;
  const isSaving = busy === 'Speichert …';
  const rangeStyle = { '--stil-fill': `${amount}%` } as CSSProperties;

  return (
    <div className="stil-root" style={TEST_FRAME}>
      <header className="stil-head">
        <div className="stil-title">
          Raw-o-mat Stile
          {image && <small>{image.name}</small>}
        </div>
        {image && (
          <button className="stil-btn" onClick={openPicture} disabled={isSaving}>
            <FolderOpen size={20} />
            Bild öffnen
          </button>
        )}
      </header>

      <div className="stil-stage" ref={stageRef}>
        {image ? (
          <>
            {shownUrl && <img src={shownUrl} alt="" draggable={false} />}
            <div className="stil-badge">{showOriginal ? 'Ohne Stil' : (activeStyle?.name ?? 'Ohne Stil')}</div>
            {busy && (
              <div className="stil-busy">
                <div className="stil-spin" />
                {busy}
              </div>
            )}
            {styleId !== NO_STYLE && originalUrl && (
              <button
                className="stil-compare"
                onPointerDown={(event) => {
                  event.currentTarget.setPointerCapture(event.pointerId);
                  setComparing(true);
                }}
                onPointerUp={() => setComparing(false)}
                onPointerCancel={() => setComparing(false)}
                onContextMenu={(event) => event.preventDefault()}
              >
                Halten: ohne Stil
              </button>
            )}
          </>
        ) : (
          <div className="stil-empty">
            {busy ? (
              <>
                <div className="stil-spin" style={{ width: 28, height: 28 }} />
                <span>{busy}</span>
              </>
            ) : (
              <>
                <strong>Bild wählen, Stil antippen, speichern</strong>
                <span>Öffne ein RAW-Bild vom Handy, von der SD-Karte oder von der Kamerakarte im Kartenleser.</span>
                <button className="stil-btn stil-btn-main" onClick={openPicture}>
                  <FolderOpen size={22} />
                  RAW-Bild öffnen
                </button>
              </>
            )}
          </div>
        )}
      </div>

      {note && (
        <div className="stil-note" data-kind={note.kind} style={{ marginTop: 8 }}>
          {note.text}
          {note.detail && (
            <div className="stil-note-row">
              <button
                className="stil-btn"
                onClick={async () => {
                  setCopied(await copyText(`${note.text}\n${note.detail}`));
                }}
              >
                {copied ? 'Kopiert' : 'Fehlerbericht kopieren'}
              </button>
              <button className="stil-btn" onClick={() => setNote(null)}>
                Schließen
              </button>
            </div>
          )}
        </div>
      )}

      {image && (
        <div className="stil-controls">
          <div className="stil-groups" role="tablist" aria-label="Stil-Gruppen">
            {groups.map((group) => (
              <button
                key={group.id}
                className="stil-chip"
                aria-pressed={group.id === activeGroup?.id}
                onClick={() => pickGroup(group)}
              >
                {group.name}
              </button>
            ))}
          </div>

          <div className="stil-strip" ref={stripRef}>
            <button className="stil-tile" aria-pressed={styleId === NO_STYLE} onClick={() => pickStyle(NO_STYLE)}>
              <div className="stil-thumb">{originalUrl && <img src={originalUrl} alt="" draggable={false} />}</div>
              <span>Ohne Stil</span>
            </button>
            {activeGroup?.styles.map((style) => (
              <button
                key={style.id}
                className="stil-tile"
                aria-pressed={style.id === styleId}
                onClick={() => pickStyle(style.id)}
              >
                <div className="stil-thumb">
                  {thumbs[style.id] ? (
                    <img src={thumbs[style.id]} alt="" draggable={false} />
                  ) : (
                    <div className="stil-spin" />
                  )}
                </div>
                <span>{style.name}</span>
              </button>
            ))}
          </div>

          <div className="stil-amount">
            <label htmlFor="stil-amount">Stärke</label>
            <input
              id="stil-amount"
              className="stil-range"
              type="range"
              min={0}
              max={100}
              step={1}
              value={amount}
              disabled={styleId === NO_STYLE || isSaving}
              style={rangeStyle}
              onChange={(event) => changeAmount(Number(event.target.value))}
            />
            <output htmlFor="stil-amount">{amountLabel(amount)}</output>
          </div>

          <div className="stil-save">
            <button className="stil-btn stil-btn-main" onClick={save} disabled={isSaving || !previewUrl}>
              <Save size={22} />
              {isSaving ? 'Speichert …' : 'Als JPG speichern'}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export default function StilApp() {
  return (
    <CrashGuard>
      <StilScreen />
    </CrashGuard>
  );
}
