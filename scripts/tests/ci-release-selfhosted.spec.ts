/** Release rehearsal routing and persistent-runner isolation, without executing release builds. */
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { runInNewContext } from 'node:vm'
import { load } from 'js-yaml'
import { describe, expect, it, onTestFinished } from 'vitest'

const root = resolve(import.meta.dirname, '../..')
const repository = 'deepseek-harness/deepseek-harness'
const selfhosted = ['self-hosted', 'linux', 'x64', 'vm-backup']
const hosted = 'ubuntu-24.04'
/** GitHub-hosted runner with the memory for the Host aggregate check, which every pack build outside pull requests runs. */
const largeHosted = 'dsh-ubuntu-24-04-8core'

interface Step {
  env?: Record<string, string>
  name?: string
  uses?: string
  run?: string
  if?: string
  with?: Record<string, unknown>
}
interface Workflow {
  on: Record<string, unknown>
  permissions: Record<string, string>
  jobs: Record<string, {
    name: string
    'runs-on': string
    steps: Step[]
    uses?: string
    if?: string
    with?: Record<string, unknown>
    needs?: string | string[]
    environment?: string
    permissions?: Record<string, string>
    outputs?: Record<string, string>
    env?: Record<string, string>
  }>
}

function workflow(file: string): Workflow {
  return load(readFileSync(resolve(root, '.github/workflows', file), 'utf8')) as Workflow
}

// This canonical-case corpus has matching Actions/JavaScript comparison results.
// This is not an Actions interpreter: string case-folding and general coercion differ.
// Missing context properties use the Actions empty-string value.
function evaluate(expression: string, context: Record<string, string | boolean>): unknown {
  const source = expression.trim().replace(/^\$\{\{|\}\}$/g, '')
    .replace(/\b(?:github|vars|runner|inputs|steps)(?:\.[a-zA-Z_][a-zA-Z_0-9-]*)+/g,
      key => JSON.stringify(context[key] ?? ''))
  return runInNewContext(source, {
    fromJSON: JSON.parse, startsWith: (value: string, prefix: string) => value.startsWith(prefix),
  }, { timeout: 1000 })
}

function assertSharedPersistentStore(run: string | undefined): void {
  expect(run).toContain('store_root="$HOME/.local/share/pnpm/store"')
  expect(run).toContain('echo "PNPM_CONFIG_STORE_DIR=$store_root" >> "$GITHUB_ENV"')
  expect(run).toContain('store_path=$(PNPM_CONFIG_STORE_DIR="$store_root" pnpm store path --silent)')
}

