const fs = require('fs');
const readline = require('readline');
fs.appendFileSync(process.env.FAKE_LOG, JSON.stringify({
  cwd: process.cwd(), argv: process.argv.slice(2), home: process.env.HOME,
  state: process.env.CODEGRAPH_STATE_DIR
}) + '\n');
readline.createInterface({ input: process.stdin }).on('line', line => {
  const request = JSON.parse(line);
  if (request.id === undefined) return;
  const result = request.method === 'initialize' ? {} : {
    content: [{ type: 'text', text: process.env.FAKE_ERROR ? 'fake MCP error' : JSON.stringify(request.params) }],
    isError: Boolean(process.env.FAKE_ERROR)
  };
  process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id: request.id, result }) + '\n');
});
