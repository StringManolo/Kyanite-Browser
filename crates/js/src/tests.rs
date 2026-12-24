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
    js.respond(*id, 200, r#"{"v":"listo"}"#, &[]);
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
