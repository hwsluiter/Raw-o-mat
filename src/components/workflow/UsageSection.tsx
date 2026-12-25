import { useEffect, useState } from 'react';
import Button from '../ui/Button';
import Switch from '../ui/Switch';
import { HelpButton, useWT } from './WfModal';
import { usage, USAGE_KINDS, UsageKind } from './usage';

const SHORT_LIST = 30;
const PAIR_LIST = 15;

/** Settings block for the local usage counter: switch, top list, reset. */
export default function UsageSection() {
  const wt = useWT();
  const [, setTick] = useState(0);
  const [path, setPath] = useState('');
  const [kind, setKind] = useState<UsageKind | 'all'>('all');
  const [showAll, setShowAll] = useState(false);
  const [confirmReset, setConfirmReset] = useState(false);
  const refresh = () => setTick((n) => n + 1);

  useEffect(() => {
    usage
      .path()
      .then(setPath)
      .catch(() => {});
  }, []);

  const all = usage.rows();
  const total = all.reduce((sum, row) => sum + row.count, 0);
  const rows = all.filter((row) => kind === 'all' || row.kind === kind);
  const pairs = usage.pairs().slice(0, PAIR_LIST);
  const label = (row: { where: string; name: string }) => [row.where, row.name].filter(Boolean).join(' › ');

  return (
    <section className="p-5 bg-surface rounded-xl space-y-3">
      <div className="flex items-center">
        <h3 className="text-lg font-semibold flex-1">{wt('usage.title')}</h3>
        <HelpButton chapter="nutzung" />
      </div>
      <Switch
        label={wt('usage.enabled')}
        checked={usage.enabled()}
        onChange={(enabled) => {
          usage.setEnabled(enabled);
          refresh();
        }}
      />
      <p className="text-sm text-text-secondary">{wt('usage.local', { path })}</p>
      <p className="text-sm">{wt('usage.summary', { total, controls: all.length, since: usage.since() })}</p>
      <div className="flex items-center gap-2 flex-wrap">
        <select
          className="bg-bg-primary rounded-md px-2 py-1.5 text-sm"
          value={kind}
          onChange={(e) => setKind(e.target.value as UsageKind | 'all')}
        >
          <option value="all">{wt('usage.kind.all')}</option>
          {USAGE_KINDS.map((k) => (
            <option key={k} value={k}>
              {wt(`usage.kind.${k}`)}
            </option>
          ))}
        </select>
        <Button className="bg-bg-primary text-text-primary text-sm" onClick={refresh}>
          {wt('usage.refresh')}
        </Button>
        {rows.length > SHORT_LIST && (
          <Button className="bg-bg-primary text-text-primary text-sm" onClick={() => setShowAll(!showAll)}>
            {showAll ? wt('usage.showTop') : wt('usage.showAll', { count: rows.length })}
          </Button>
        )}
        <span className="flex-1" />
        <Button
          className="bg-bg-primary text-text-primary text-sm"
          onClick={() => {
            if (confirmReset) usage.reset();
            setConfirmReset(!confirmReset);
          }}
        >
          {confirmReset ? wt('usage.resetConfirm') : wt('usage.reset')}
        </Button>
      </div>
      {rows.length > 0 && (
        <table className="w-full text-sm">
          <thead>
            <tr className="text-left text-text-secondary">
              <th className="font-normal py-1 w-32">{wt('usage.columnKind')}</th>
              <th className="font-normal py-1">{wt('usage.columnControl')}</th>
              <th className="font-normal py-1 w-20 text-right">{wt('usage.columnCount')}</th>
            </tr>
          </thead>
          <tbody>
            {(showAll ? rows : rows.slice(0, SHORT_LIST)).map((row) => (
              <tr key={`${row.kind}|${row.where}|${row.name}`} className="border-t border-bg-primary">
                <td className="py-1 text-text-secondary">{wt(`usage.kind.${row.kind}`)}</td>
                <td className="py-1">{label(row)}</td>
                <td className="py-1 text-right tabular-nums">{row.count}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {pairs.length > 0 && (
        <>
          <p className="text-sm text-text-secondary pt-2">{wt('usage.pairs')}</p>
          <table className="w-full text-sm">
            <tbody>
              {pairs.map((pair) => (
                <tr
                  key={`${label(pair.from)}|${label(pair.to)}|${pair.from.kind}|${pair.to.kind}`}
                  className="border-t border-bg-primary"
                >
                  <td className="py-1">
                    {label(pair.from)} → {label(pair.to)}
                  </td>
                  <td className="py-1 w-20 text-right tabular-nums">{pair.count}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
    </section>
  );
}
