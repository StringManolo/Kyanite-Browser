use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use blitz_dom::{BaseDocument, DocumentConfig};
use blitz_html::{HtmlDocument, HtmlProvider};
use url::Url;

use super::*;

fn page(html: &str) -> (Rc<RefCell<BaseDocument>>, Engine) {
    let config = DocumentConfig {
        html_parser_provider: Some(Arc::new(HtmlProvider)),
        ..Default::default()
    };
    let doc = Rc::new(RefCell::new(HtmlDocument::from_markup(html, config).into_inner()));
    let url = Url::parse("http://a.test/dir/p").unwrap();
    let engine = Engine::new(doc.clone(), &url).unwrap();
    (doc, engine)
}

fn text(doc: &Rc<RefCell<BaseDocument>>, selector: &str) -> String {
    let doc = doc.borrow();
    let id = doc.query_selector(selector).unwrap().expect(selector);
    doc.get_node(id).unwrap().text_content()
}

#[test]
fn runs_javascript() {
    assert_eq!(eval_to_string("[1,2,3].map(x => x * 2)").unwrap(), "2,4,6");
}

#[test]
fn scripts_change_the_document() {
    let (doc, js) = page("<p id=a>x</p><ul></ul>");
    js.run("t", "document.getElementById('a').textContent = 'hello';
        const li = document.createElement('li'); li.textContent = 'one';
        document.querySelector('ul').appendChild(li);
        document.body.classList.add('k'); document.querySelector('li').style.color = 'red';");
    assert_eq!(text(&doc, "#a"), "hello");
    assert_eq!(text(&doc, "body.k ul li[style='color:red']"), "one");
    js.run("t", "document.querySelector('ul').innerHTML = '<li>two</li>'");
    assert_eq!(text(&doc, "ul"), "two");
}

#[test]
fn events_bubble_and_can_be_cancelled() {
    let (doc, js) = page("<div id=d><a id=l href=/x>go</a></div><p></p>");
    js.run("t", "document.getElementById('d').addEventListener('click',
        (e) => { document.querySelector('p').textContent = e.target.id; e.preventDefault(); })");
    let chain: Vec<_> = {
        let doc = doc.borrow();
        ["#l", "#d"].iter().map(|s| doc.query_selector(s).unwrap().unwrap()).collect()
    };
    assert!(js.dispatch(&chain, "click", "", true));
    assert_eq!(text(&doc, "p"), "l");
}

#[test]
fn timers_promises_and_requests() {
    let (doc, js) = page("<p></p>");
    js.run("t", "setTimeout(() => fetch('/api').then(r => r.json()).then(j => {
        document.querySelector('p').textContent = j.v; location.href = 'next'; }), 0)");
    std::thread::sleep(js.next_timer().unwrap());
    js.run_timers();
    let actions = js.take_actions();
    let [Action::Fetch { id, url, .. }] = actions.as_slice() else { panic!("{actions:?}") };
    assert_eq!(url.as_str(), "http://a.test/api");
    js.respond(*id, 200, br#"{"v":"listo"}"#, &[]);
    assert_eq!(text(&doc, "p"), "listo");
    assert_eq!(js.take_actions(), [Action::Navigate(Url::parse("http://a.test/dir/next").unwrap())]);
}

#[test]
fn hostile_scripts_are_stopped() {
    let (doc, js) = page("<p>ok</p>");
    js.run("loop", "for (;;) {}");
    js.run("memory", "const a = []; for (;;) a.push('x'.repeat(1 << 20) + a.length)");
    js.run("t", "fetch('http://other.test/', { method: 'DELETE' }).catch(() => document.querySelector('p').textContent = 'denied')");
    js.run("t", "location.href = 'file:///etc/passwd'");
    assert!(js.take_actions().is_empty());
    assert_eq!(text(&doc, "p"), "denied");
}

#[test]
fn web_apis_used_by_real_sites() {
    let (doc, js) = page("<div id=a><b>x</b></div><p></p>");
    js.run("t", "const u = new URL('../q?x=1', location.href);
        document.cookie = 'k=v; path=/';
        const copy = document.getElementById('a').cloneNode(true);
        document.querySelector('p').textContent = [u.href, u.searchParams.get('x'),
            document.cookie, document.body instanceof Element, copy.textContent].join(' ')");
    assert_eq!(text(&doc, "p"), "http://a.test/q?x=1 1 k=v true x");
}

#[test]
fn shims_for_old_style_scripts() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const e = document.createEvent('Event'); e.initEvent('foo', true, true);
        const c = new MessageChannel(); c.port1.onmessage = () => {};
        c.port2.postMessage(1);
        document.querySelector('p').textContent = [e.type, typeof performance.timing.responseStart,
            new Image().tagName.toLowerCase()].join(' ')");
    assert_eq!(text(&doc, "p"), "foo number img");
}

/// Replacing the clicked button used to panic with "invalid SlotMap key".
#[test]
fn replaced_nodes_stay_alive() {
    let (doc, js) = page("<div><button id=b>go</button></div><p></p>");
    js.run("t", "const b = document.getElementById('b');
        b.parentNode.innerHTML = 'new';
        document.querySelector('p').textContent = b.textContent");
    assert_eq!(text(&doc, "p"), "go");
}

/// Another origin is asked without cookies and has to allow it.
#[test]
fn other_origins_are_marked_for_cors() {
    let (_, js) = page("<p></p>");
    js.run("t", "fetch('http://other.test/x'); fetch('/y')");
    let cors: Vec<bool> = js
        .take_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Fetch { cors, .. } => Some(cors),
            _ => None,
        })
        .collect();
    assert_eq!(cors, [true, false]);
}

