// Raw-o-mat: collects what the start screen shows about this build: time,
// commit, and the pull requests whose head is contained in the built commit.
import { execFileSync } from 'node:child_process';

const git = (args, timeout = 10000) =>
  execFileSync('git', args, { encoding: 'utf8', timeout, stdio: ['ignore', 'pipe', 'ignore'] }).trim();

const attempt = (fn, fallback) => {
  try {
    return fn();
  } catch {
    return fallback;
  }
};

export const collectBuildInfo = ({ refresh = false } = {}) => {
  // GitHub offers every pull request as refs/pull/<n>/head. Without network the
  // refs of the last fetch are used.
  if (refresh && !process.env.RAWOMAT_NO_PR_FETCH) {
    attempt(() => git(['fetch', '--quiet', 'origin', '+refs/pull/*/head:refs/remotes/origin/pr/*'], 60000), '');
  }
  const pullRequests = attempt(
    () =>
      git(['for-each-ref', '--merged', 'HEAD', '--format=%(refname)', 'refs/remotes/origin/pr'])
        .split('\n')
        .map((ref) => Number(ref.split('/').pop()))
        .filter((n) => Number.isInteger(n) && n > 0)
        .sort((a, b) => a - b),
    [],
  );
  return {
    builtAt: new Date().toISOString(),
    commit: attempt(() => git(['rev-parse', '--short=8', 'HEAD']), ''),
    branch: attempt(() => git(['rev-parse', '--abbrev-ref', 'HEAD']), ''),
    modified: attempt(() => git(['status', '--porcelain', '--untracked-files=no']) !== '', false),
    pullRequests,
  };
};
