// Minimal SDK JSON-RPC runtime used by the native frontend transport tests.
// It answers the handshake, acknowledges one prompt with a scripted assistant
// message, and exits on shutdown — no model request, no key.
import { createInterface } from 'node:readline'

const send = (frame) => process.stdout.write(`${JSON.stringify(frame)}\n`)

const lines = createInterface({ input: process.stdin })
lines.on('line', (line) => {
  if (!line.trim()) return
  const frame = JSON.parse(line)
  switch (frame.method) {
    case 'initialize':
      send({ jsonrpc: '2.0', id: frame.id, result: { serverInfo: { name: 'deepseek-harness-sdk-runtime', version: 'test' } } })
      break
    case 'session/query':
      send({ jsonrpc: '2.0', id: frame.id, result: { kind: 'prompt', messageId: 'm1' } })
      send({
        jsonrpc: '2.0',
        method: 'session.event',
        params: {
          sessionId: 'main',
          event: {
            type: 'assistant/message', seq: 2, time: 0,
            data: { turn: 1, step: 1, message: { content: [{ type: 'text', text: 'pong' }] } },
          },
        },
      })
      break
    case 'shutdown':
      send({ jsonrpc: '2.0', id: frame.id, result: {} })
      process.exit(0)
      break
    default:
      send({ jsonrpc: '2.0', id: frame.id, error: { code: -32601, message: 'unknown method' } })
  }
})
