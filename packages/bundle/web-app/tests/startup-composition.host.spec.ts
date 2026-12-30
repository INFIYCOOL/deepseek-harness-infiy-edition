/** WebApp prints the tokenized URL of a real Loader composition, and that URL serves the authenticated page. */
import { mkdtemp, mkdir, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { basename, dirname, isAbsolute, join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { Context } from '@deepseek-ai/cordis'
import Include from '@deepseek-ai/cordis-plugin-include'
import Loader from '@deepseek-ai/cordis-plugin-loader'
import LocalCredentials from '@deepseek-ai/dsh-credentials-local'
import * as Connection from '@deepseek-ai/dsh-client-connection'
import { auditStartupEntries } from '@deepseek-ai/dsh-app-boot'
import WebServer, { type WebEntryUrl } from '@deepseek-ai/dsh-host-webserver'
import * as FrontendStatic from '@deepseek-ai/dsh-host-frontend-static'
import { expect, it, onTestFinished, vi } from 'vitest'
import * as Token from '@deepseek-ai/dsh-host-authentication-token'
import * as WebApp from '../src/index.ts'

it('prints its tokenized URL only after the complete authenticated page is reachable', async () => {
  const root = await mkdtemp(join(tmpdir(), 'dsh-token-startup-'))
  const ctx = new Context()
  const originalResolve = WebApp.internals.resolveDistIndex
  const originalLog = vi.spyOn(console, 'log').mockImplementation(() => {})
  onTestFinished(async () => {
    await ctx.fiber.dispose()
    WebApp.internals.resolveDistIndex = originalResolve
    vi.restoreAllMocks()
    if (!isAbsolute(root) || dirname(root) !== resolve(tmpdir()) || !basename(root).startsWith('dsh-token-startup-')) {
      throw new Error(`refusing unexpected fixture cleanup path: ${root}`)
    }
    await rm(root, { recursive: true, force: true })
  })
  const dist = join(root, 'dist')
  await mkdir(dist)
  const index = join(dist, 'index.html')
  await writeFile(index, '<!doctype html><head></head><body>token-startup-ready</body>')
  WebApp.internals.resolveDistIndex = () => index
  const rows = [
    { name: 'webserver', config: { host: '127.0.0.1', port: 0 } },
    { name: 'credentials', config: { path: join(root, 'credentials.yaml'), watch: false } },
    { name: 'connection' },
    { name: 'token', config: { cookieMaxAgeDays: 30 } },
    { name: 'web-app' },
  ]
  const config = join(root, 'cordis.yml')
  await writeFile(config, rows.map(row => `- ${JSON.stringify({ ...row, name: `cordis:${row.name}` })}`).join('\n') + '\n')
  ctx.baseUrl = pathToFileURL(root).href + '/'
  await ctx.plugin(Loader)
  Object.assign(ctx.loader.builtins, {
    include: Include, webserver: WebServer, credentials: LocalCredentials,
    connection: Connection, token: Token, frontend: FrontendStatic,
    'web-app': WebApp,
  })
  await ctx.loader.create({ name: 'cordis:include', config: { path: pathToFileURL(config).href } })
  await ctx.loader.await()
  await auditStartupEntries(ctx[Context.root], 'startup fixture', () => {})
  await vi.waitFor(() => {
    expect(originalLog.mock.calls.some(call => String(call[0]).startsWith('dsh web: '))).toBe(true)
  })
  const printed = originalLog.mock.calls.map(call => String(call[0])).find(line => line.startsWith('dsh web: '))!
  const url = new URL(printed.slice('dsh web: '.length))
  expect(url.origin).toBe(ctx.webServer.getOrigin())
  expect(url.pathname).toBe('/')
  expect(url.searchParams.get('token')).toMatch(/^[A-Za-z0-9_-]{43}$/u)
  const login = await fetch(url, { redirect: 'manual' })
  expect(login.status).toBe(303)
  expect(login.headers.get('location')).toBe('./')
  const cookie = login.headers.get('set-cookie')?.split(';', 1)[0]
  if (cookie === undefined) throw new Error('Token startup did not issue a browser Cookie')
  const page = await fetch(new URL('./', url), { headers: { cookie } })
  expect(page.status).toBe(200)
  expect(await page.text()).toContain('token-startup-ready')
  const result = ctx.connection.authentication.authenticate({ headers: { host: new URL(url).host, cookie } })
  expect('peer' in result).toBe(true)
  const entries: WebEntryUrl[] = []
  ctx.emit(ctx.webServer, 'webserver/entry-url', ctx.webServer.getOrigin(), entries)
  expect(entries).toHaveLength(1)
  expect(entries[0]?.url).toBe(url.href)
})
