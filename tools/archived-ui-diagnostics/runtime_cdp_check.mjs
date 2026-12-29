const port = Number(process.argv[2]);
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('Invalid loopback debug port.');
let target;
for (let attempt = 0; attempt < 30; attempt += 1) {
  const response = await fetch(`http://127.0.0.1:${port}/json/list`);
  if (!response.ok) throw new Error(`DevTools returned HTTP ${response.status}.`);
  const targets = await response.json();
  target = targets.find((item) => item.type === 'page');
  if (target && target.url !== 'about:blank') break;
  await new Promise((resolve) => setTimeout(resolve, 500));
}
if (!target) throw new Error('No WebView2 page target appeared.');
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.addEventListener('open', resolve, { once: true });
  socket.addEventListener('error', reject, { once: true });
});
let nextId = 0;
const pending = new Map();
socket.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  if (!message.id) return;
  const waiter = pending.get(message.id);
  if (!waiter) return;
  pending.delete(message.id);
  if (message.error) waiter.reject(new Error(message.error.message));
  else waiter.resolve(message.result);
});
function cdp(method, params = {}) {
  const id = ++nextId;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params }));
  });
}
await cdp('Runtime.enable');
const result = await cdp('Runtime.evaluate', {
  expression: `JSON.stringify({title:document.title,url:location.href,readyState:document.readyState,bodyText:document.body?.innerText?.slice(0,5000) ?? null,rootPresent:!!document.querySelector('#root'),rootChildren:document.querySelector('#root')?.children.length ?? 0})`,
  returnByValue: true
});
console.log(JSON.stringify({targetUrl:target.url, document:JSON.parse(result.result.value)}));
socket.close();