#[test]
fn modules_import_each_other() {
    let (doc, js) = page("<p></p>");
    js.provide("http://a.test/dir/lib.js", "export const word = 'imported';");
    js.run_module("http://a.test/dir/main.js", "import { word } from './lib.js';
        const lazy = await import('./lib.js');
        document.querySelector('p').textContent = [word, lazy.word, import.meta.url].join(' ')");
    assert_eq!(text(&doc, "p"), "imported imported http://a.test/dir/main.js");
}

#[test]
fn events_capture_before_they_bubble() {
    let (doc, js) = page("<div><button>b</button></div><p></p>");
    js.run("t", "const log = [], d = document.querySelector('div'), b = document.querySelector('button');
        d.addEventListener('click', () => log.push('bubble'));
        d.addEventListener('click', () => log.push('capture'), true);
        b.addEventListener('click', () => log.push('target'));
        b.click();
        document.querySelector('p').textContent = log.join(' ')");
    assert_eq!(text(&doc, "p"), "capture target bubble");
}

/// Hash routers call `addEventListener` bare and follow plain links.
#[test]
fn hash_routers_work() {
    let (doc, js) = page("<a href='#/about'><b>About</b></a><p></p>");
    js.run("t", "addEventListener('hashchange', () => {
            document.querySelector('p').textContent = location.hash; });
        document.querySelector('b').click()");
    assert_eq!(text(&doc, "p"), "#/about");
}

#[test]
fn the_browser_keeps_the_page_history() {
    let (doc, js) = page("<p></p>");
    js.run("t", "onpopstate = (e) => document.querySelector('p').textContent = location.href + ' ' + JSON.stringify(e.state);
        history.pushState({n: 1}, '', '/one'); history.pushState({n: 2}, '', '#two'); history.back()");
    let actions = js.take_actions();
    assert_eq!(actions.len(), 3);
    assert_eq!(actions[2], Action::Go(-1));
    let Action::History { url, key, replace: false } = &actions[0] else { panic!("{actions:?}") };
    js.traverse(url, *key);
    assert_eq!(text(&doc, "p"), format!("{url} {{\"n\":1}}"));
}

#[test]
fn ids_are_global_names() {
    let (doc, js) = page("<p id=out></p>");
    js.run("t", "out.textContent = 'yes'");
    assert_eq!(text(&doc, "p"), "yes");
}

/// Runs `script` and returns what it left in `<p>`.
fn result_of(js: &Engine, doc: &Rc<RefCell<BaseDocument>>, script: &str) -> String {
    js.run("t", &format!(
        "const out = (v) => document.querySelector('p').textContent = String(v);
         (async () => {{ {script} }})().catch((e) => out('failed: ' + e + e.stack));"
    ));
    // Workers run on their own threads: wait for them.
    for i in 0..4000 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        js.run_timers();
        if i >= 20 && !text(doc, "p").is_empty() {
            break;
        }
    }
    text(doc, "p")
}

#[test]
fn import_maps_name_bare_modules() {
    let (doc, js) = page(
        r#"<p></p><script type=importmap>{"imports":{"react":"/lib/react.js","@gh/":"/gh/"},
        "scopes":{"/gh/":{"react":"/gh/react.js"}}}</script>"#,
    );
    js.provide("http://a.test/lib/react.js", "export default 'root'");
    js.provide("http://a.test/gh/react.js", "export default 'scoped'");
    js.provide("http://a.test/gh/x.js", "import r from 'react'; export default 'x:' + r");
    js.run_module(
        "http://a.test/m.js",
        "import r from 'react'; import x from '@gh/x.js'; document.querySelector('p').textContent = r + ' ' + x;",
    );
    assert_eq!(text(&doc, "p"), "root x:scoped");
}

