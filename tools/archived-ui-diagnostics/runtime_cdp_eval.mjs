const port = Number(process.argv[2]);
const expression = process.argv[3];
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('Invalid loopback debug port.');
if (!expression) throw new Error('A Runtime.evaluate expression is required.');
const response = await fetch(`http://127.0.0.1:${port}/json/list`);
if (!response.ok) throw new Error(`DevTools returned HTTP ${response.status}.`);
const target = (await response.json()).find((item) => item.type === 'page');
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
const result = await cdp('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
if (result.exceptionDetails) throw new Error(result.exceptionDetails.text);
console.log(typeof result.result.value === 'string' ? result.result.value : JSON.stringify(result.result.value));
socket.close();