const trustedPr = {
  'vars.DSH_CI_FAILOVER_LINUX': 'selfhosted',
  'github.repository': repository,
  'github.actor': 'maintainer',
  'github.event_name': 'pull_request',
  'github.ref': 'refs/pull/42/merge',
  'github.event.pull_request.head.repo.full_name': repository,
  'github.event.pull_request.head.repo.fork': false,
  'github.event.pull_request.user.login': 'contributor',
}
const trustedPush = {
  'vars.DSH_CI_FAILOVER_LINUX': 'selfhosted',
  'github.repository': repository,
  'github.actor': 'maintainer',
  'github.event_name': 'push',
  'github.ref': 'refs/heads/master',
}
const fallbackCases: Array<[string, Record<string, string | boolean>]> = [
  ['unset switch', { ...trustedPr, 'vars.DSH_CI_FAILOVER_LINUX': '' }],
  ['hosted switch', { ...trustedPr, 'vars.DSH_CI_FAILOVER_LINUX': 'hosted' }],
  ['unknown switch', { ...trustedPr, 'vars.DSH_CI_FAILOVER_LINUX': 'true' }],
  ['fork PR', { ...trustedPr, 'github.event.pull_request.head.repo.full_name': 'outsider/fork', 'github.event.pull_request.head.repo.fork': true }],
  ['different head repository', { ...trustedPr, 'github.event.pull_request.head.repo.full_name': 'outsider/repo' }],
  ['fork flag', { ...trustedPr, 'github.event.pull_request.head.repo.fork': true }],
  ['Dependabot author rerun by maintainer', { ...trustedPr, 'github.event.pull_request.user.login': 'dependabot[bot]' }],
  ['Dependabot PR actor', { ...trustedPr, 'github.actor': 'dependabot[bot]' }],
  ['Dependabot push actor', { ...trustedPush, 'github.actor': 'dependabot[bot]' }],
  ['non-master push', { ...trustedPush, 'github.ref': 'refs/heads/topic' }],
  ['tag push', { ...trustedPush, 'github.ref': 'refs/tags/dsh-v1.0.0' }],
  ['push in another repository', { ...trustedPush, 'github.repository': 'outsider/fork' }],
  ['dispatch on master', { ...trustedPush, 'github.event_name': 'workflow_dispatch' }],
  ['dispatch on topic', { ...trustedPush, 'github.event_name': 'workflow_dispatch', 'github.ref': 'refs/heads/topic' }],
  ['dispatch on tag', { ...trustedPush, 'github.event_name': 'workflow_dispatch', 'github.ref': 'refs/tags/dsh-v1.0.0' }],
  ['pull_request_target', { ...trustedPr, 'github.event_name': 'pull_request_target' }],
  ['missing PR payload', { ...trustedPush, 'github.event_name': 'pull_request' }],
]