#[test]
fn tree_walkers_and_custom_elements() {
    let (doc, js) = page("<p></p><div id=d><!--c--><b>1</b><i><u>2</u></i></div><x-a name=n></x-a>");
    let out = result_of(&js, &doc, "
        const w = document.createTreeWalker(document.getElementById('d'), NodeFilter.SHOW_ELEMENT,
            { acceptNode: (n) => n.localName === 'i' ? NodeFilter.FILTER_SKIP : NodeFilter.FILTER_ACCEPT });
        const seen = [];
        while (w.nextNode()) seen.push(w.currentNode.localName);
        const log = [];
        class A extends HTMLElement {
            static get observedAttributes() { return ['name']; }
            constructor() { super(); this.made = true; }
            connectedCallback() { log.push('in ' + this.made); this.innerHTML = '<x-b></x-b>'; }
            disconnectedCallback() { log.push('gone'); }
            attributeChangedCallback(n, a, b) { log.push(n + '=' + b); }
        }
        customElements.define('x-a', A);
        const a = document.querySelector('x-a');
        a.setAttribute('name', 'm');
        customElements.define('x-b', class extends HTMLElement { connectedCallback() { log.push('child'); } });
        a.remove();
        const made = new A();
        document.body.appendChild(made);
        out([seen, a instanceof A, a instanceof HTMLElement, made.localName, log].join('|'));
    ");
    assert_eq!(out, "b,u|true|true|x-a|name=n,in true,name=m,child,gone,in true,child");
}

#[test]
fn web_crypto() {
    let (doc, js) = page("<p></p>");
    let out = result_of(&js, &doc, "
        const enc = new TextEncoder(), hex = (b) => Array.from(new Uint8Array(b), (x) => x.toString(16).padStart(2, '0')).join('');
        const s = crypto.subtle;
        const digest = hex(await s.digest('SHA-256', enc.encode('abc'))).slice(0, 8);
        const base = await s.importKey('raw', enc.encode('password'), 'PBKDF2', false, ['deriveKey', 'deriveBits']);
        const bits = hex(await s.deriveBits({ name: 'PBKDF2', salt: enc.encode('salt'), iterations: 1, hash: 'SHA-256' }, base, 64));
        const aes = await s.deriveKey({ name: 'PBKDF2', salt: enc.encode('s'), iterations: 10, hash: 'SHA-256' }, base,
            { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
        const iv = crypto.getRandomValues(new Uint8Array(12));
        const sealed = await s.encrypt({ name: 'AES-GCM', iv }, aes, enc.encode('secret'));
        const opened = new TextDecoder().decode(await s.decrypt({ name: 'AES-GCM', iv }, aes, sealed));
        const hidden = await s.exportKey('raw', aes).then(() => 'out', (e) => e.name);
        const pair = () => s.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, false, ['deriveBits']);
        const a = await pair(), b = await pair();
        const raw = await s.exportKey('raw', b.publicKey);
        const back = await s.importKey('raw', raw, { name: 'ECDH', namedCurve: 'P-256' }, true, []);
        const one = hex(await s.deriveBits({ name: 'ECDH', public: back }, a.privateKey, 256));
        const two = hex(await s.deriveBits({ name: 'ECDH', public: a.publicKey }, b.privateKey, 256));
        const sign = await s.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, ['sign', 'verify']);
        const spec = { name: 'ECDSA', hash: 'SHA-256' };
        const signature = await s.sign(spec, sign.privateKey, enc.encode('m'));
        const jwk = await s.exportKey('jwk', sign.publicKey);
        const spki = await s.exportKey('spki', sign.publicKey);
        const good = await s.verify(spec, await s.importKey('jwk', jwk, spec, true, ['verify']), signature, enc.encode('m'));
        const bad = await s.verify(spec, await s.importKey('spki', spki, spec, true, ['verify']), signature, enc.encode('n'));
        const mac = await s.importKey('raw', enc.encode('k'), { name: 'HMAC', hash: 'SHA-1' }, false, ['sign', 'verify']);
        const tag = await s.sign('HMAC', mac, enc.encode('m'));
        out([digest, bits, opened, hidden, raw.byteLength, one === two, good, bad, tag.byteLength,
             await s.verify('HMAC', mac, tag, enc.encode('m')), crypto.randomUUID().length].join());
    ");
    assert_eq!(out, "ba7816bf,120fb6cffcf8b32c,secret,InvalidAccessError,65,true,true,false,20,true,36");
}

#[test]
fn workers_answer_messages() {
    let (doc, js) = page("<p></p>");
    js.provide(
        "http://a.test/dir/w.js",
        "self.onmessage = async (e) => {
            const d = await crypto.subtle.digest('SHA-1', e.data.bytes);
            setTimeout(() => postMessage({ n: d.byteLength + e.data.n, window: typeof window, map: e.data.map }), 0);
        };",
    );
    let out = result_of(&js, &doc, "
        const w = new Worker('w.js');
        w.onmessage = (e) => out([e.data.n, e.data.window, e.data.map.get('k')].join());
        w.postMessage({ n: 1, bytes: new Uint8Array([1]), map: new Map([['k', 'v']]) });
    ");
    assert_eq!(out, "21,undefined,v");
}

#[test]
fn storage_and_indexed_db_are_kept() {
    let kept = Storage::default();
    let (doc, js) = page("<p></p>");
    js.set_storage(kept.clone());
    let out = result_of(&js, &doc, "
        localStorage.setItem('a', '1'); localStorage.b = 2; sessionStorage.s = 'x';
        const open = indexedDB.open('db', 1);
        open.onupgradeneeded = () => open.result.createObjectStore('m', { keyPath: 'key' }).createIndex('room', 'room');
        open.onsuccess = () => {
            const tx = open.result.transaction('m', 'readwrite');
            tx.objectStore('m').put({ key: '2', room: 'r', at: new Date(0) });
            tx.objectStore('m').put({ key: '1', room: 'r' });
            tx.oncomplete = () => out(Object.keys(localStorage) + ' ' + localStorage.length);
        };
    ");
    assert_eq!(out, "a,b 2");
    assert_eq!(kept.local.borrow()["b"], "2");
    assert_eq!(kept.session.borrow()["s"], "x");
    // Another page of the site finds it all.
    let (doc, js) = page("<p></p>");
    js.set_storage(kept);
    let out = result_of(&js, &doc, "
        const open = indexedDB.open('db', 1);
        open.onsuccess = () => {
            const all = open.result.transaction('m').objectStore('m').index('room').getAll('r');
            all.onsuccess = () => out([localStorage.a, localStorage.getItem('nope'), all.result.map((x) => x.key),
                                       all.result[1].at.getTime()].join(';'));
        };
    ");
    assert_eq!(out, "1;;1,2;0");
}

#[test]
fn web_assembly_imports_memory_and_growth() {
    let (doc, js) = page("<p></p>");
    let out = result_of(&js, &doc, "
        const code = new Uint8Array([0,97,115,109,1,0,0,0,1,6,1,96,1,127,1,127,2,9,1,3,101,110,118,1,102,0,0,3,2,1,0,5,3,1,0,1,7,16,2,6,109,101,109,111,114,121,2,0,3,114,117,110,0,1,10,23,1,21,0,65,0,32,0,16,0,54,2,0,65,1,64,0,26,65,0,40,2,0,11]);
        let memory;
        const { instance } = await WebAssembly.instantiate(code, { env: { f: (x) => {
            // The import sees the memory, may grow it and call back in.
            new Uint8Array(memory.buffer)[100] = 7;
            memory.grow(1);
            return x < 10 ? instance.exports.run(x * 10) + 1 : x * 2;
        } } });
        memory = instance.exports.memory;
        const before = memory.buffer;
        const value = instance.exports.run(3);
        const after = new Uint8Array(memory.buffer);
        let kept = 'detached';
        try { memory.buffer.transfer(); kept = 'moved'; } catch {}
        out([value, before.byteLength, after.length, after[100], kept, WebAssembly.validate(new Uint8Array(4))].join());
    ");
    // Two calls, each growing twice: once from the import, once inside.
    assert_eq!(out, "61,0,327680,7,detached,false");
}

#[test]
fn web_sockets_report_to_scripts() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const s = new WebSocket('ws://b.test/x', 'chat'); s.binaryType = 'arraybuffer';
        const seen = [];
        s.onopen = () => { seen.push(s.protocol); s.send('hi'); s.send(new Uint8Array([1, 2, 3])); };
        s.onmessage = (e) => seen.push(typeof e.data === 'string' ? e.data : new Uint8Array(e.data).join('.'));
        s.onclose = (e) => { seen.push(e.code, s.readyState); document.querySelector('p').textContent = seen.join(); };");
    let url = Url::parse("ws://b.test/x").unwrap();
    assert_eq!(js.take_actions(), [Action::Socket { id: 1, command: SocketCommand::Open { url, protocols: vec!["chat".into()] } }]);
    js.socket(1, SocketEvent::Open { protocol: "chat".into() });
    assert_eq!(js.take_actions(), [
        Action::Socket { id: 1, command: SocketCommand::Text("hi".into()) },
        Action::Socket { id: 1, command: SocketCommand::Binary(vec![1, 2, 3]) },
    ]);
    js.socket(1, SocketEvent::Text("yo".into()));
    js.socket(1, SocketEvent::Binary(vec![4, 5]));
    js.socket(1, SocketEvent::Closed { code: 1000, reason: String::new() });
    assert_eq!(text(&doc, "p"), "chat,yo,4.5,1000,3");
}

#[test]
fn forms_dialogs_and_selects() {
    let (doc, js) = page("<p></p><dialog><form><input name=room><select name=level></select></form></dialog>");
    let out = result_of(&js, &doc, "
        const d = document.querySelector('dialog'), f = d.querySelector('form');
        f.room.value = 'x';
        f.elements.level.add(new Option('A', 'a'));
        f.level.add(new Option('B', 'b', true, true));
        d.onclose = () => out([f.room.value, f.level.value, d.open, d.returnValue].join());
        d.showModal();
        d.close('done');
    ");
    assert_eq!(out, "x,b,false,done");
}

#[test]
fn selects_show_their_choice_and_open_a_list() {
    let (doc, js) = page("<p></p><select><option value=a>Ay</option><option value=b>Bee</option></select>");
    let out = result_of(&js, &doc, "
        const s = document.querySelector('select');
        s.onchange = () => setTimeout(() => out([s.value, s.getAttribute('data-kyanite-value'),
            document.querySelectorAll('kyanite-options').length].join()), 0);
        setTimeout(() => { s.click(); document.querySelectorAll('kyanite-options p')[1].click(); }, 0);
    ");
    assert_eq!(out, "b,Bee,0");
}

/// Each case comes from an error in the log of a normal browsing session.
#[test]
fn classic_scripts_are_not_strict() {
    let (doc, js) = page("<p></p>");
    js.run("t", "portalSearchDomain = 'w'; (RLQ = window.RLQ || []).push(1)");
    js.run("t", "document.body.nodeName = 'x';
        document.querySelector('p').textContent = [portalSearchDomain, RLQ.length].join(' ')");
    assert_eq!(text(&doc, "p"), "w 1");
}

#[test]
fn other_documents_and_frames() {
    let (doc, js) = page("<iframe id=f></iframe><form name=login><input name=cookielength value=60></form><p></p>");
    js.run("t", "const other = document.implementation.createHTMLDocument('');
        other.body.innerHTML = '<form></form><form></form>';
        const frame = document.getElementById('f');
        const parsed = new DOMParser().parseFromString('<html><head><title>T</title></head><body><b>x</b></body></html>', 'text/html');
        document.querySelector('p').textContent = [other.body.childNodes.length,
            frame.contentDocument.createElement('canvas').tagName, typeof frame.contentWindow.navigator,
            document.forms.login.cookielength.value, document.login.cookielength.value,
            parsed.title, parsed.body.textContent, document.implementation.hasFeature('a', '1')].join(' ')");
    assert_eq!(text(&doc, "p"), "2 CANVAS object 60 60 T x true");
}

#[test]
fn intl_in_english_and_spanish() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const d = new Date(Date.UTC(2026, 11, 25));
        const long = { year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' };
        document.querySelector('p').textContent = [
            Intl.NumberFormat.supportedLocalesOf(['es', 'xx']).join(),
            new Intl.NumberFormat('es-ES').format(12345.5), (1234567).toLocaleString('en-US'),
            new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(-2),
            d.toLocaleDateString('es-ES', long), new Intl.DateTimeFormat('en-US', long).format(d),
            new Intl.PluralRules('en').select(1), new Intl.RelativeTimeFormat('es').format(-2, 'day')].join('|')");
    assert_eq!(
        text(&doc, "p"),
        "es|12.345,5|1,234,567|-$2.00|25 de diciembre de 2026|December 25, 2026|one|hace 2 días"
    );
}

#[test]
fn streams_and_missing_devices() {
    let (doc, js) = page("<canvas></canvas><p></p>");
    js.run("t", "const out = [];
        const bytes = new TextEncoder().encode('añ');
        const source = new ReadableStream({ start(c) { c.enqueue(bytes.slice(0, 2)); c.enqueue(bytes.slice(2)); c.close(); } });
        const ctx = document.querySelector('canvas').getContext('2d');
        ctx.fillRect(0, 0, 1, 1);
        (async () => {
          out.push(await new Response(source.pipeThrough(new TextDecoderStream())).text());
          out.push(await new Response(new Response('hi').body).text());
          await navigator.mediaDevices.getUserMedia({}).catch((e) => out.push(e.name));
          out.push(document.createElement('canvas').getContext('webgl'), String(ctx.measureText('ab').width));
          document.querySelector('p').textContent = out.join(' ');
        })();");
    assert_eq!(text(&doc, "p"), "añ hi NotFoundError  12");
}

#[test]
fn comments_templates_and_empty_elements_survive() {
    let (doc, js) = page("<p></p><section><!--$--><div></div><br><template><i>x</i></template></section>");
    let out = result_of(
        &js,
        &doc,
        "
        const s = document.querySelector('section');
        const t = s.querySelector('template');
        const copy = t.cloneNode(true);
        copy.content.firstChild.textContent = 'y';
        out([s.firstChild.data, s.innerHTML, t.content.nodeType, document.importNode(t.content, true).nodeType]);
    ",
    );
    assert_eq!(out, "$,<!--$--><div></div><br><template><i>x</i></template>,11,11");
}

#[test]
fn inserting_a_node_before_itself_leaves_it_there() {
    let (doc, js) = page("<p></p><ul><li>a</li><li>b</li></ul>");
    let out = result_of(
        &js,
        &doc,
        "
        const u = document.querySelector('ul');
        u.prepend(u.firstChild);
        u.insertBefore(u.lastChild, u.lastChild);
        out(u.textContent);
    ",
    );
    assert_eq!(out, "ab");
}

#[test]
fn mutation_observers_report_changes() {
    let (doc, js) = page("<p></p><div></div>");
    let out = result_of(
        &js,
        &doc,
        "
        const d = document.querySelector('div');
        new MutationObserver((records) => out(records.map((r) => r.type + r.addedNodes.length)))
            .observe(d, { childList: true, attributes: true, subtree: true });
        const b = d.appendChild(document.createElement('b'));
        b.setAttribute('x', '1');
    ",
    );
    assert_eq!(out, "childList1,attributes0");
}

#[test]
fn dialogs_answer_scripts() {
    let (doc, js) = page("<p></p>");
    js.set_dialogs(Rc::new(|kind, _, value| (kind != crate::DialogKind::Confirm).then(|| value.to_owned())));
    let out = result_of(&js, &doc, "out([confirm('?'), prompt('?', 'ana'), alert('!')])");
    assert_eq!(out, "false,ana,");
}

#[test]
fn aes_gcm_takes_a_16_byte_iv() {
    let (doc, js) = page("<p></p>");
    // The expected bytes come from OpenSSL: trystero encrypts its signalling like this.
    let out = result_of(&js, &doc, "
        const s = crypto.subtle, range = (n) => Uint8Array.from({ length: n }, (_, i) => i);
        const key = await s.importKey('raw', range(32), 'AES-GCM', false, ['encrypt', 'decrypt']);
        const algorithm = { name: 'AES-GCM', iv: range(16) };
        const sealed = await s.encrypt(algorithm, key, new TextEncoder().encode('kyanite'));
        const hex = Array.from(new Uint8Array(sealed), (x) => x.toString(16).padStart(2, '0')).join('');
        out(hex + ' ' + new TextDecoder().decode(await s.decrypt(algorithm, key, sealed)));
    ");
    assert_eq!(out, "0c15c11850902fce8ec59464ead74c2e0a6c340430ecbd kyanite");
}

#[test]
fn events_of_fields_reach_the_window() {
    let (doc, js) = page("<p></p><dialog id=d><form id=f><input name=room></form></dialog>");
    let out = result_of(&js, &doc, "
        const seen = [];
        addEventListener('input', (e) => seen.push('win ' + e.target.name));
        document.addEventListener('input', () => seen.push('doc'));
        document.getElementById('d').showModal();
        const field = document.querySelector('#f [name=room]');
        field.focus();
        field.value = 'x';
        field.dispatchEvent(new Event('input', { bubbles: true }));
        const path = []; for (let n = field; n; n = n.parentNode) path.push(n.nodeName);
        out(seen.join(', ') + ' | ' + path.join(' ') + ' | ' + field.name);
    ");
    assert_eq!(out, "doc, win room | INPUT FORM DIALOG BODY HTML #document | room");
}

#[test]
fn modules_that_import_an_awaiting_one_can_be_imported_again() {
    let (doc, js) = page("<p></p>");
    js.provide("http://a.test/dir/slow.js", "if (globalThis.never) await 0; export const s = 's'");
    js.provide("http://a.test/dir/mid.js", "import { s } from './slow.js'; export const m = 'm' + s");
    js.run_module("http://a.test/dir/app.js", "import { m } from './mid.js'; globalThis.first = m");
    js.run_module("http://a.test/dir/late.js", "import { m } from './mid.js'; globalThis.second = m");
    let out = result_of(&js, &doc, "
        await new Promise((r) => setTimeout(r, 10)); out([globalThis.first, globalThis.second].join(' ')); const again = await import('./mid.js');
        out([globalThis.first, globalThis.second, again.m].join(' '));
    ");
    assert_eq!(out, "ms ms ms");
}

#[test]
fn removed_elements_take_no_styles_and_window_is_an_event_target() {
    let (doc, js) = page("<p></p>");
    let out = result_of(&js, &doc, "
        for (let i = 0; i < 3; i++) {
            const s = document.createElement('style');
            s.textContent = 'p{color:red}';
            document.head.appendChild(s);
            s.textContent = 'p{color:blue}';
            s.remove();
        }
        const sheet = new CSSStyleSheet();
        sheet.replaceSync('a{}');
        out([window instanceof EventTarget, window instanceof Window, typeof new Range().setStart]);
    ");
    assert_eq!(out, "true,true,function");
}

#[test]
fn what_shadow_dom_polyfills_rely_on() {
    let (doc, js) = page("<p></p>");
    let out = result_of(&js, &doc, "
        const parent = Object.getOwnPropertyDescriptor(Node.prototype, 'parentNode').get;
        const event = new Event('x', { bubbles: true, composed: true, target: 1 });
        out([
            document instanceof Node,
            parent.call(document.documentElement) === document,
            parent.call(document),
            !!Object.getOwnPropertyDescriptor(Event.prototype, 'target').get,
            event.target,
            event.composed,
            typeof CustomElementRegistry.prototype.define,
        ]);
    ");
    assert_eq!(out, "true,true,,true,,true,function");
}

#[test]
fn fetch_moves_bytes_both_ways() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const show = (t) => document.querySelector('p').textContent += t + ';';
        const form = new FormData();
        form.append('f', new Blob([new Uint8Array([0, 255, 128])], { type: 'a/b' }), 'x.bin');
        fetch('/up', { method: 'POST', body: new Uint8Array([9, 0, 255, 8]).subarray(1, 3) })
            .then(async (r) => show(new Uint8Array(await r.arrayBuffer()).join() + ' ' + (await r.blob()).size));
        fetch('/form', { method: 'POST', body: form });
        const x = new XMLHttpRequest();
        x.open('GET', '/x');
        x.responseType = 'arraybuffer';
        x.onload = () => show(new Uint8Array(x.response).join());
        x.send();
        const d = new TextDecoder();
        show(d.decode(new Uint8Array([0x61, 0xc3]), { stream: true }) + d.decode(new Uint8Array([0xb1])));
        show(new TextDecoder('latin1').decode(new Uint8Array([0xf1])));");
    let actions = js.take_actions();
    let [Action::Fetch { id: up, body, .. }, Action::Fetch { body: form, headers, .. }, Action::Fetch { id: xhr, .. }] =
        actions.as_slice()
    else {
        panic!("{actions:?}")
    };
    assert_eq!(body, &[0, 255]);
    assert!(headers.iter().any(|(n, v)| n == "content-type" && v.starts_with("multipart/form-data; boundary=")));
    assert!(form.windows(3).any(|w| w == [0, 255, 128]));
    assert!(String::from_utf8_lossy(form).contains("name=\"f\"; filename=\"x.bin\"\r\nContent-Type: a/b\r\n"));
    js.respond(*up, 200, &[1, 200, 0], &[]);
    js.respond(*xhr, 200, &[255, 0, 7], &[]);
    assert_eq!(text(&doc, "p"), "añ;ñ;1,200,0 3;255,0,7;");
}

#[test]
fn content_security_policy_stops_text_becoming_code() {
    let (doc, js) = page("<p></p><button onclick=\"window.handled = true\">b</button>");
    let mut csp = Csp::new(&Url::parse("http://a.test/dir/page").unwrap());
    csp.add("default-src 'self'; script-src 'nonce-n'");
    js.set_policy(std::sync::Arc::new(csp));
    js.run("t", "const out = [];
        for (const attempt of [() => eval('1'), () => Function('return 1')(), () => (function () {}).constructor('1')])
          try { attempt(); out.push('ran'); } catch (e) { out.push(e.name); }
        out.push(String((() => {}) instanceof Function));
        const made = (nonce, text) => { const s = document.createElement('script'); if (nonce) s.nonce = nonce;
          s.textContent = text; document.body.appendChild(s); };
        made('n', 'out.push(\"nonce\")');
        made(null, 'out.push(\"bare\")');
        setTimeout('out.push(\"timer\")', 0);
        document.querySelector('button').click();
        out.push(String(window.handled));
        try { new Worker('/w.js'); out.push('worker'); } catch (e) { out.push(e.name); }
        ");
    // Added scripts run after the one that added them.
    js.run("t2", "document.querySelector('p').textContent = out.join(' ');");
    assert_eq!(text(&doc, "p"), "EvalError EvalError EvalError true undefined SecurityError nonce");
}

#[test]
fn tables_are_built_by_script() {
    let (doc, js) = page("<p></p>");
    let out = result_of(&js, &doc, "
        const t = document.createElement('table');
        const row = t.insertRow(-1);
        row.insertCell(-1).textContent = 'b';
        row.insertCell(0).textContent = 'a';
        t.insertRow(0).insertCell().textContent = 'z';
        out([t.outerHTML, row.rowIndex, row.cells.length, t.rows.length]);
    ");
    assert_eq!(out, "<table><tbody><tr><td>z</td></tr><tr><td>a</td><td>b</td></tr></tbody></table>,1,2,2");
}

#[test]
fn polyfills_may_redefine_one_tree_method_with_another() {
    let (doc, js) = page("<p></p><div><b></b><i></i></div>");
    let out = result_of(&js, &doc, "
        const removeChild = Node.prototype.removeChild;
        const parent = Object.getOwnPropertyDescriptor(Node.prototype, 'parentNode').get;
        Element.prototype.remove = function () { const p = parent.call(this); p && removeChild.call(p, this); };
        const d = document.querySelector('div');
        d.removeChild(d.firstChild);
        d.firstChild.remove();
        const root = d.attachShadow({ mode: 'open' });
        root.innerHTML = '<slot></slot>';
        out([d.children.length, d.shadowRoot === root, root.host === d, root.querySelector('slot').localName]);
    ");
    assert_eq!(out, "0,true,true,slot");
}

#[test]
fn templates_and_custom_element_members() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const t = document.createElement('template'); t.innerHTML = '<b>x</b><i>y</i>';
        class A extends HTMLElement {} A.prototype.async = function () { return 'method'; };
        customElements.define('x-a', A);
        const a = document.createElement('x-a'); a.setAttribute('k', 'v');
        const s = document.createElement('script'); s.async = true;
        document.querySelector('p').textContent = [t.content.childNodes.length, t.childNodes.length,
            typeof a.async === 'function' && a.async(), a.attributes.getNamedItem('k').value,
            s.hasAttribute('async')].join()");
    assert_eq!(text(&doc, "p"), "2,0,method,v,true");
}

#[test]
fn resize_observers_hear_about_sizes() {
    let (doc, js) = page("<div style='width:100px;height:20px'></div><p></p>");
    doc.borrow_mut().resolve_frame(Default::default());
    js.run("t", "new ResizeObserver((e) => document.querySelector('p').textContent = e[0].contentRect.width)
        .observe(document.querySelector('div'))");
    std::thread::sleep(js.next_timer().unwrap());
    js.run_timers();
    assert_eq!(text(&doc, "p"), "100");
}

#[test]
fn document_all_is_not_plain_undefined() {
    let (doc, js) = page("<p></p>");
    js.run("t", "let nothing; document.querySelector('p').textContent =
        [typeof document.all, document.all == undefined, nothing === document.all, !!document.all].join()");
    assert_eq!(text(&doc, "p"), "undefined,true,false,false");
}

#[test]
fn scripts_hear_of_scrolling() {
    let (doc, js) = page("<p></p>");
    js.run("t", "addEventListener('scroll', () => document.querySelector('p').textContent =
        [scrollY, document.documentElement.scrollTop].join())");
    js.scrolled(0.0, 40.0);
    assert_eq!(text(&doc, "p"), "40,40");
}

#[test]
fn intersection_entries_are_complete() {
    let (doc, js) = page("<div></div><p></p>");
    js.run("t", "new IntersectionObserver((e) => document.querySelector('p').textContent =
        ['intersectionRatio' in IntersectionObserverEntry.prototype, typeof e[0].intersectionRect.height].join())
        .observe(document.querySelector('div'))");
    std::thread::sleep(js.next_timer().unwrap());
    js.run_timers();
    assert_eq!(text(&doc, "p"), "true,number");
}

#[test]
fn custom_elements_are_upgraded_before_they_are_attached() {
    let (doc, js) = page("<template><x-a></x-a></template><p></p>");
    js.run("t", "customElements.define('x-a', class extends HTMLElement { constructor() { super(); this.up = 1; } });
        const t = document.querySelector('template').content;
        const box = document.createElement('div'); box.innerHTML = '<x-a></x-a>';
        document.querySelector('p').textContent = [document.importNode(t, true).firstChild.up,
            box.firstChild.up, t.firstChild.cloneNode(true).up === undefined].join()");
    assert_eq!(text(&doc, "p"), "1,1,true");
}

#[test]
fn computed_style_comes_from_the_style_sheets() {
    let (doc, js) = page("<style>div { display: flex; line-height: 20px; --gap: 4px; width: 50px }</style><div></div><p></p>");
    js.run("t", "const s = getComputedStyle(document.querySelector('div'));
        document.querySelector('p').textContent =
            [s.display, s.lineHeight, s.getPropertyValue('--gap').trim(), s.width, s.getPropertyValue('line-height')].join()");
    assert_eq!(text(&doc, "p"), "flex,20px,4px,50px,20px");
}

#[test]
fn scripts_added_while_running_are_not_strict() {
    let (doc, js) = page("<p></p>");
    js.run("t", "const s = document.createElement('script');
        s.textContent = \"(function () { var w = this; undeclared = typeof w; })(); document.querySelector('p').textContent = undeclared\";
        document.body.appendChild(s)");
    assert_eq!(text(&doc, "p"), "object");
}

#[test]
fn media_source_takes_what_it_can_play() {
    let (doc, js) = page("<video></video><p></p>");
    js.run("t", "const source = new MediaSource(); const v = document.querySelector('video');
        v.src = URL.createObjectURL(source);
        document.querySelector('p').textContent = [v.getAttribute('src').startsWith('blob:'), source.readyState,
            MediaSource.isTypeSupported('video/mp4; codecs=\"avc1.4d401e\"'),
            MediaSource.isTypeSupported('video/webm; codecs=\"vp9\"'),
            v.canPlayType('video/mp4; codecs=\"avc1.4d401e\"; width=1920') === ''].join()");
    assert_eq!(text(&doc, "p"), "true,closed,true,false,true");
}

#[test]
fn positions_read_after_a_change_are_the_new_ones() {
    let (doc, js) = page("<div style='position:fixed;left:10px;top:30px;width:5px;height:5px'></div><p></p>");
    doc.borrow_mut().resolve_frame(Default::default());
    js.run("t", "const d = document.querySelector('div'); d.getBoundingClientRect();
        d.style.top = '0px'; const a = d.getBoundingClientRect().top;
        d.style.width = '50px'; const b = d.offsetWidth; const c = getComputedStyle(d).width;
        document.querySelector('p').textContent = [a, b, c].join()");
    assert_eq!(text(&doc, "p"), "0,50,50px");
}

#[test]
fn a_job_that_throws_does_not_hold_back_the_next() {
    let (doc, js) = page("<p></p>");
    js.run("t", "queueMicrotask(() => { throw new Error('one') });
        Promise.resolve().then(() => document.querySelector('p').textContent = 'ran')");
    assert_eq!(text(&doc, "p"), "ran");
}

#[test]
fn an_overrunning_job_does_not_take_the_queued_ones_with_it() {
    let (doc, js) = page("<p></p>");
    js.run("t", "Promise.resolve().then(() => { for (;;) {} });
        Promise.resolve().then(() => document.querySelector('p').textContent += 'a');
        Promise.resolve().then(() => document.querySelector('p').textContent += 'b')");
    js.run("t", "");
    assert_eq!(text(&doc, "p"), "ab");
}

#[test]
fn scripts_hear_of_a_new_window_size() {
    let (doc, js) = page("<p></p>");
    js.run("t", "addEventListener('resize', () => document.querySelector('p').textContent = 'resized')");
    js.resized();
    assert_eq!(text(&doc, "p"), "resized");
}

#[test]
#[ignore = "a timing, run by hand"]
fn dom_timing() {
    let (_doc, js) = page("<p>x</p>");
    for (name, code) in [
        ("create", "for(let i=0;i<2000;i++)document.createElement('div')"),
        ("create+text", "for(let i=0;i<2000;i++)document.createElement('div').textContent=i"),
        ("body getter", "for(let i=0;i<2000;i++)document.body"),
        ("append detached", "const p=document.createElement('div');for(let i=0;i<2000;i++)p.appendChild(document.createElement('div'))"),
        ("append body", "for(let i=0;i<2000;i++)document.body.appendChild(document.createElement('div'))"),
        ("append body again", "for(let i=0;i<2000;i++)document.body.appendChild(document.createElement('div'))"),
        ("matches 2000", "document.body.innerHTML='<p class=a><span>x</span></p>'.repeat(2000);for(const p of document.querySelectorAll('p'))p.matches('.a')"),
        ("document.body x2000", "for(let i=0;i<2000;i++)document.body"),
        ("querySelector first x2000", "for(let i=0;i<2000;i++)document.querySelector('.a')"),
        ("query 2000 x10", "document.body.innerHTML='<p class=a><span>x</span></p>'.repeat(2000);for(let i=0;i<10;i++)document.querySelectorAll('.a > span').length"),
    ] {
        let start = std::time::Instant::now();
        js.run("t", code);
        eprintln!("TIME {name}: {:?}", start.elapsed());
    }
}

#[test]
fn xpath_finds_nodes() {
    let (doc, js) = page("<div id=d><p class=a>one</p><p>two</p></div><b></b>");
    js.run("t", "const r = document.evaluate('//div[@id=\\'d\\']/p', document, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE);
        const first = document.evaluate('string(//p[contains(@class, \\'a\\')])', document, null, 2).stringValue;
        document.querySelector('b').textContent = r.snapshotLength + first + r.snapshotItem(1).textContent;");
    assert_eq!(text(&doc, "b"), "2onetwo");
}

#[test]
fn selectors_match_one_element_attached_or_not() {
    let (doc, js) = page("<div class=a><p id=p><i></i></p></div><b></b>");
    js.run("t", "const p = document.getElementById('p');
        const loose = document.createElement('div'); loose.innerHTML = '<span class=s><em></em></span>';
        const em = loose.querySelector('em');
        document.querySelector('b').textContent = [p.matches('.a > p'), p.matches('div'), em.matches('.s > em'),
          em.closest('div') === loose, p.querySelector('i').parentNode === p, loose.parentNode,
          document.documentElement.parentNode === document, document.querySelector('nope'), p.matches(':scope')].join();");
    assert_eq!(text(&doc, "b"), "true,false,true,true,true,,true,,true");
}
