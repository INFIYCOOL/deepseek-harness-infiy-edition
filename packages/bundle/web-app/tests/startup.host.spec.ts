/** WebApp prints the entry URLs providers contribute after startup settles. */
import { Context } from '@deepseek-ai/cordis'
import Loader from '@deepseek-ai/cordis-plugin-loader'
import * as AppBoot from '@deepseek-ai/dsh-app-boot'
import { afterEach, expect, it, onTestFinished, vi } from 'vitest'
import type { WebServer } from '@deepseek-ai/dsh-host-webserver'
import { apply, type Config } from '../src/index.ts'

afterEach(() => { vi.restoreAllMocks() })

async function setup(options: { origin?: string; settle?: () => Promise<void> } = {}) {
  const ctx = new Context()
  onTestFinished(() => ctx.fiber.dispose())
  if (options.settle !== undefined) ctx.provide('loader', { await: options.settle, entries: () => [], root: { data: [] } } as never)
  const server: Pick<WebServer, 'host' | 'protocol' | 'registerFallback'> = {
    host: '127.0.0.1', protocol: 'http:', registerFallback: () => () => {},
  }
  ctx.provide('webServer', server as WebServer)
  const baseUrl = () => options.origin ?? 'http://127.0.0.1:3080/'
  const auth = { authenticatedUrl: (url: string) => `${url}?token=fixture-token` }
  const removeEntry = ctx.on('webserver/entry-url', (url, entries) => { entries.push({ label: 'dsh web', url: auth.authenticatedUrl(url) }) })
  const log = vi.spyOn(console, 'log').mockImplementation(() => {})
  return { ctx, auth, log, baseUrl, removeEntry }
}

/** Exercise startup through the same plugin entry as the Loader. */
function publishStartup(ctx: Context, config: Pick<Config, 'printUrl'>, baseUrl: () => string): void {
  apply(ctx, { ...config, publicUrl: baseUrl(), surfaceContext: false })
}

it('prints its authenticated advertised URL', async () => {
  const { ctx, baseUrl, auth, log } = await setup({ origin: 'https://public.test/ui/' })
  publishStartup(ctx, { printUrl: true }, baseUrl)
  expect(log).toHaveBeenCalledWith(`dsh web: ${auth.authenticatedUrl('https://public.test/ui/')}`)
})

it('keeps startup dormant when printing is disabled', async () => {
  const { ctx, baseUrl, log } = await setup()
  publishStartup(ctx, { printUrl: false }, baseUrl)
  expect(log).not.toHaveBeenCalled()
})

it('waits for Loader settlement and suppresses a disposed publication', async () => {
  const gate = Promise.withResolvers<undefined>()
  const { ctx, baseUrl, log } = await setup({ settle: () => gate.promise })
  const plugin = ctx.plugin({ apply(scope: Context) { publishStartup(scope, { printUrl: true }, baseUrl) } })
  await plugin.await()
  expect(log).not.toHaveBeenCalled()
  await plugin.dispose()
  gate.resolve(undefined)
  await gate.promise
  await Promise.resolve()
  expect(log).not.toHaveBeenCalled()
})

it('does not publish when the server is unavailable during the audit', async () => {
  const entered = Promise.withResolvers<undefined>()
  const audited = Promise.withResolvers<undefined>()
  const { ctx, baseUrl, log } = await setup({ settle: () => Promise.resolve() })
  vi.spyOn(AppBoot, 'auditStartupEntries').mockImplementation(() => {
    entered.resolve(undefined)
    return audited.promise
  })
  const plugin = ctx.plugin({ apply(scope: Context) { publishStartup(scope, { printUrl: true }, baseUrl) } })
  try {
    await plugin.await()
    await entered.promise
    ctx.set('webServer', undefined)
  } finally {
    audited.resolve(undefined)
    await audited.promise
  }
  expect(log).not.toHaveBeenCalled()
})

