/**
 * The environment a native test fixture builds in, which on Windows is the MSVC developer environment
 * `vcvarsall.bat` sets up for the target, with `DSH_NODE_API_HEADERS` naming the root of the
 * `node-api-headers` package (`include/` headers, `def/` Windows symbol lists).
 */
import { spawnSync } from 'node:child_process'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'

/** Separates `vcvarsall.bat` output from the environment it leaves. */
const ENVIRONMENT_MARKER = '--- dsh native build environment ---'

/**
 * The `vcvarsall.bat` argument that targets `arch` from this build host.
 * @param host - Build host architecture.
 * @param arch - Target architecture.
 * @returns The target itself on a matching host, otherwise `<host>_<target>`.
 */
export function vcvarsallTarget(host: string, arch: string): string {
  return host === arch ? arch : `${host}_${arch}`
}

/**
 * Read the environment `set` printed after {@link ENVIRONMENT_MARKER}.
 * @param output - Output of `vcvarsall.bat`, the marker, and `set`.
 * @returns The environment variables after the marker; throws when the marker is missing.
 */
export function parseDeveloperEnvironment(output: string): Record<string, string> {
  const lines = output.split(/\r?\n/u)
  // `echo` keeps the space before `&&`.
  const marker = lines.findIndex(line => line.trim() === ENVIRONMENT_MARKER)
  if (marker < 0) throw new Error('native build: vcvarsall.bat printed no environment')
  const environment: Record<string, string> = {}
  for (const line of lines.slice(marker + 1)) {
    const separator = line.indexOf('=', 1)
    if (separator > 0) environment[line.slice(0, separator)] = line.slice(separator + 1)
  }
  return environment
}

/**
 * The environment native test builds for a target run in: the calling environment, or on Windows the MSVC
 * developer environment that `vcvarsall.bat` of the newest Visual Studio installation with the target's C++
 * tools sets up, with `DSH_NODE_API_HEADERS` added.
 * @param arch - Target architecture.
 * @param environment - Calling environment.
 * @returns The build environment; throws when Windows lacks the target's C++ tools.
 */
export function nativeBuildEnvironment(arch: string, environment: NodeJS.ProcessEnv = process.env): NodeJS.ProcessEnv {
  const headers = dirname(createRequire(import.meta.url).resolve('node-api-headers/package.json'))
  return { ...toolchainEnvironment(arch, environment), DSH_NODE_API_HEADERS: headers }
}

/**
 * @param arch - Target architecture.
 * @param environment - Calling environment.
 * @returns The calling environment, or on Windows the target's MSVC developer environment.
 */
function toolchainEnvironment(arch: string, environment: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  if (process.platform !== 'win32') return environment
  const component = new Map([
    ['x64', 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'],
    ['arm64', 'Microsoft.VisualStudio.Component.VC.Tools.ARM64'],
  ]).get(arch)
  if (component === undefined) throw new Error(`native build: unsupported Windows architecture ${arch}`)
  if (environment.VSCMD_ARG_TGT_ARCH === arch) return environment
  // Windows names are case-insensitive, but a copied environment object no longer is.
  const programFiles = Object.entries(environment).find(([name]) => name.toLowerCase() === 'programfiles(x86)')?.[1]
  const located = programFiles === undefined ? undefined : spawnSync(join(programFiles, 'Microsoft Visual Studio', 'Installer', 'vswhere.exe'),
    ['-latest', '-products', '*', '-requires', component, '-property', 'installationPath'], { encoding: 'utf8', env: environment, windowsHide: true })
  const installation = located?.status === 0 ? located.stdout.trim() : ''
  if (installation === '') throw new Error(`native build: win32-${arch} needs Visual Studio C++ build tools (${component})`)
  const vcvarsall = join(installation, 'VC', 'Auxiliary', 'Build', 'vcvarsall.bat')
  const target = vcvarsallTarget(process.arch, arch)
  const result = spawnSync('cmd.exe', ['/d', '/s', '/c', `"call "${vcvarsall}" ${target} && echo ${ENVIRONMENT_MARKER} && set"`], {
    encoding: 'utf8', env: environment, windowsHide: true, windowsVerbatimArguments: true, maxBuffer: 16 * 1024 * 1024,
  })
  if (result.error) throw result.error
  if (result.status !== 0) throw new Error(`native build: vcvarsall.bat ${target} failed (${String(result.status)}): ${result.stdout}`)
  return parseDeveloperEnvironment(result.stdout)
}
