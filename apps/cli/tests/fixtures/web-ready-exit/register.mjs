// Exit the long-lived `dsh web` process once it prints its ready line, so an
// assembled snapshot can assert that line without an external supervisor.
const originalLog = console.log
console.log = (...args) => {
  originalLog(...args)
  if (typeof args[0] === 'string' && args[0].startsWith('dsh web: ')) {
    setTimeout(() => process.exit(0), 250)
  }
}