for (const [file, jobIds] of [['release.yml', ['dependencies', 'pack']], ['release-vendor.yml', ['pack']]] as const) {
  describe(file, () => {
    const release = workflow(file)
    it('preserves the logical jobs, rehearsal events and read-only permission', () => {
      expect(Object.keys(release.jobs)).toEqual(jobIds)
      expect(release.on).toEqual({ pull_request: null, push: { branches: ['master'] }, workflow_dispatch: null })
      expect(release.permissions).toEqual({ contents: 'read' })
    })
    for (const jobId of jobIds) {
      describe(jobId, () => {
        const job = release.jobs[jobId]!
        const fallback = (context: Record<string, string | boolean>): string =>
          jobId === 'pack' && evaluate("github.event_name != 'pull_request'", context) === true ? largeHosted : hosted
        it('routes trusted PRs and master pushes onto the existing Linux pool', () => {
          expect(evaluate(job['runs-on'], trustedPr)).toEqual(selfhosted)
          expect(evaluate(job['runs-on'], trustedPush)).toEqual(selfhosted)
          expect(evaluate(job['runs-on'], { ...trustedPush, 'vars.DSH_CI_FAILOVER_LINUX': '' })).toBe(fallback(trustedPush))
        })
        it.each(fallbackCases)('keeps %s hosted', (_name, context) => {
          expect(evaluate(job['runs-on'], context)).toBe(fallback(context))
        })
        it('cleans stale checkout output and isolates setup before any pnpm invocation', () => {
          expect(job.steps[0]).toMatchObject({ uses: 'actions/checkout@v7.0.1', with: { clean: true, 'persist-credentials': false } })
          const cacheIndex = job.steps.findIndex(step => step.run?.includes('NODE_COMPILE_CACHE='))
          const pnpmIndex = job.steps.findIndex(step => step.uses?.startsWith('pnpm/') || /\bpnpm\b/.test(step.run ?? ''))
          expect(cacheIndex).toBeGreaterThan(0)
          expect(cacheIndex).toBeLessThan(pnpmIndex)
          expect(job.steps[cacheIndex]?.run).toContain('echo "NODE_COMPILE_CACHE=${{ runner.temp }}/node-compile-cache" >> "$GITHUB_ENV"')
          expect(job.steps[cacheIndex]?.run).toContain('echo "npm_config_devdir=${{ runner.temp }}/node-gyp" >> "$GITHUB_ENV"')
          expect(job.steps[cacheIndex]?.run).toContain('echo "TMPDIR=${{ runner.temp }}" >> "$GITHUB_ENV"')
          expect(job.steps.find(step => step.uses === 'pnpm/action-setup@v5.0.0')?.with?.dest)
            .toBe('${{ runner.temp }}/setup-pnpm-${{ github.run_id }}-${{ github.run_attempt }}-${{ github.job }}')
          expect(job.steps.find(step => step.name === 'Install (immutable)')?.run).toBe('pnpm install --frozen-lockfile')
        })
        it('retains the configured shared npm cache', () => {
          expect(JSON.stringify(release)).not.toMatch(/npm_config_cache/i)
        })
        it.each(['', 'store_root="${RUNNER_TEMP%/*}/pnpm-store"', 'store_root="$RUNNER_TEMP/pnpm-store"'])(
          'rejects missing, runner-private, or job-temporary store placement: %s', (replacement) => {
            const run = job.steps.find(step => step.name === 'Configure pnpm store path')?.run
              ?.replace('store_root="$HOME/.local/share/pnpm/store"', replacement)
            expect(() => { assertSharedPersistentStore(run) }).toThrow()
          },
        )
        it('uses the shared persistent store without remote cache reads or writes on self-hosted', () => {
          assertSharedPersistentStore(job.steps.find(step => step.name === 'Configure pnpm store path')?.run)
          const caches = job.steps.filter(step => step.uses?.startsWith('actions/cache'))
          expect(caches.map(step => step.uses)).toEqual(['actions/cache/restore@v6.1.0'])
          for (const step of caches) {
            expect(evaluate(step.if!, { 'runner.environment': 'self-hosted' })).toBe(false)
            expect(evaluate(step.if!, { 'runner.environment': 'github-hosted' })).toBe(true)
          }
          const nodeSetup = job.steps.find(step => step.uses === 'actions/setup-node@v7.0.0')
          expect(nodeSetup?.with?.cache).toBeUndefined()
          expect(nodeSetup?.with?.['package-manager-cache']).toBe(false)
        })
        it('retains the dependency and pack verification commands', () => {
          const commands = job.steps.flatMap(step => step.run === undefined ? [] : [step.run])
          if (jobId === 'dependencies') {
            // Both verifications share one step so the lane pays the longer half.
            const combined = commands.find(command => command.includes('verify-package-dependencies'))
            expect(combined).toContain('verify-npm-install-layout')
            expect(combined).toContain('wait "$layout_pid"')
          } else {
            const family = file === 'release.yml' ? 'dsh' : 'vendor'
            const output = family === 'dsh' ? 'dist/npm' : 'dist/npm-vendor'
            expect(job.steps[0]?.with?.['fetch-depth']).toBe(1)
            expect(commands).toContain('pnpm run release:verify --family ' + family)
            expect(commands).toContain(family === 'dsh'
              ? "${{ github.event_name == 'pull_request' && 'pnpm run build:artifacts --profile official --stage-dsh-docs' || 'pnpm run build:official' }}"
              : "${{ github.event_name == 'pull_request' && 'pnpm exec tsx scripts/compile-referenced-projects.ts host-libraries' || 'pnpm run build:lib:host' }}")
            expect(commands).toContain('pnpm run release:pack --family ' + family + ' --out ' + output + ' --concurrency 8')
            expect(commands).toContain('pnpm run release:verify-packed-install --family ' + family + ' --from ' + output
              + (family === 'dsh' ? ' --from dist/npm-vendor --from dist/npm-landlock' : ''))
            // release.yml ends by uploading CI results.
            expect(job.steps.at(family === 'dsh' ? -2 : -1)).toMatchObject({ uses: 'actions/upload-artifact@v7.0.1', with: { path: output + '/*', 'retention-days': 7 } })
          }
          expect(JSON.stringify(job)).not.toMatch(/secrets\.|release:publish|npm-publish/)
        })
      })
    }
  })
}

