/** Identity and content digest of a Computer Use application directory. */

import { createHash } from 'node:crypto'
import { lstatSync, readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

/** Native application name shared with the provider receipt. */
export const CUA_APPLICATION = 'DSH Computer Use.app'

/**
 * Hash application-relative file names, bytes and executable bits, matching build_app.py.
 * @param application - Real application directory; links and special files are rejected.
 * @returns SHA-256 of the complete application, including its notarization ticket.
 */
export function cuaApplicationDigest(application: string): string {
  const root = lstatSync(application)
  if (!root.isDirectory() || root.isSymbolicLink()) throw new Error('CUA application must be a real directory')
  const files: string[] = []
  const visit = (directory: string): void => {
    for (const name of readdirSync(join(application, directory))) {
      const path = directory ? `${directory}/${name}` : name
      const stat = lstatSync(join(application, path))
      if (stat.isDirectory()) visit(path)
      else if (stat.isFile()) files.push(path)
      else throw new Error(`CUA application contains a link or special file: ${path}`)
    }
  }
  visit('')
  const digest = createHash('sha256')
  for (const path of files.sort()) {
    const file = join(application, path)
    digest.update(`${path}\0`).update(createHash('sha256').update(readFileSync(file)).digest())
      .update(Buffer.from([(lstatSync(file).mode & 0o111) === 0 ? 0 : 1]))
  }
  return digest.digest('hex')
}
