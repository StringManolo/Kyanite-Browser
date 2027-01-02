#!/usr/bin/env python3
"""Pasting and copying with the real browser under Xvfb. Needs Xvfb, xdotool and xclip.
   run.py <path to kyanite-browser> [--shot file.png]"""
import http.server, os, subprocess, sys, tempfile, threading, time

browser = sys.argv[1]
shot = sys.argv[sys.argv.index('--shot') + 1] if '--shot' in sys.argv else None
PAGE = b"""<!doctype html><meta charset=utf-8><title>clip</title>
<style>body{margin:0}input,textarea,button{position:absolute;left:20px;width:400px;height:30px}</style>
<input id=i style="top:20px"><textarea id=t style="top:80px"></textarea>
<button id=c style="top:140px">Copy</button><button id=r style="top:200px">Report</button>
<script>
const say = (k, v) => fetch('/say/' + k, { method: 'POST', body: v });
c.onclick = () => navigator.clipboard.writeText('copied by the page').then(() => say('copied', 'yes'));
r.onclick = () => { say('input', i.value); say('area', t.value); };
navigator.clipboard.writeText('written without a click');
say('ready', '1');
</script>"""
said, visited = {}, []

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        visited.append(self.path)
        self.send_response(200); self.send_header('Content-Type', 'text/html'); self.end_headers(); self.wfile.write(PAGE)
    def do_POST(self):
        said[self.path[5:]] = self.rfile.read(int(self.headers['Content-Length'] or 0)).decode()
        self.send_response(204); self.end_headers()

server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), H)
threading.Thread(target=server.serve_forever, daemon=True).start()
base = f'http://127.0.0.1:{server.server_port}'
env = dict(os.environ, DISPLAY=':77', HOME=tempfile.mkdtemp())
env.pop('WAYLAND_DISPLAY', None)
x = subprocess.Popen(['Xvfb', ':77', '-screen', '0', '1280x900x24'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)

def sh(*a): return subprocess.run(a, env=env, capture_output=True, text=True, timeout=10).stdout
def put(text):   # xclip stays alive as the owner of the selection
    p = subprocess.Popen(['xclip', '-selection', 'clipboard'], env=env, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    p.stdin.write(text.encode()); p.stdin.close(); time.sleep(.5)
def got(): 
    try: return sh('xclip', '-selection', 'clipboard', '-o')
    except subprocess.TimeoutExpired: return '<no answer>'
def click(px, py): sh('xdotool', 'mousemove', str(px), str(py), 'click', '1'); time.sleep(.6)
def key(*k): sh('xdotool', 'key', *k); time.sleep(1.2)
def report(field, wanted, s=30):   # asks the page until the field holds the text
    end = time.time() + s
    while time.time() < end:
        said.pop(field, None); click(220, TOP + 215); until(lambda: field in said, 10)
        if said.get(field) == wanted: break
    return said.get(field)
def until(f, s=60):
    end = time.time() + s
    while time.time() < end and not f(): time.sleep(.3)
    return f()

bad = 0
def check(name, ok, detail=''):
    global bad
    bad += not ok
    print('ok  ' if ok else 'FAIL', name, '' if ok else repr(detail)[:200])

put('before start: áéí ñ €')   # copied before the browser exists
out = open(os.environ.get('BROWSER_LOG', os.devnull), 'w')
b = subprocess.Popen([browser, base + '/'], env=env, stdout=out, stderr=out)
try:
    if not until(lambda: 'ready' in said): sys.exit('the page never loaded')
    time.sleep(2)
    TOP = int(os.environ.get('TOOLBAR', 66))   # height of tabs and address bar
    # Without a window manager nobody gives the window the keyboard.
    sh('xdotool', 'search', '--name', 'Kyanite Browser', 'windowfocus')
    check('a page cannot copy without a click', got() == 'before start: áéí ñ €', got())
    click(220, TOP + 35); key('ctrl+v')
    value = report('input', 'before start: áéí ñ €')
    check('paste into a field what was copied before starting', value == 'before start: áéí ñ €', value)
    long = 'línea larga ' * 3000    # goes in pieces (INCR)
    put(long); click(220, TOP + 95); key('shift+Insert')
    value = report('area', long, 60)
    check('Shift+Insert, a long text into a textarea', value == long, (len(value or ''), len(long)))
    click(220, TOP + 155); until(lambda: 'copied' in said, 30); until(lambda: got() == 'copied by the page', 15)
    check('the copy button of a page', got() == 'copied by the page', got())
    click(220, TOP + 35); key('ctrl+a'); key('ctrl+v')
    value = report('input', 'copied by the page')
    check('paste what the browser itself copied', value == 'copied by the page', value)
    put(base + '/pasted-address')
    if shot: sh('import', '-window', 'root', shot)
    click(600, TOP - 17); key('ctrl+a'); key('ctrl+v'); key('Return')
    check('paste into the address bar', until(lambda: any('pasted-address' in p for p in visited), 15), visited)
finally:
    b.kill(); b.wait(); x.terminate(); x.wait(); sh('pkill', 'xclip')
sys.exit(1 if bad else 0)
