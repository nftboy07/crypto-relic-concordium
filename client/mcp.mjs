// Minimal MCP (streamable HTTP) client for the Concordium Agent Registry MCP.
// Usage: node mcp.mjs list | node mcp.mjs call <tool> '<json-args>'
import https from 'node:https';
import { SocksProxyAgent } from 'socks-proxy-agent';

const agent = new SocksProxyAgent('socks5h://127.0.0.1:10808');
let sessionId = null;
let nextId = 1;

function post(bodyObj) {
  return new Promise((resolve, reject) => {
    const data = JSON.stringify(bodyObj);
    const headers = {
      'content-type': 'application/json',
      accept: 'application/json, text/event-stream',
      'content-length': Buffer.byteLength(data),
    };
    if (sessionId) headers['mcp-session-id'] = sessionId;
    const req = https.request(
      'https://agent-registry-mcp.concordium.com/mcp',
      { method: 'POST', headers, agent, timeout: 45000 },
      (res) => {
        if (res.headers['mcp-session-id']) sessionId = res.headers['mcp-session-id'];
        const chunks = [];
        res.on('data', (c) => chunks.push(c));
        res.on('end', () => resolve({ status: res.statusCode, text: Buffer.concat(chunks).toString('utf8') }));
      }
    );
    req.on('timeout', () => req.destroy(new Error('request timeout')));
    req.on('error', reject);
    req.write(data);
    req.end();
  });
}

async function rpc(method, params, isNotification = false) {
  const body = { jsonrpc: '2.0', method, params };
  if (!isNotification) body.id = nextId++;
  const { text } = await post(body);
  if (isNotification) return null;
  if (text.trim().startsWith('{')) return JSON.parse(text);
  const dataLines = text.split('\n').filter((l) => l.startsWith('data:'));
  return JSON.parse(dataLines[dataLines.length - 1].slice(5));
}

await rpc('initialize', {
  protocolVersion: '2025-03-26',
  capabilities: {},
  clientInfo: { name: 'relic-build', version: '1.0.0' },
});
await rpc('notifications/initialized', {}, true);

const cmd = process.argv[2];
if (cmd === 'list') {
  const r = await rpc('tools/list', {});
  console.log(JSON.stringify(r.result?.tools?.map((t) => ({ name: t.name, schema: t.inputSchema })), null, 2));
} else if (cmd === 'call') {
  const tool = process.argv[3];
  const args = JSON.parse(process.argv[4] || '{}');
  const r = await rpc('tools/call', { name: tool, arguments: args });
  console.log(JSON.stringify(r, null, 2));
} else {
  console.error('usage: list | call <tool> <json>');
  process.exit(1);
}
