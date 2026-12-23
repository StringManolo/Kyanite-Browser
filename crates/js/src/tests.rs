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
    js.run("t", "document.getElementById('a').textContent = 'hola';
        const li = document.createElement('li'); li.textContent = 'uno';
        document.querySelector('ul').appendChild(li);
        document.body.classList.add('k'); document.querySelector('li').style.color = 'red';");
    assert_eq!(text(&doc, "#a"), "hola");
    assert_eq!(text(&doc, "body.k ul li[style='color:red']"), "uno");
    js.run("t", "document.querySelector('ul').innerHTML = '<li>dos</li>'");
    assert_eq!(text(&doc, "ul"), "dos");
}

#[test]
fn events_bubble_and_can_be_cancelled() {
    let (doc, js) = page("<div id=d><a id=l href=/x>ir</a></div><p></p>");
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
    js.respond(*id, 200, r#"{"v":"listo"}"#);
    assert_eq!(text(&doc, "p"), "listo");
    assert_eq!(js.take_actions(), [Action::Navigate(Url::parse("http://a.test/dir/next").unwrap())]);
}

#[test]
fn hostile_scripts_are_stopped() {
    let (doc, js) = page("<p>ok</p>");
    js.run("loop", "for (;;) {}");
    js.run("memory", "const a = []; for (;;) a.push('x'.repeat(1 << 20) + a.length)");
    js.run("t", "fetch('http://other.test/').catch(() => document.querySelector('p').textContent = 'negado')");
    js.run("t", "location.href = 'file:///etc/passwd'");
    assert!(js.take_actions().is_empty());
    assert_eq!(text(&doc, "p"), "negado");
}
