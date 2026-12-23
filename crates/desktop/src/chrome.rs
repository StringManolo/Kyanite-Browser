//! The toolbar, written as HTML. Its links and form are commands: they reach
//! the app through the navigation provider, never the network.

use kyanite_core::escape;
use kyanite_core::tabs::Tabs;

/// Fake origin of the toolbar document.
pub const BASE: &str = "http://kyanite.invalid/";

pub const SHELL: &str = r#"<!doctype html><meta charset="utf-8"><style>
html,body{margin:0;padding:0;height:100%;overflow:hidden;font-family:sans-serif;font-size:14px}
body{display:flex;flex-direction:column;background:#1b2733}
a{color:#dbe4ee;text-decoration:none}
.tabs{display:flex;gap:2px;padding:4px 4px 0}
.tab{display:flex;flex:0 1 200px;min-width:0;background:#263545;border-radius:6px 6px 0 0}
.tab.on{background:#3b5069}
.tab .name{flex:1;min-width:0;padding:5px 8px;white-space:nowrap;overflow:hidden}
.tab .x,.new{padding:5px 9px}
.tools{display:flex;gap:4px;padding:4px;background:#3b5069;align-items:center}
.btn{padding:4px 10px;background:#263545;border-radius:5px}
.off{color:#73859a}
.notice{padding:4px 8px;background:#2f6b4f;color:#fff}
form{display:flex;flex:1;gap:4px;margin:0}
input{flex:1;min-width:0;padding:4px 8px;border:1px solid #73859a;border-radius:5px}
button{padding:4px 10px}
#pages{flex:1;position:relative;background:#fff;min-height:0}
.page{position:absolute;top:0;left:0;width:100%;height:100%}
</style><body><div id="bar"></div><div id="pages"></div></body>"#;

pub fn toolbar(tabs: &Tabs, notice: Option<&str>) -> String {
    let active = tabs.active();
    let mut html = String::from(r#"<div class="tabs">"#);
    for tab in tabs.iter() {
        let on = if active.is_some_and(|a| a.id == tab.id) { " on" } else { "" };
        html += &format!(
            r#"<div class="tab{on}"><a class="name" href="/tab/{id}">{title}</a><a class="x" href="/close/{id}">×</a></div>"#,
            id = tab.id,
            title = escape(&tab.title),
        );
    }
    html += r#"<a class="new" href="/new">+</a></div><div class="tools">"#;
    let button = |label: &str, action: &str, enabled: bool| {
        if enabled {
            format!(r#"<a class="btn" href="/{action}">{label}</a>"#)
        } else {
            format!(r#"<span class="btn off">{label}</span>"#)
        }
    };
    html += &button("←", "back", active.is_some_and(|t| t.back().is_some()));
    html += &button("→", "forward", active.is_some_and(|t| t.forward().is_some()));
    html += &button("↻", "reload", active.is_some_and(|t| t.url().is_some()));
    let url = active.and_then(|t| t.url()).map(|u| u.as_str()).unwrap_or("");
    let status = if active.is_some_and(|t| t.loading) { "…" } else { "Ir" };
    html += &format!(
        r#"<form action="/go" method="get"><input type="text" name="q" value="{}"><button type="submit">{status}</button></form></div>"#,
        escape(url)
    );
    if let Some(notice) = notice {
        html += &format!(r#"<div class="notice">{}</div>"#, escape(notice));
    }
    html
}