it('publishes after successful Loader settlement', async () => {
  const gate = Promise.withResolvers<undefined>()
  const { ctx, baseUrl, auth, log } = await setup({ settle: () => gate.promise })
  publishStartup(ctx, { printUrl: true }, baseUrl)
  expect(log).not.toHaveBeenCalled()
  gate.resolve(undefined)
  await vi.waitFor(() => { expect(log).toHaveBeenCalledWith(`dsh web: ${auth.authenticatedUrl('http://127.0.0.1:3080/')}`) })
})

it('collects an entry registered while application readiness is pending', async () => {
  const gate = Promise.withResolvers<undefined>()
  const { ctx, baseUrl, removeEntry, log } = await setup({ settle: () => gate.promise })
  removeEntry()
  const collect = vi.fn()
  ctx.on('webserver/entry-url', collect)
  publishStartup(ctx, { printUrl: true }, baseUrl)
  expect(collect).not.toHaveBeenCalled()
  ctx.on('webserver/entry-url', (_base, entries) => {
    entries.push({ label: 'dsh late', url: 'https://late.test/' })
  })
  gate.resolve(undefined)
  await vi.waitFor(() => { expect(log).toHaveBeenCalledWith('dsh late: https://late.test/') })
  expect(collect).toHaveBeenCalledOnce()
})

it('does not announce failed Loader startup', async () => {
  const { ctx, baseUrl, log } = await setup({ settle: () => Promise.reject(new Error('loader failed')) })
  publishStartup(ctx, { printUrl: true }, baseUrl)
  await Promise.resolve()
  await Promise.resolve()
  expect(log).not.toHaveBeenCalled()
})

it.each([
  { id: 'webserver', announces: false },
  { id: 'modules', announces: false },
  { id: 'connection', announces: false },
  { id: 'optional-tool', announces: true },
])('announces=$announces after the $id sibling fails', async ({ id, announces }) => {
  const { ctx, baseUrl, log } = await setup()
  ctx.baseUrl = 'file:///'
  await ctx.plugin(Loader)
  ctx.loader.builtins.failure = () => { throw new Error('sibling rejected') }
  await ctx.loader.root.update([{ id, name: 'cordis:failure' }])
  await ctx.loader.await()
  await expect(ctx.loader.resolve(id).fiber?.await()).rejects.toThrow('sibling rejected')
  const audit = vi.spyOn(AppBoot, 'auditStartupEntries')
  publishStartup(ctx, { printUrl: true }, baseUrl)
  await vi.waitFor(() => { expect(audit).toHaveBeenCalledOnce() })
  await Promise.allSettled(audit.mock.results.map(result => result.value as Promise<void>))
  expect(log).toHaveBeenCalledTimes(announces ? 1 : 0)
})

it('publishes at most once across WebApp reloads in the same application', async () => {
  const { ctx, baseUrl, log } = await setup()
  const config = { printUrl: true, publicUrl: baseUrl(), surfaceContext: false }
  const first = ctx.plugin({ apply }, config)
  await first.await()
  await first.dispose()
  await ctx.plugin({ apply }, config).await()
  expect(log).toHaveBeenCalledTimes(1)
})

it('prints every contributed entry in listener order', async () => {
  const { ctx, baseUrl, removeEntry, log } = await setup()
  removeEntry()
  ctx.on('webserver/entry-url', (base, entries) => {
    expect(base).toBe(baseUrl())
    entries.push({ label: 'dsh remote', url: 'https://remote.test/invite' })
  })
  ctx.on('webserver/entry-url', (_base, entries) => {
    entries.push({ label: 'dsh web', url: 'https://web.test/?token=first' })
    entries.push({ label: 'dsh other', url: 'https://other.test/' })
  })
  publishStartup(ctx, { printUrl: true }, baseUrl)
  expect(log.mock.calls.map(call => String(call[0]))).toEqual([
    'dsh remote: https://remote.test/invite',
    'dsh web: https://web.test/?token=first',
    'dsh other: https://other.test/',
  ])
})

it('prints nothing when no provider contributes an entry', async () => {
  const { ctx, baseUrl, removeEntry, log } = await setup()
  removeEntry()
  publishStartup(ctx, { printUrl: true }, baseUrl)
  expect(log).not.toHaveBeenCalled()
})
