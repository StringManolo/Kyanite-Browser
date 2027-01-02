#!/usr/bin/env python3
"""Runs Kyanite Chat in a browser (two instances) and writes a report of what fails.
   run.py --app <KyaniteChat folder> --browser <path to kyanite-browser> [--chromium <path>]"""
import argparse, asyncio, collections, functools, http.client, http.server, json, os, pathlib, shutil, socket, subprocess, sys, threading, time
import websockets

HERE = pathlib.Path(__file__).parent
ap = argparse.ArgumentParser(); ap.add_argument('--app', required=True); ap.add_argument('--browser'); ap.add_argument('--chromium')
ap.add_argument('--out', default='report'); ap.add_argument('--seconds', type=int, default=900)
ap.add_argument('--level', default='fast', choices=['fast', 'balanced', 'onion'], help='balanced goes through a local TURN server (needs coturn)')
ap.add_argument('--onion', help='path to kyanite-onion, for --level onion; Tor is replaced by a local SOCKS')
ap.add_argument('--full-kdf', action='store_true', help='keep 64 MiB Argon2id in the app (very slow in an interpreter)'); args = ap.parse_args()
OUT = pathlib.Path(args.out).resolve(); OUT.mkdir(parents=True, exist_ok=True)

# A copy of the app with the probe loaded first and a local tracker, so the run needs no internet.
def prepare():
    app = OUT / 'app'; shutil.rmtree(app, ignore_errors=True)
    shutil.copytree(args.app, app, ignore=shutil.ignore_patterns('.git', 'tests', 'kd', 'docs'))
    for n in ('probe.js', 'driver.js'): shutil.copy(HERE / n, app / f'__{n}')
    (app / '__module.js').write_text('export const ok = 1;\n')
    worker = app / 'modules/crypto.worker.js'; code = worker.read_text(); assert 'memorySize:65536' in code
    (app / '__kdf.js').write_text(code)      # the real cost is measured by the probe
    if not args.full_kdf: worker.write_text(code.replace('memorySize:65536', 'memorySize:1024'))
    (app / '__worker.js').write_text("onmessage = e => postMessage(e.data === 'ping' ? 'pong' : e.data);\n")
    html = (app / 'index.html').read_text()
    html = html.replace('connect-src ', 'connect-src ws://127.0.0.1:8777 ', 1)
    html = html.replace('<head>', '<head>\n<script src="/__probe.js"></script>', 1).replace('</body>', '<script src="/__driver.js"></script>\n</body>', 1)
    (app / 'index.html').write_text(html)
    js = (app / 'app.js').read_text(); assert 'appId: APP_ID,' in js
    (app / 'app.js').write_text(js.replace('appId: APP_ID,', "appId: APP_ID, relayUrls: ['ws://127.0.0.1:8777'], relayRedundancy: 1,", 1))
    if args.level == 'balanced':     # the public relay of the app becomes the local one
        code = (app / 'app.js').read_text(); start = code.index('const TURN_SERVERS = ['); end = code.index('\n];\n', start) + 4
        relay = f"const TURN_SERVERS = [{{ urls:['turn:{address()}:3479?transport=tcp'], username:'kyanite', credential:'test' }}];\n"
        (app / 'app.js').write_text(code[:start] + relay + code[end:])
    return app

# A relay refuses the loopback: use the address of the network.
def address():
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
        s.connect(('192.0.2.1', 9)); return s.getsockname()[0]

