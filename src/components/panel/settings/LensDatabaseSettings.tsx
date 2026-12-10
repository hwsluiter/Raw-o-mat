import { type ChangeEvent, useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { Check, Plus, RefreshCw } from 'lucide-react';
import Button from '../../ui/Button';
import Input from '../../ui/Input';
import Text from '../../ui/Text';
import { TextColors, TextVariants, TextWeights } from '../../../types/typography';
import { settingTitle } from './SettingItem';
import { HelpButton } from '../../workflow/WfModal';

// Raw-o-mat: search the whole lens database by text and fetch the current
// database from the Lensfun project. Lives inside the "My Lenses" settings.

export interface LensEntry {
  maker: string;
  model: string;
}

interface LensDbInfo {
  lenses: number;
  cameras: number;
  updatedAt: number | null;
}

interface LensDbUpdateResult {
  info: LensDbInfo;
  newLenses: LensEntry[];
  newLensCount: number;
  newCameras: string[];
  newCameraCount: number;
  skippedFiles: string[];
}

interface LensDatabaseSettingsProps {
  myLenses: LensEntry[];
  onAddLens(lens: LensEntry): void;
  onDatabaseChanged(): void;
}

const isSaved = (myLenses: LensEntry[], lens: LensEntry) =>
  myLenses.some((l) => l.maker === lens.maker && l.model === lens.model);

function LensRows({
  lenses,
  myLenses,
  onAddLens,
}: {
  lenses: LensEntry[];
  myLenses: LensEntry[];
  onAddLens(lens: LensEntry): void;
}) {
  const { t } = useTranslation();
  return (
    <div className="max-h-72 overflow-y-auto divide-y divide-border-color rounded-md border border-border-color">
      {lenses.map((lens) => {
        const saved = isSaved(myLenses, lens);
        return (
          <div key={`${lens.maker}|${lens.model}`} className="flex items-center justify-between gap-3 px-3 py-2">
            <div className="min-w-0">
              <Text color={TextColors.primary} weight={TextWeights.medium} className="truncate">
                {lens.model}
              </Text>
              <Text variant={TextVariants.small}>{lens.maker}</Text>
            </div>
            <button
              onClick={() => onAddLens(lens)}
              disabled={saved}
              className="shrink-0 p-2 rounded-md text-text-secondary hover:text-accent hover:bg-surface transition-colors disabled:text-accent disabled:hover:bg-transparent"
              data-tooltip={saved ? t('settings.lenses.alreadySaved') : t('settings.lenses.addButton')}
            >
              {saved ? <Check size={16} /> : <Plus size={16} />}
            </button>
          </div>
        );
      })}
    </div>
  );
}

export default function LensDatabaseSettings({ myLenses, onAddLens, onDatabaseChanged }: LensDatabaseSettingsProps) {
  const { t } = useTranslation();
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<LensEntry[]>([]);
  const [info, setInfo] = useState<LensDbInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [update, setUpdate] = useState<LensDbUpdateResult | null>(null);
  const [revision, setRevision] = useState(0);

  useEffect(() => {
    invoke<LensDbInfo>('get_lensfun_db_info').then(setInfo).catch(console.error);
  }, []);

  useEffect(() => {
    const text = query.trim();
    if (text.length < 2) {
      setResults([]);
      return;
    }
    let cancelled = false;
    const timer = setTimeout(() => {
      invoke<LensEntry[]>('search_lensfun_lenses', { query: text })
        .then((found) => !cancelled && setResults(found))
        .catch(console.error);
    }, 150);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [query, revision]);

  const run = useCallback(
    async (command: 'update_lensfun_db' | 'reset_lensfun_db') => {
      setBusy(true);
      setError(null);
      setUpdate(null);
      try {
        if (command === 'update_lensfun_db') {
          const result = await invoke<LensDbUpdateResult>(command);
          setUpdate(result);
          setInfo(result.info);
        } else {
          setInfo(await invoke<LensDbInfo>(command));
        }
        setRevision((r) => r + 1);
        onDatabaseChanged();
      } catch (e) {
        setError(String(e));
      } finally {
        setBusy(false);
      }
    },
    [onDatabaseChanged],
  );

  const searching = query.trim().length >= 2;

  return (
    <>
      <div className="bg-bg-primary rounded-lg p-4 border border-border-color">
        <div className="mb-3 flex items-center justify-between">
          <Text variant={settingTitle}>{t('settings.lenses.searchTitle')}</Text>
          <HelpButton chapter="objektivkorrektur" />
        </div>
        <div className="space-y-3">
          <Input
            value={query}
            onChange={(e: ChangeEvent<HTMLInputElement>) => setQuery(e.target.value)}
            placeholder={t('settings.lenses.searchPlaceholder')}
          />
          {searching && results.length === 0 && <Text className="italic">{t('settings.lenses.searchEmpty')}</Text>}
          {results.length > 0 && <LensRows lenses={results} myLenses={myLenses} onAddLens={onAddLens} />}
          {results.length >= 80 && <Text variant={TextVariants.small}>{t('settings.lenses.searchMore')}</Text>}
        </div>
      </div>

      <div className="bg-bg-primary rounded-lg p-4 border border-border-color">
        <Text variant={settingTitle} className="mb-1">
          {t('settings.lenses.databaseTitle')}
        </Text>
        {info && (
          <Text variant={TextVariants.small} className="mb-3">
            {t('settings.lenses.databaseCounts', { lenses: info.lenses, cameras: info.cameras })}{' '}
            {info.updatedAt
              ? t('settings.lenses.databaseUpdated', {
                  date: new Date(info.updatedAt * 1000).toLocaleDateString(),
                })
              : t('settings.lenses.databaseBundled')}
          </Text>
        )}
        <div className="flex flex-wrap gap-3">
          <Button onClick={() => run('update_lensfun_db')} disabled={busy}>
            <RefreshCw size={16} className={busy ? 'animate-spin' : ''} />
            {busy ? t('settings.lenses.databaseUpdating') : t('settings.lenses.databaseUpdate')}
          </Button>
          {info?.updatedAt && (
            <Button onClick={() => run('reset_lensfun_db')} disabled={busy} className="bg-surface text-text-primary">
              {t('settings.lenses.databaseReset')}
            </Button>
          )}
        </div>
        <Text variant={TextVariants.small} className="mt-3">
          {t('settings.lenses.databaseHint')}
        </Text>
        {error && (
          <Text className="mt-3 text-red-400">
            {t('settings.lenses.databaseError')} {error}
          </Text>
        )}
        {update && (
          <div className="mt-4 space-y-3">
            <Text color={TextColors.primary} weight={TextWeights.medium}>
              {update.newLensCount === 0 && update.newCameraCount === 0
                ? t('settings.lenses.databaseNothingNew')
                : t('settings.lenses.databaseNew', {
                    lenses: update.newLensCount,
                    cameras: update.newCameraCount,
                  })}
            </Text>
            {update.newLenses.length > 0 && (
              <LensRows lenses={update.newLenses} myLenses={myLenses} onAddLens={onAddLens} />
            )}
            {update.newCameras.length > 0 && (
              <Text variant={TextVariants.small}>
                {t('settings.lenses.databaseNewCameras')} {update.newCameras.join(', ')}
              </Text>
            )}
            {update.skippedFiles.length > 0 && (
              <Text variant={TextVariants.small}>
                {t('settings.lenses.databaseSkipped')} {update.skippedFiles.join(', ')}
              </Text>
            )}
          </div>
        )}
      </div>
    </>
  );
}