it('keeps vendor publication manual and entirely hosted', () => {
  const publish = workflow('release-vendor-publish.yml')
  expect(Object.keys(publish.on)).toEqual(['workflow_dispatch'])
  for (const [name, job] of Object.entries(publish.jobs)) expect(job['runs-on']).toBe(name === 'pack' ? largeHosted : hosted)
})
it('keeps DSH publication manual and entirely hosted', () => {
  const publish = workflow('release-publish.yml')
  expect(Object.keys(publish.on)).toEqual(['workflow_dispatch'])
  for (const [name, job] of Object.entries(publish.jobs)) expect(job['runs-on']).toBe(name === 'pack' ? largeHosted : hosted)
  expect(publish.on['workflow_dispatch']).toMatchObject({ inputs: { 'skip-tag-check': {
    description: 'Skip release tag validation for the selected ref; other publication checks still apply.',
  } } })
  expect(publish.jobs['pack']!.needs).toBeUndefined()
  expect(publish.jobs['publish']!.needs).toEqual(['pack', 'oidc-check', 'oidc-stage', 'oidc-activate'])
})

const releaseTag = 'refs/tags/dsh-v0.4.1-alpha.1'
const initJobs = ['oidc-stage', 'oidc-activate']
const buildJobs = ['pack']
const releaseJobs = [...buildJobs, 'publish']

/** Jobs of a publishing workflow that run after `oidc-check`, given its outputs and at most one failing job. */
function publishJobs(options: {
  file?: string
  mode: string
  ref: string
  missing?: string
  pending?: string
  skipTagCheck?: boolean
  failing?: string
}): string[] {
  const results: Record<string, string> = {}
  for (const [id, job] of Object.entries(workflow(options.file ?? 'release-publish.yml').jobs)) {
    const needs = [job.needs ?? []].flat()
    const outputs: Record<string, string> = { missing: options.missing ?? '0', pending: options.pending ?? '0' }
    const expression = (job.if ?? 'true')
      .replaceAll('needs.*.result', JSON.stringify(needs.map(need => results[need])))
      .replace(/needs\.([a-z-]+)\.result/g, (_match, need: string) => JSON.stringify(results[need]))
      .replace(/needs\.oidc-check\.outputs\.([a-z]+)/g, (_match, output: string) => JSON.stringify(outputs[output]))
      .replaceAll('!cancelled()', 'true')
      .replaceAll('contains(', '((list, value) => list.includes(value))(')
    // Without a status function, GitHub also requires every needed job to have succeeded.
    const statusChecked = job.if?.includes('cancelled()') === true || needs.every(need => results[need] === 'success')
    const runs = statusChecked && evaluate(expression, {
      'inputs.mode': options.mode, 'inputs.skip-tag-check': options.skipTagCheck ?? false, 'github.ref': options.ref,
    }) === true
    const outcome = id === options.failing ? 'failure' : 'success'
    results[id] = runs ? outcome : 'skipped'
  }
  return Object.keys(results).filter(id => id !== 'oidc-check' && results[id] !== 'skipped')
}