def turn_server():
    ip = address()
    return subprocess.Popen(['turnserver', '-n', '--listening-ip', ip, '--relay-ip', ip, '--listening-port', '3479', '--lt-cred-mech',
        '--user', 'kyanite:test', '--realm', 'kyanite', '--no-tls', '--no-dtls', '--no-cli', '--allow-loopback-peers', '--log-file', str(OUT / 'turn.log'), '--simple-log'],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

tokens = {}   # role -> token of its kyanite-onion
onions = {}   # X-Token -> local port of that device's kyanite-onion

def onion_services(app):
    """Two real kyanite-onion, and a SOCKS that leads each onion name to its peer port."""
    names = {chr(ord('a') + i) * 56 + '.onion': 8811 + i for i in range(2)}
    listener = socket.create_server(('127.0.0.1', 8830))
    def pipe(a, b):
        try:
            while data := a.recv(65536): b.sendall(data)
        except OSError: pass
        for s in (a, b):
            try: s.shutdown(socket.SHUT_RDWR)
            except OSError: pass
    def serve(c):
        f = c.makefile('rb')
        f.read(3); c.sendall(b'\x05\x00')
        head = f.read(5); name = f.read(head[4]).decode(); f.read(2)
        try: peer = socket.create_connection(('127.0.0.1', names[name]))
        except (OSError, KeyError): c.sendall(b'\x05\x04\x00\x01' + bytes(6)); return c.close()
        c.sendall(b'\x05\x00\x00\x01' + bytes(6))
        threading.Thread(target=pipe, args=(c, peer), daemon=True).start(); pipe(peer, c)
    def accept():
        while True: threading.Thread(target=serve, args=(listener.accept()[0],), daemon=True).start()
    threading.Thread(target=accept, daemon=True).start()
    started, tokens = [], {}
    for i, (role, name) in enumerate(zip('AB', names)):
        p = subprocess.Popen([args.onion, '--app', str(app), '--data', str(OUT / f'onion-{role}'), '--port', str(8801 + i),
            '--peer-port', str(8811 + i), '--socks', '127.0.0.1:8830', '--onion', name], stdout=subprocess.PIPE, text=True)
        tokens[role] = p.stdout.readline().strip().split('#onion=')[1]; onions[tokens[role]] = 8801 + i; started.append(p)
    return started, tokens

async def tracker():
    rooms = {}
    async def handle(ws):
        async for raw in ws:
            m = json.loads(raw); peers = rooms.setdefault(m['info_hash'], {}); me = m['peer_id']; peers[me] = ws
            if 'answer' in m:
                to = peers.get(m['to_peer_id'])
                if to: await to.send(json.dumps(dict(action='announce', info_hash=m['info_hash'], peer_id=me, offer_id=m['offer_id'], answer=m['answer'])))
                continue
            for o, p in zip(m.get('offers', []), [p for p in peers if p != me]):
                try: await peers[p].send(json.dumps(dict(action='announce', info_hash=m['info_hash'], peer_id=me, offer_id=o['offer_id'], offer=o['offer'])))
                except Exception: del peers[p]
            await ws.send(json.dumps(dict(action='announce', info_hash=m['info_hash'], interval=8)))
    async with websockets.serve(handle, '127.0.0.1', 8777, max_size=None):
        await asyncio.Future()

link = [None]
def server(app, port, events):
    class H(http.server.SimpleHTTPRequestHandler):
        extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, '.js': 'text/javascript'}
        def log_message(self, *a): pass
        def reply(self, code, body=b''):
            self.send_response(code); self.send_header('Content-Length', str(len(body))); self.end_headers(); self.wfile.write(body)
        def body(self): return self.rfile.read(int(self.headers.get('Content-Length') or 0))
        def onion(self, data=None):   # the API of this device's kyanite-onion
            to = onions[self.headers['X-Token']]
            c = http.client.HTTPConnection('127.0.0.1', to, timeout=60)
            c.request(self.command, self.path, body=data, headers={'X-Token': self.headers['X-Token']})
            r = c.getresponse(); answer = r.read(); self.send_response(r.status)
            for h in ('Content-Type', 'Content-Length', 'X-From'):
                if r.getheader(h): self.send_header(h, r.getheader(h))
            self.end_headers(); self.wfile.write(answer)
        def do_POST(self):
            if self.path.startswith('/api/'): return self.onion(self.body())
            try: events.append(json.loads(self.body()))
            except Exception: pass
            self.reply(204)
        def do_PUT(self): link[0] = self.body(); self.reply(204)
        def do_GET(self):
            if self.path.startswith('/api/'): return self.onion()
            if self.path == '/__kv': return self.reply(200, link[0]) if link[0] else self.reply(204)
            super().do_GET()
        def send_error(self, code, *a, **k):
            events.append(dict(kind='error', text=f'HTTP {code} for {self.path}')); super().send_error(code, *a, **k)
    s = http.server.ThreadingHTTPServer(('127.0.0.1', port), functools.partial(H, directory=str(app)))
    threading.Thread(target=s.serve_forever, daemon=True).start(); return s

