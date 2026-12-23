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
form{display:flex;flex:1;margin:0}
input{flex:1;min-width:0;padding:4px 8px;border:1px solid #73859a;border-radius:5px}
#view{flex:1;display:flex;flex-direction:column;min-height:0;background:#fff}
#row{flex:1;display:flex;min-height:0}
#pages{flex:1;position:relative;min-width:0}
#vbar{width:14px;position:relative;background:#e4e8ee;display:none}
#hbar{height:14px;position:relative;background:#e4e8ee;display:none}
#vthumb{position:absolute;left:2px;width:10px;border-radius:5px;background:#73859a}
#hthumb{position:absolute;top:2px;height:10px;border-radius:5px;background:#73859a}
.page{position:absolute;top:0;left:0;width:100%;height:100%}
</style><body><div id="bar"></div><div id="view"><div id="row"><div id="pages"></div><div id="vbar"><div id="vthumb"></div></div></div><div id="hbar"><div id="hthumb"></div></div></div></body>"#;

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
    let reload = if active.is_some_and(|t| t.loading) { "…" } else { "↻" };
    html += &button(reload, "reload", active.is_some_and(|t| t.url().is_some()));
    let url = active.and_then(|t| t.url()).map(|u| u.as_str()).unwrap_or("");
    html += &format!(
        r#"<form action="/go" method="get"><input type="text" name="q" value="{}" placeholder="Enter an address"></form></div>"#,
        escape(url)
    );
    if let Some(notice) = notice {
        html += &format!(r#"<div class="notice">{}</div>"#, escape(notice));
    }
    html
}