it.each([
  ['release from a tag', { mode: 'release', ref: releaseTag }, releaseJobs],
  ['release with an uninitialized package', { mode: 'release', ref: releaseTag, failing: 'oidc-check' }, buildJobs],
  ['release from a branch', { mode: 'release', ref: 'refs/heads/master' }, []],
  ['release from a branch without the tag check', { mode: 'release', ref: 'refs/heads/master', skipTagCheck: true }, buildJobs],
  ['initialization with new packages', { mode: 'oidc-init', ref: 'refs/heads/master', missing: '1', pending: '2' }, initJobs],
  ['initialization of existing packages', { mode: 'oidc-init', ref: 'refs/heads/release/dsh-0.4.0', pending: '2' }, ['oidc-activate']],
  ['initialization with nothing to do', { mode: 'oidc-init', ref: releaseTag }, []],
  ['initialization whose check fails after counting', { mode: 'oidc-init', ref: releaseTag, pending: '1', failing: 'oidc-check' }, []],
  ['initialization whose placeholder upload fails', { mode: 'oidc-init', ref: releaseTag, missing: '1', pending: '1', failing: 'oidc-stage' }, ['oidc-stage']],
  ['both with new packages', { mode: 'oidc-init-and-release', ref: releaseTag, missing: '1', pending: '1' }, [...initJobs, ...releaseJobs]],
  ['both with nothing to initialize', { mode: 'oidc-init-and-release', ref: releaseTag }, releaseJobs],
  ['both when activation fails', { mode: 'oidc-init-and-release', ref: releaseTag, pending: '1', failing: 'oidc-activate' }, ['oidc-activate', ...buildJobs]],
  ['both when the placeholder upload fails', { mode: 'oidc-init-and-release', ref: releaseTag, missing: '1', pending: '1', failing: 'oidc-stage' }, ['oidc-stage', ...buildJobs]],
  ['release whose pack fails', { mode: 'release', ref: releaseTag, failing: 'pack' }, buildJobs],
])('runs only the jobs of the selected publishing mode: %s', (_name, options, expected) => {
  expect(publishJobs(options)).toEqual(expected)
})

const vendorTag = 'refs/tags/vendor-cordis-v4.3.1'

it.each([
  ['release from a tag', { mode: 'release', ref: vendorTag }, ['pack', 'publish']],
  ['release with an uninitialized package', { mode: 'release', ref: vendorTag, failing: 'oidc-check' }, ['pack']],
  ['release from a branch', { mode: 'release', ref: 'refs/heads/master' }, ['pack']],
  ['initialization with new packages', { mode: 'oidc-init', ref: 'refs/heads/master', missing: '1', pending: '2' }, initJobs],
  ['both with new packages', { mode: 'oidc-init-and-release', ref: vendorTag, missing: '1', pending: '1' }, [...initJobs, 'pack', 'publish']],
  ['both when activation fails', { mode: 'oidc-init-and-release', ref: vendorTag, pending: '1', failing: 'oidc-activate' }, ['oidc-activate', 'pack']],
])('runs only the jobs of the selected vendor publishing mode: %s', (_name, options, expected) => {
  expect(publishJobs({ ...options, file: 'release-vendor-publish.yml' })).toEqual(expected)
})

it('initializes both families with the same jobs, each for its own packages', () => {
  const [dsh, vendor] = ['release-publish.yml', 'release-vendor-publish.yml'].map((file) => {
    const { on, jobs } = workflow(file)
    const { inputs } = on['workflow_dispatch'] as { inputs: Record<string, unknown> }
    expect(inputs['mode']).toMatchObject({ default: 'oidc-init-and-release' })
    return { inputs: [inputs['mode'], inputs['oidc-packages']], jobs: ['oidc-check', ...initJobs].map(id => jobs[id]) }
  })
  expect(JSON.stringify(vendor)).toBe(JSON.stringify(dsh).replaceAll('--family dsh', '--family vendor'))
})

it.each(['release-publish.yml', 'release-vendor-publish.yml'])('names the job that `release:oidc trust` looks for: %s', (file) => {
  expect(workflow(file).jobs['oidc-activate']!.name).toBe('Activate npm OIDC')
})

it('queues publishing and dist-tag moves behind each other without cancelling any', () => {
  for (const [file, job] of [['release-publish.yml', 'publish'], ['release-vendor-publish.yml', 'publish'], ['npm-dist-tag.yml', 'apply']] as const) {
    const { jobs } = load(readFileSync(resolve(root, '.github/workflows', file), 'utf8')) as { jobs: Record<string, { concurrency?: unknown }> }
    expect(jobs[job]!.concurrency, file).toEqual({ group: 'Release-publish', queue: 'max', 'cancel-in-progress': false })
  }
})