def run(name, command, x11):
    link[0] = None
    app = OUT / 'app'; events = {'A': [], 'B': []}; procs = []; servers = []
    for i, role in enumerate('AB'):
        port = 8700 + i + (10 if x11 else 0); servers.append(server(app, port, events[role]))
        home = OUT / f'home-{name}-{role}'; shutil.rmtree(home, ignore_errors=True); home.mkdir()
        env = dict(os.environ, HOME=str(home), RUST_BACKTRACE='1'); url = f'http://127.0.0.1:{port}/?role={role}&level={args.level}' + (f'#onion={tokens[role]}' if tokens else '')
        if x11:
            display = f':{90 + i}'; env['DISPLAY'] = display
            procs.append(('x', role, subprocess.Popen(['Xvfb', display, '-screen', '0', '1280x900x24'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))); time.sleep(2)
        log = open(OUT / f'{name}-{role}.log', 'w')
        procs.append(('browser', role, subprocess.Popen(command(url, home), env=env, stdout=log, stderr=log)))
        time.sleep(3)
    end = time.time() + args.seconds; crashed = {}
    while time.time() < end:
        for kind, role, p in procs:
            if kind == 'browser' and p.poll() is not None: crashed[role] = p.returncode
        if crashed or all(any(e.get('kind') == 'flow-done' for e in events[r]) and any(e.get('kind') == 'probe-done' for e in events[r]) for r in 'AB'): break
        time.sleep(2)
    if x11:
        for i, role in enumerate('AB'):
            subprocess.run(['import', '-display', f':{90 + i}', '-window', 'root', str(OUT / f'{name}-{role}.png')], stderr=subprocess.DEVNULL)
    for _, _, p in reversed(procs):
        p.terminate()
        try: p.wait(10)
        except subprocess.TimeoutExpired: p.kill()
    for s in servers: s.shutdown(); s.server_close()
    (OUT / f'{name}-events.json').write_text(json.dumps(events, indent=1))
    return events, crashed

def section(name, events, crashed):
    out = [f'\n## {name}\n']
    if crashed: out.append(f'**The browser exited by itself:** {crashed} (see the log).\n')
    for role in 'AB':
        ev = events[role]
        if not ev: out.append(f'**Instance {role}: the page never ran a script.**\n'); continue
    feats = collections.OrderedDict()
    for e in events['A']:
        if e.get('kind') == 'feature': feats[e['name']] = e
    bad = [f for f in feats.values() if not f['ok']]
    out.append(f'\n### Web APIs: {len(feats) - len(bad)} of {len(feats)} work\n\n| API | Result | Detail |\n|---|---|---|\n')
    out += [f"| {f['name']} | {'ok' if f['ok'] else '**FAILS**'} | {f['why'].replace('|', '/')} |\n" for f in feats.values()]
    out.append('\n### Using the chat\n\n| Step | A | B |\n|---|---|---|\n')
    steps = {r: {e['name']: e for e in events[r] if e.get('kind') == 'step'} for r in 'AB'}
    for n in dict.fromkeys([*steps['A'], *steps['B']]):
        cell = lambda r: '-' if n not in steps[r] else f"ok ({steps[r][n].get('seconds', 0)} s)" if steps[r][n]['ok'] else '**FAILS** ' + steps[r][n].get('why', '')[:160].replace('|', '/').replace('\n', ' ')
        out.append(f"| {n} | {cell('A')} | {cell('B')} |\n")
    errors = collections.Counter((e['kind'], e['text']) for r in 'AB' for e in events[r] if e.get('kind') in ('error', 'rejection', 'console.error', 'console.warn'))
    out.append('\n### JavaScript errors and warnings\n\n' + (''.join(f'- `{k}` ×{n}: {t[:300]}\n' for (k, t), n in errors.most_common(40)) or '_None._\n'))
    return ''.join(out)

def main():
    prepare()
    threading.Thread(target=lambda: asyncio.run(tracker()), daemon=True).start(); time.sleep(1)
    relay = turn_server() if args.level == 'balanced' else None
    services = []
    if args.level == 'onion':
        services, found = onion_services(OUT / "app"); tokens.update(found)
    report = ['# Kyanite Chat on Kyanite Browser\n', f"Run {time.strftime('%Y-%m-%d %H:%M UTC', time.gmtime())}. Two instances, a local tracker, {args.level} level. Files are handed to the app by script: choosing one with the mouse is not tested. " + ("" if args.full_kdf else "The app derives keys with 1 MiB instead of 64 so the run finishes; the real cost is in the table of APIs.") + "\n"]
    if args.chromium:     # the control: if a step fails here too, the fault is in the test or the app
        c = lambda url, home: [args.chromium, '--headless=new', '--no-sandbox', '--disable-gpu', f'--user-data-dir={home}/p', '--remote-debugging-port=0',
                               '--disable-features=WebRtcHideLocalIpsWithMdns', '--allow-loopback-in-peer-connection', url]
        report.append(section('Control: Chromium', *run('chromium', c, False)))
    if args.browser:
        report.append(section('Kyanite Browser', *run('kyanite', lambda url, home: [args.browser, url], True)))
    if relay: relay.terminate()
    for s in services: s.terminate()
    (OUT / 'report.md').write_text(''.join(report))
    shutil.rmtree(OUT / 'app'); [shutil.rmtree(h, ignore_errors=True) for h in OUT.glob('home-*')]
    print((OUT / 'report.md').read_text())

main()
