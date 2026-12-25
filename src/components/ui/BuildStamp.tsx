// Raw-o-mat: shows on the start screen which build is running.
import { useTranslation } from 'react-i18next';
import { BUILD_INFO, formatBuildTime, formatNumberRanges } from '../../utils/rawOMat';

export default function BuildStamp() {
  const { t } = useTranslation();
  if (!BUILD_INFO) return null;
  const { builtAt, commit, modified, pullRequests } = BUILD_INFO;
  const time = formatBuildTime(builtAt);
  return (
    <div data-build-stamp>
      <p>
        {t('library.splash.buildFrom', { time })}
        {commit && ` · ${t('library.splash.buildCommit', { commit })}`}
        {modified && ` ${t('library.splash.buildModified')}`}
      </p>
      <p>
        {pullRequests.length > 0
          ? t('library.splash.buildPullRequests', { list: formatNumberRanges(pullRequests) })
          : t('library.splash.buildNoPullRequests')}
      </p>
    </div>
  );
}