it('starts building without waiting for OIDC setup', () => {
  expect(workflow('release-publish.yml').jobs['pack']!.needs).toBeUndefined()
  expect(workflow('release-vendor-publish.yml').jobs['pack']!.needs).toBeUndefined()
})

it.each([
  ['release-publish.yml', 'pnpm run release:oidc verify --family dsh', 'pnpm run release:publish --family dsh'],
  ['release-vendor-publish.yml', 'pnpm run release:oidc verify --family vendor', 'pnpm run release:publish --family vendor'],
])('publishes %s only through OIDC and keeps the stage-only token out of the publishing jobs', (file, verify, publish) => {
  const { jobs } = workflow(file)
  const tokenJobs = Object.keys(jobs).filter(id => JSON.stringify(jobs[id]).includes('secrets.'))
  expect(tokenJobs).toEqual(['oidc-stage'])
  for (const id of tokenJobs) expect(jobs[id]).toMatchObject({ environment: 'npm-stage' })
  for (const id of ['oidc-activate', 'publish']) {
    expect(jobs[id]).toMatchObject({ environment: 'npm-publish', permissions: { contents: 'read', 'id-token': 'write' } })
  }
  const steps = jobs['publish']!.steps.map(step => step.run ?? '')
  const verifyIndex = steps.indexOf(verify)
  expect(verifyIndex).toBeGreaterThan(-1)
  expect(steps.findIndex(run => run.includes(publish))).toBeGreaterThan(verifyIndex)
})

const companions = [
  ['dispatch-python', 'publish-python', 'python-release.yml', ['-F', 'inputs[publish]=true']],
  ['dispatch-docs', 'deploy-docs', 'docs-pages.yml', []],
] as const

it.each(companions)('runs %s independently when requested on a DSH tag', (jobId, input) => {
  const publish = workflow('release-publish.yml')
  const dispatch = publish.jobs[jobId]!
  expect(publish.on['workflow_dispatch']).toMatchObject({ inputs: { [input]: { type: 'boolean', default: false } } })
  expect(dispatch.needs).toBeUndefined()
  expect(dispatch.permissions).toEqual({ actions: 'write' })
  const ref = 'refs/tags/dsh-v0.2.3-alpha.4'
  const defaults = { 'inputs.publish-python': false, 'inputs.deploy-docs': false }
  expect(evaluate(dispatch.if!, { ...defaults, 'github.ref': ref })).toBe(false)
  expect(evaluate(dispatch.if!, { ...defaults, 'github.ref': ref, [`inputs.${input}`]: true })).toBe(true)
  const toggles = { 'inputs.publish-python': true, 'inputs.deploy-docs': true }
  expect(evaluate(dispatch.if!, { ...toggles, 'github.ref': ref })).toBe(true)
  expect(evaluate(dispatch.if!, { ...toggles, 'github.ref': ref, [`inputs.${input}`]: false })).toBe(false)
  for (const otherRef of ['refs/heads/dsh-v0.2.3-alpha.4', 'refs/tags/python-v0.2.3-alpha.4']) {
    expect(evaluate(dispatch.if!, { ...toggles, 'github.ref': otherRef, 'inputs.skip-tag-check': true })).toBe(false)
  }
})

