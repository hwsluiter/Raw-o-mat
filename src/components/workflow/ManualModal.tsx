import { Fragment, ReactNode } from 'react';
import clsx from 'clsx';
import WfModal, { useWT } from './WfModal';
import { useWorkflowStore } from './workflowStore';
// The manual is German only (as agreed). Keep it in step with every change.
// Every `manual/*.md` file is a chapter: the file name is the chapter id, the
// first line (`# Title`) its title. A new chapter only needs its file and, for
// a fixed place in the list, an entry in ORDER (others follow at the end).
const FILES = import.meta.glob<string>('./manual/*.md', { query: '?raw', import: 'default', eager: true });

const ORDER = [
  'ueberblick',
  'erster-testlauf',
  'import',
  'bewerten',
  'ablagearten',
  'umzug',
  'papierkorb',
  'bestand',
  'einstellungen',
  'profile',
  'bildstile',
  'effekte',
  'malstil',
  'velvia',
  'rotstich',
  'alte-fotos',
  'objektivkorrektur',
  'rezeptbuch',
  'xtouch',
  'tasten',
  'dateien',
  'fehler',
  'aenderungen',
];

const rank = (id: string) => {
  const i = ORDER.indexOf(id);
  return i < 0 ? ORDER.length : i;
};

export const CHAPTERS: { id: string; text: string }[] = Object.entries(FILES)
  .map(([path, text]) => ({ id: path.replace(/^.*\/|\.md$/g, ''), text }))
  .sort((x, y) => rank(x.id) - rank(y.id) || x.id.localeCompare(y.id));

const titleOf = (md: string) => md.split('\n')[0].replace(/^#\s*/, '');

function inline(text: string): ReactNode[] {
  const parts = text.split(/(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\(#[a-z0-9-]+\))/g);
  return parts.map((p, i) => {
    const link = p.match(/^\[([^\]]+)\]\(#([a-z0-9-]+)\)$/);
    if (link)
      return (
        <button
          key={i}
          className="underline text-accent"
          onClick={() => useWorkflowStore.getState().set({ manualChapter: link[2] })}
        >
          {link[1]}
        </button>
      );
    if (p.startsWith('**') && p.endsWith('**')) return <strong key={i}>{p.slice(2, -2)}</strong>;
    if (p.startsWith('`') && p.endsWith('`'))
      return (
        <code key={i} className="bg-bg-primary rounded px-1 text-[0.9em]">
          {p.slice(1, -1)}
        </code>
      );
    return <Fragment key={i}>{p}</Fragment>;
  });
}

/** Minimal Markdown: headings, paragraphs, lists, tables, bold, code. */
export function Markdown({ text }: { text: string }) {
  const lines = text.split('\n');
  const out: ReactNode[] = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) {
      i++;
      continue;
    }
    if (line.startsWith('#')) {
      const level = line.match(/^#+/)![0].length;
      const content = inline(line.replace(/^#+\s*/, ''));
      out.push(
        level === 1 ? (
          <h2 key={i} className="text-xl font-semibold mb-3">
            {content}
          </h2>
        ) : (
          <h3 key={i} className="text-base font-semibold mt-5 mb-2">
            {content}
          </h3>
        ),
      );
      i++;
    } else if (line.startsWith('|')) {
      const rows: string[][] = [];
      while (i < lines.length && lines[i].startsWith('|')) {
        if (!/^\|[-\s|]+\|$/.test(lines[i].trim()))
          rows.push(
            lines[i]
              .trim()
              .slice(1, -1)
              .split('|')
              .map((c) => c.trim()),
          );
        i++;
      }
      out.push(
        <table key={i} className="text-sm my-3 border-collapse">
          <tbody>
            {rows.map((r, ri) => (
              <tr key={ri} className={clsx(ri === 0 && 'font-semibold')}>
                {r.map((c, ci) => (
                  <td key={ci} className="border border-bg-primary px-2 py-1 align-top">
                    {inline(c)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>,
      );
    } else if (/^(- |\d+\. )/.test(line)) {
      const ordered = /^\d+\. /.test(line);
      const items: string[] = [];
      while (i < lines.length && /^(- |\d+\. )/.test(lines[i])) {
        items.push(lines[i].replace(/^(- |\d+\. )/, ''));
        i++;
      }
      const cls = clsx('text-sm my-2 pl-5 space-y-1', ordered ? 'list-decimal' : 'list-disc');
      out.push(
        ordered ? (
          <ol key={i} className={cls}>
            {items.map((it, k) => (
              <li key={k}>{inline(it)}</li>
            ))}
          </ol>
        ) : (
          <ul key={i} className={cls}>
            {items.map((it, k) => (
              <li key={k}>{inline(it)}</li>
            ))}
          </ul>
        ),
      );
    } else {
      const para: string[] = [];
      while (i < lines.length && lines[i].trim() && !/^(#|\||- |\d+\. )/.test(lines[i])) {
        para.push(lines[i]);
        i++;
      }
      out.push(
        <p key={i} className="text-sm my-2 leading-relaxed">
          {inline(para.join(' '))}
        </p>,
      );
    }
  }
  return <>{out}</>;
}

export default function ManualModal() {
  const wt = useWT();
  const chapter = useWorkflowStore((s) => s.manualChapter);
  const set = useWorkflowStore((s) => s.set);
  const current = CHAPTERS.find((c) => c.id === chapter);
  return (
    <WfModal isOpen={chapter !== null} onClose={() => set({ manualChapter: null })} title={wt('help.title')} wide>
      <div className="flex gap-6">
        <nav className="w-48 shrink-0 space-y-1">
          {CHAPTERS.map((c) => (
            <button
              key={c.id}
              className={clsx(
                'block w-full text-left text-sm px-2 py-1 rounded-md',
                c.id === chapter ? 'bg-accent text-button-text' : 'hover:bg-bg-primary',
              )}
              onClick={() => set({ manualChapter: c.id })}
            >
              {titleOf(c.text)}
            </button>
          ))}
        </nav>
        <article className="flex-1 min-w-0">
          {current ? (
            <Markdown text={current.text} />
          ) : (
            <>
              <h2 className="text-xl font-semibold mb-3">{wt('help.toc')}</h2>
              <ol className="list-decimal pl-5 space-y-1 text-sm">
                {CHAPTERS.map((c) => (
                  <li key={c.id}>
                    <button className="underline" onClick={() => set({ manualChapter: c.id })}>
                      {titleOf(c.text)}
                    </button>
                  </li>
                ))}
              </ol>
            </>
          )}
        </article>
      </div>
    </WfModal>
  );
}
