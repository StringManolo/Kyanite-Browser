// Runs before the app. Records every error and checks each web API Kyanite Chat relies on.
// Written plainly on purpose: it must still run when the browser under test lacks newer features.
(function () {
  var queue = [];
  function send(o) {
    queue.push(o);
    try { var x = new XMLHttpRequest(); x.open('POST', '/__log'); x.send(JSON.stringify(o)); }
    catch (e) { try { fetch('/__log', { method: 'POST', body: JSON.stringify(o) }); } catch (e2) { console.log('KYTEST ' + JSON.stringify(o)); } }
  }
  window.__kytest = send;
  function text(a) { return Array.prototype.map.call(a, function (v) { return v && v.stack ? v.message + ' | ' + v.stack : String(v); }).join(' ').slice(0, 600); }
  window.addEventListener('error', function (e) { send({ kind: 'error', text: (e.message || 'resource failed: ' + (e.target && (e.target.src || e.target.href))) + ' @ ' + (e.filename || '') + ':' + (e.lineno || '') }); }, true);
  window.addEventListener('unhandledrejection', function (e) { send({ kind: 'rejection', text: text([e.reason]) }); });
  ['error', 'warn'].forEach(function (k) { var o = console[k]; console[k] = function () { send({ kind: 'console.' + k, text: text(arguments) }); if (o) o.apply(console, arguments); }; });
  send({ kind: 'info', text: navigator.userAgent });

  var checks = {
    'secure context': function () { return window.isSecureContext === true; },
    'TextEncoder/TextDecoder': function () { return new TextDecoder().decode(new TextEncoder().encode('ñ€')) === 'ñ€'; },
    'crypto.getRandomValues': function () { return crypto.getRandomValues(new Uint8Array(32)).some(function (x) { return x; }); },
    'crypto.randomUUID': function () { return crypto.randomUUID().length === 36; },
    'subtle SHA-256': function () { return crypto.subtle.digest('SHA-256', new Uint8Array(3)).then(function (d) { return d.byteLength === 32; }); },
    'subtle HKDF': function () { return crypto.subtle.importKey('raw', new Uint8Array(32), 'HKDF', false, ['deriveBits']).then(function (k) { return crypto.subtle.deriveBits({ name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new Uint8Array(1) }, k, 512); }).then(function (b) { return b.byteLength === 64; }); },
    'subtle PBKDF2': function () { return crypto.subtle.importKey('raw', new Uint8Array(8), 'PBKDF2', false, ['deriveBits']).then(function (k) { return crypto.subtle.deriveBits({ name: 'PBKDF2', hash: 'SHA-256', salt: new Uint8Array(16), iterations: 1000 }, k, 256); }).then(function (b) { return b.byteLength === 32; }); },
    'subtle AES-GCM': function () { var iv = new Uint8Array(12); return crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']).then(function (k) { return crypto.subtle.encrypt({ name: 'AES-GCM', iv: iv }, k, new Uint8Array(5)).then(function (c) { return crypto.subtle.decrypt({ name: 'AES-GCM', iv: iv }, k, c); }); }).then(function (p) { return p.byteLength === 5; }); },
    'subtle ECDH P-256': function () { var a = { name: 'ECDH', namedCurve: 'P-256' }; return Promise.all([crypto.subtle.generateKey(a, false, ['deriveBits']), crypto.subtle.generateKey(a, false, ['deriveBits'])]).then(function (k) { return crypto.subtle.deriveBits({ name: 'ECDH', public: k[1].publicKey }, k[0].privateKey, 256); }).then(function (b) { return b.byteLength === 32; }); },
    'BigInt': function () { return (BigInt(2) ** BigInt(200)).toString().length > 50; },
    'WebAssembly': function () { return WebAssembly.instantiate(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])).then(function () { return true; }); },
    'dynamic import': function () { return import('/__module.js').then(function (m) { return m.ok === 1; }); },
    'Worker': function () { return new Promise(function (ok) { var w = new Worker('/__worker.js'); w.onmessage = function (e) { ok(e.data === 'pong'); w.terminate(); }; w.postMessage('ping'); }); },
    'structured clone to Worker': function () { return new Promise(function (ok) { var w = new Worker('/__worker.js'); w.onmessage = function (e) { ok(e.data instanceof Uint8Array && e.data[0] === 7); w.terminate(); }; w.postMessage(new Uint8Array([7])); }); },
    'localStorage': function () { localStorage.setItem('__t', '1'); return localStorage.getItem('__t') === '1'; },
    'sessionStorage': function () { sessionStorage.setItem('__t', '1'); return sessionStorage.getItem('__t') === '1'; },
    'IndexedDB': function () { return new Promise(function (ok, no) { var r = indexedDB.open('__t', 1); r.onupgradeneeded = function () { r.result.createObjectStore('s', { keyPath: 'id' }).createIndex('i', 'v'); }; r.onerror = function () { no(r.error); }; r.onsuccess = function () { var t = r.result.transaction('s', 'readwrite'); t.objectStore('s').put({ id: 1, v: 2, b: new Blob(['x']) }); t.oncomplete = function () { var g = r.result.transaction('s').objectStore('s').index('i').getAll(2); g.onsuccess = function () { ok(g.result.length === 1); }; }; t.onerror = function () { no(t.error); }; }; }); },
    'WebSocket': function () { return new Promise(function (ok) { var w = new WebSocket('ws://127.0.0.1:8777'); w.onopen = function () { ok(true); w.close(); }; w.onerror = function () { ok(false); }; }); },
    'RTCPeerConnection data channel': function () { return new Promise(function (ok, no) { var a = new RTCPeerConnection(), b = new RTCPeerConnection(), c = a.createDataChannel('x'); a.onicecandidate = function (e) { if (e.candidate) b.addIceCandidate(e.candidate); }; b.onicecandidate = function (e) { if (e.candidate) a.addIceCandidate(e.candidate); }; b.ondatachannel = function (e) { e.channel.binaryType = 'arraybuffer'; e.channel.onmessage = function (m) { ok(new Uint8Array(m.data)[0] === 9); a.close(); b.close(); }; }; c.onopen = function () { c.send(new Uint8Array([9])); }; a.createOffer().then(function (o) { return a.setLocalDescription(o).then(function () { return b.setRemoteDescription(o); }); }).then(function () { return b.createAnswer(); }).then(function (s) { return b.setLocalDescription(s).then(function () { return a.setRemoteDescription(s); }); }).catch(no); }); },
    'dialog.showModal': function () { var d = document.createElement('dialog'); document.body.appendChild(d); d.showModal(); var o = d.open; d.close(); d.remove(); return o; },
    'click() on a submit button submits the form': function () { var f = document.createElement('form'), n = 0; f.innerHTML = '<div><button type="submit">ok</button></div>'; document.body.appendChild(f); f.onsubmit = function (e) { e.preventDefault(); n++; }; f.querySelector('button').click(); f.remove(); return n === 1; },
    'named form controls (form.fieldname)': function () { var f = document.createElement('form'); f.innerHTML = '<input name="room">'; f.room.value = 'a'; return f.querySelector('input').value === 'a'; },
    'window capture listener sees submit': function () { var f = document.createElement('form'), n = 0, h = function (e) { if (e.target === f) n++; }; document.body.appendChild(f); addEventListener('submit', h, true); f.onsubmit = function (e) { e.preventDefault(); }; f.requestSubmit(); removeEventListener('submit', h, true); f.remove(); return n === 1; },
    'FormData reads fields': function () { var f = document.createElement('form'); f.innerHTML = '<input name="a" value="1"><select name="s"><option value="x" selected>x</option></select>'; var d = new FormData(f); return d.get('a') === '1' && d.get('s') === 'x'; },
    'form.requestSubmit': function () { var f = document.createElement('form'), n = 0; document.body.appendChild(f); f.onsubmit = function (e) { e.preventDefault(); n++; }; f.requestSubmit(); f.remove(); return n === 1; },
    'File, DataTransfer, input.files': function () { var t = new DataTransfer(); t.items.add(new File(['abc'], 'a.txt')); var i = document.createElement('input'); i.type = 'file'; i.files = t.files; return i.files[0].size === 3; },
    'Blob.arrayBuffer and slice': function () { return new Blob(['abcdef']).slice(1, 3).arrayBuffer().then(function (a) { return a.byteLength === 2; }); },
    'URL.createObjectURL': function () { return /^(blob|data):/.test(URL.createObjectURL(new Blob(['xyz']))); },
    'CompressionStream': function () { return new Response(new Blob(['aaaa']).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer().then(function (b) { return b.byteLength > 0; }); },
    'DecompressionStream round trip': function () { var text = new Array(200).join('kyanite '); return new Response(new Blob([text]).stream().pipeThrough(new CompressionStream('deflate-raw')).pipeThrough(new DecompressionStream('deflate-raw'))).text().then(function (t) { return t === text; }); },
    'file input forgets its files': function () { var t = new DataTransfer(); t.items.add(new File(['a'], 'a')); var i = document.createElement('input'); i.type = 'file'; i.files = t.files; i.value = ''; return i.files.length === 0; },
    'AbortSignal.timeout': function () { return !!AbortSignal.timeout(10); },
    'serviceWorker': function () { return 'serviceWorker' in navigator; },
    'clipboard.writeText': function () { return navigator.clipboard.writeText('x').then(function () { return true; }); },
    'Argon2id 64 MiB, one room key': function () { return new Promise(function (ok, no) { var t = Date.now(), w = new Worker('/__kdf.js'); w.onmessage = function (e) { var s = ((Date.now() - t) / 1000).toFixed(1) + ' s'; w.terminate(); send({ kind: 'timing', text: s }); ok(!e.data.error && s); }; w.onerror = no; w.postMessage({ id: 1, op: 'setKey', roomId: 'p', payload: { password: 'probe', salt: 'p2p-chat-v1:probe' } }); }); },
    'CSS custom properties': function () { var d = document.createElement('div'); document.body.appendChild(d); d.style.setProperty('--a', '5px'); d.style.width = 'var(--a)'; var w = getComputedStyle(d).width; d.remove(); return w === '5px'; }
  };
  window.addEventListener('load', function () {
    var names = Object.keys(checks);
    (function next(i) {
      if (i === names.length) { window.__probed = true; return send({ kind: 'probe-done' }); }
      var name = names[i], done = false;
      function end(ok, why) { if (done) return; done = true; var note = typeof ok === 'string' ? ok : ''; send({ kind: 'feature', name: name, ok: !!ok, why: note || (why ? String(why && why.message || why).slice(0, 200) : '') }); next(i + 1); }
      setTimeout(function () { end(false, 'no answer in time'); }, /Argon2/.test(name) ? 240000 : 8000);
      try { Promise.resolve(checks[name]()).then(function (v) { end(v); }, function (e) { end(false, e); }); } catch (e) { end(false, e); }
    })(0);
  });
})();