it.skipIf(process.platform === 'win32').each(companions)(
  'records the run started by %s and reports a missing run link', (jobId, _input, workflowFile, inputs) => {
    const step = workflow('release-publish.yml').jobs[jobId]!.steps[0]!
    expect(step.env).toEqual({ GH_TOKEN: '${{ github.token }}' })
    const dir = mkdtempSync(join(tmpdir(), 'dsh-dispatch-'))
    onTestFinished(() => {
      rmSync(dir, { recursive: true, force: true })
    })
    const summary = join(dir, 'summary')
    // Shell startup diagnostics can appear on stderr before the first gh call.
    const argsFile = join(dir, 'gh-args')
    const tag = 'dsh-v0.2.3-alpha.4'
    const url = `https://github.com/${repository}/actions/runs/123`
    const run = (mockUrl: string) => spawnSync('bash', ['-eo', 'pipefail', '-c', `
      gh() {
        printf '%s\\n' "$@" >> "$GH_ARGS_FILE"
        printf '%s' "$MOCK_RUN_URL"
      }
      ${step.run}
    `], {
      encoding: 'utf8',
      env: {
        GITHUB_REPOSITORY: repository,
        GITHUB_REF_NAME: tag,
        GITHUB_STEP_SUMMARY: summary,
        GH_ARGS_FILE: argsFile,
        MOCK_RUN_URL: mockUrl,
      },
    })
    const success = run(url)
    expect(success.error).toBeUndefined()
    expect(success.status, success.stderr).toBe(0)
    expect(readFileSync(argsFile, 'utf8').trimEnd().split('\n')).toEqual([
      'api', '--method', 'POST', '-H', 'X-GitHub-Api-Version: 2026-03-10',
      `repos/${repository}/actions/workflows/${workflowFile}/dispatches`,
      '-f', `ref=${tag}`, ...inputs, '--jq', '.html_url // empty',
    ])
    const recorded = readFileSync(summary, 'utf8')
    expect(recorded).toContain(`](${url}) for \`${tag}\``)
    const missingRun = run('')
    expect(missingRun.error).toBeUndefined()
    expect(missingRun.status).toBe(1)
    expect(missingRun.stdout).toContain('before dispatching again')
    expect(readFileSync(summary, 'utf8')).toBe(recorded)
  },
)

it('moves npm dist-tags only on request, after one approval and never beside a publish job', () => {
  const file = '.github/workflows/npm-dist-tag.yml'
  const { on, permissions, env, jobs } = load(readFileSync(resolve(root, file), 'utf8')) as Workflow & {
    env: Record<string, string>
    jobs: Record<string, { concurrency?: unknown }>
  }
  expect(Object.keys(on)).toEqual(['workflow_dispatch'])
  expect(on['workflow_dispatch']).toMatchObject({ inputs: { release: { required: false, default: '' }, 'dist-tag': { default: 'latest' }, packages: { default: '' } } })
  expect(permissions).toEqual({ contents: 'read' })

  // The tag of the run is the default release; a named one wins; a branch names none and stops at the first step.
  const release = (named: string, type: string, ref: string): unknown =>
    evaluate(env['RELEASE']!, { 'inputs.release': named, 'github.ref_type': type, 'github.ref_name': ref })
  expect(release('', 'tag', 'dsh-v0.4.1')).toBe('dsh-v0.4.1')
  expect(release('dsh-v0.3.0', 'tag', 'dsh-v0.4.1')).toBe('dsh-v0.3.0')
  expect(release('dsh-v0.3.0', 'branch', 'master')).toBe('dsh-v0.3.0')
  expect(release('', 'branch', 'master')).toBe('')
  expect(jobs['plan']!.steps[0]).toMatchObject({ if: "env.RELEASE == ''" })
  expect(jobs['plan']!.steps[0]!.run).toContain('exit 1')

  expect(jobs['plan']!.environment).toBeUndefined()
  expect(JSON.stringify(jobs['plan'])).not.toContain('secrets.')
  expect(jobs['apply']).toMatchObject({
    needs: 'plan', if: "needs.plan.outputs.changes != '0'", environment: 'npm-stage',
    concurrency: { group: 'Release-publish', queue: 'max', 'cancel-in-progress': false },
  })
  for (const job of Object.values(jobs)) {
    // The packages come from the named release; the scripts come from the ref of the run.
    expect(job.steps.find(step => step.with?.path === 'release-source')!.with).toMatchObject({ ref: 'refs/tags/${{ env.RELEASE }}' })
    for (const step of job.steps) expect(step.run ?? '').not.toContain('${{')
  }
  expect(jobs['apply']!.steps.filter(step => JSON.stringify(step).includes('secrets.'))).toEqual([jobs['apply']!.steps.at(-1)])
})
