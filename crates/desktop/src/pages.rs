//! The browser's own pages (`kyanite://settings` and its sections). Their links
//! and forms are commands to the app; web pages cannot reach them.

use kyanite_core::config::{APIS, Config, DEFAULTS};
use kyanite_core::data::{Downloads, History, local_time};
use kyanite_core::passwords::{Passwords, State};
use kyanite_core::cookies::Entry as Cookie;
use kyanite_core::escape;
use url::Url;
use url::form_urlencoded::byte_serialize;

use crate::i18n::Lang;

/// What the pages show.
pub struct Data<'a> {
    pub config: &'a Config,
    pub history: &'a History,
    pub downloads: &'a Downloads,
    pub passwords: &'a Passwords,
    pub cookies: Vec<Cookie>,
    /// Index of the saved password to show in clear.
    pub reveal: Option<usize>,
    /// Show the dialog of the extensions page.
    pub dialog: bool,
}

const LONG: usize = 300;

fn encode(text: &str) -> String {
    byte_serialize(text.as_bytes()).collect()
}

/// A link that runs a command.
fn act(command: &str, args: &[(&str, &str)]) -> String {
    let query: Vec<String> = args.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect();
    format!("/do/{command}?{}", query.join("&"))
}

fn button(label: &str, command: &str, args: &[(&str, &str)]) -> String {
    format!(r#"<a class="b" href="{}">{}</a>"#, escape(&act(command, args)), escape(label))
}

fn row(name: &str, control: &str) -> String {
    format!(r#"<div class="row"><div class="name">{name}</div><div class="control">{control}</div></div>"#)
}

/// One button per choice, the current one marked.
fn choice(config: &Config, key: &str, choices: &[(&str, &str)]) -> String {
    let now = config.get(key);
    choices
        .iter()
        .map(|(value, label)| {
            let on = if *value == now { " on" } else { "" };
            let href = act("set", &[("key", key), ("value", value)]);
            format!(r#"<a class="b{on}" href="{}">{}</a>"#, escape(&href), escape(label))
        })
        .collect()
}

fn switch(lang: Lang, config: &Config, key: &str) -> String {
    choice(config, key, &[("true", lang.t("On", "Sí")), ("false", lang.t("Off", "No"))])
}

/// A text box that sets one key.
fn field(lang: Lang, config: &Config, key: &str, hint: &str) -> String {
    format!(
        r#"<form action="/do/set"><input type="hidden" name="key" value="{key}"><input type="text" name="value" value="{}" placeholder="{}"><input type="submit" value="{}"></form>"#,
        escape(config.get(key)),
        escape(hint),
        lang.t("Save", "Guardar"),
    )
}

fn section(url: &Url) -> &str {
    match url.host_str() {
        Some("settings") => url.path().trim_start_matches('/'),
        Some(other) => other,
        None => "",
    }
}

pub fn title(lang: Lang, url: &Url) -> &'static str {
    let (english, spanish) = match section(url) {
        "history" => ("History", "Historial"),
        "downloads" => ("Downloads", "Descargas"),
        "privacy" => ("Cookies and sites", "Cookies y sitios"),
        "passwords" => ("Passwords", "Contraseñas"),
        "search" => ("Search engines", "Buscadores"),
        "extensions" => ("Extensions", "Extensiones"),
        "developer" => ("Developer", "Desarrollador"),
        "config" => ("about:config", "about:config"),
        _ => ("Settings", "Ajustes"),
    };
    if lang.tag() == "es-ES" { spanish } else { english }
}

const SECTIONS: &[&str] =
    &["", "search", "history", "downloads", "privacy", "passwords", "extensions", "developer", "config"];

fn menu(lang: Lang, current: &str) -> String {
    let mut html = String::from("<nav>");
    for name in SECTIONS {
        let url = if name.is_empty() { "kyanite://settings".into() } else { format!("kyanite://settings/{name}") };
        let Ok(parsed) = Url::parse(&url) else { continue };
        let on = if *name == current { " class=\"on\"" } else { "" };
        html += &format!(r#"<a{on} href="{}">{}</a>"#, escape(&act("open", &[("u", &url)])), title(lang, &parsed));
    }
    html + "</nav>"
}

pub fn render(url: &Url, data: &Data<'_>) -> String {
    let lang = Lang::new(data.config.get("ui.language"));
    let current = section(url);
    let body = match current {
        "history" => history(lang, data),
        "downloads" => downloads(lang, data),
        "privacy" => privacy(lang, data),
        "passwords" => passwords(lang, data),
        "search" => search(lang, data),
        "extensions" => extensions(lang, data),
        "developer" => developer(lang, data),
        "config" => config(lang, data),
        _ => general(lang, data),
    };
    let colors = if data.config.get("ui.theme") == "light" {
        "body{background:#f4f6f9;color:#1b2733}nav{background:#e4e8ee}nav a{color:#1b2733}\
         .row,.item,.box{background:#fff;border-color:#d5dbe3}.b,input[type=submit]{background:#e4e8ee;color:#1b2733}\
         input[type=text],input[type=password]{background:#fff;color:#1b2733}a.link{color:#1168cc}"
    } else {
        "body{background:#17212b;color:#dbe4ee}nav{background:#1f2c39}nav a{color:#dbe4ee}\
         .row,.item,.box{background:#1f2c39;border-color:#31445a}.b,input[type=submit]{background:#31445a;color:#dbe4ee}\
         input[type=text],input[type=password]{background:#17212b;color:#dbe4ee}a.link{color:#7db8ff}"
    };
    format!(
        r#"<!doctype html><meta charset="utf-8"><title>{heading}</title><style>
body{{margin:0;font-family:sans-serif;font-size:14px}}
nav{{display:flex;flex-wrap:wrap;gap:4px;padding:8px 12px}}
nav a{{padding:5px 10px;border-radius:5px;text-decoration:none}}
main{{max-width:760px;margin:0 auto;padding:0 14px 40px}}
h1{{font-size:22px}}h2{{font-size:16px;margin-top:22px}}
.row{{display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:10px 12px;margin-bottom:6px;border:1px solid;border-radius:8px}}
.name{{flex:1;min-width:190px}}
.control{{display:flex;flex-wrap:wrap;gap:4px;align-items:center}}
.item{{padding:8px 12px;margin-bottom:4px;border:1px solid;border-radius:8px;overflow:hidden}}
.small{{font-size:12px;opacity:.7}}
.b,input[type=submit]{{display:inline-block;padding:4px 10px;border:none;border-radius:5px;text-decoration:none;font-size:13px}}
.b.on{{background:#3969ef;color:#fff}}
nav a.on{{background:#3969ef;color:#fff}}
form{{display:flex;flex-wrap:wrap;gap:4px;margin:0;align-items:center}}
input[type=text],input[type=password]{{padding:4px 8px;border:1px solid #73859a;border-radius:5px;min-width:180px}}
.box{{border:2px solid;border-radius:10px;padding:16px;margin:16px auto;max-width:420px;text-align:center}}
{colors}
</style><body>{menu}<main><h1>{heading}</h1>{body}</main></body>"#,
        heading = title(lang, url),
        menu = menu(lang, current),
    )
}

fn general(lang: Lang, data: &Data<'_>) -> String {
    let c = data.config;
    let themes = [("dark", lang.t("Dark", "Oscuro")), ("light", lang.t("Light", "Claro"))];
    let sizes = [("12", "12"), ("14", "14"), ("16", "16"), ("18", "18"), ("20", "20"), ("24", "24")];
    [
        row(lang.t("Language", "Idioma"), &choice(c, "ui.language", &[("en", "English"), ("es", "Español")])),
        row(lang.t("Theme", "Tema"), &choice(c, "ui.theme", &themes)),
        row(lang.t("Font size of pages", "Tamaño de letra de las páginas"), &choice(c, "page.font_size", &sizes)),
        row(lang.t("Start page", "Página de inicio"), &field(lang, c, "startup.page", "https://…")),
        row(lang.t("Private browsing", "Navegación privada"), &button(lang.t("New private tab", "Nueva pestaña privada"), "incognito", &[])),
        row(
            lang.t("Developer mode", "Modo desarrollador"),
            &switch(lang, c, "developer.enabled"),
        ),
    ]
    .concat()
}

fn search(lang: Lang, data: &Data<'_>) -> String {
    let c = data.config;
    let now = c.get("search.engine");
    let mut html = String::new();
    for (i, (name, template)) in c.all_engines().enumerate() {
        let mut controls = if name == now {
            format!(r#"<span class="b on">{}</span>"#, lang.t("Default", "Predeterminado"))
        } else {
            button(lang.t("Use", "Usar"), "set", &[("key", "search.engine"), ("value", name)])
        };
        if i >= kyanite_core::config::ENGINES.len() {
            controls += &button(lang.t("Delete", "Borrar"), "engine-remove", &[("name", name)]);
        }
        let label = format!(r#"{}<div class="small">{}</div>"#, escape(name), escape(template));
        html += &row(&label, &controls);
    }
    html + &format!(
        r#"<h2>{}</h2><form action="/do/engine-add"><input type="text" name="name" placeholder="{}"><input type="text" name="url" placeholder="https://example.com/?q=%s"><input type="submit" value="{}"></form><p class="small">{}</p>"#,
        lang.t("Add a search engine", "Añadir un buscador"),
        lang.t("Name", "Nombre"),
        lang.t("Add", "Añadir"),
        lang.t("%s is replaced by what you type.", "%s se sustituye por lo que escribas."),
    )
}

fn history(lang: Lang, data: &Data<'_>) -> String {
    let mut html = row(
        lang.t("Remember history", "Guardar historial"),
        &(switch(lang, data.config, "privacy.history")
            + &button(lang.t("Delete all", "Borrar todo"), "history-clear", &[])),
    );
    if data.history.visits.is_empty() {
        html += &format!("<p>{}</p>", lang.t("Nothing yet.", "Todavía no hay nada."));
    }
    for (i, visit) in data.history.visits.iter().enumerate().rev().take(LONG) {
        html += &format!(
            r#"<div class="item"><a class="link" href="{}">{}</a><div class="small">{} · {} · <a class="link" href="{}">{}</a></div></div>"#,
            escape(&act("open", &[("u", &visit.url)])),
            escape(if visit.title.is_empty() { &visit.url } else { &visit.title }),
            local_time(visit.time),
            escape(&visit.url),
            escape(&act("history-delete", &[("i", &i.to_string())])),
            lang.t("delete", "borrar"),
        );
    }
    html
}

fn downloads(lang: Lang, data: &Data<'_>) -> String {
    let folder = kyanite_core::download::directory();
    let mut html = row(
        &format!("{} <code>{}</code>", lang.t("Saved in", "Se guardan en"), escape(&folder.display().to_string())),
        &button(lang.t("Clear list", "Vaciar lista"), "downloads-clear", &[]),
    );
    if data.downloads.files.is_empty() {
        html += &format!("<p>{}</p>", lang.t("Nothing yet.", "Todavía no hay nada."));
    }
    for (i, file) in data.downloads.files.iter().enumerate().rev().take(LONG) {
        let gone = if file.path.exists() { "" } else { lang.t(" · file no longer there", " · el archivo ya no está") };
        html += &format!(
            r#"<div class="item">{}<div class="small">{} · {} KiB · {}{gone} · <a class="link" href="{}">{}</a></div></div>"#,
            escape(&file.path.display().to_string()),
            local_time(file.time),
            file.bytes.div_ceil(1024),
            escape(&file.url),
            escape(&act("download-delete", &[("i", &i.to_string())])),
            lang.t("remove from list", "quitar de la lista"),
        );
    }
    html
}

fn privacy(lang: Lang, data: &Data<'_>) -> String {
    let mut html = row(
        lang.t("Accept cookies", "Aceptar cookies"),
        &(switch(lang, data.config, "privacy.cookies")
            + &button(lang.t("Delete all cookies", "Borrar todas las cookies"), "cookies-clear", &[])),
    );
    html += &row(
        lang.t("Data kept by sites (localStorage, indexedDB)", "Datos guardados por los sitios (localStorage, indexedDB)"),
        &button(lang.t("Delete all", "Borrar todo"), "storage-clear", &[]),
    );

    html += &format!("<h2>{}</h2>", lang.t("Site settings", "Ajustes por sitio"));
    html += &format!(
        r#"<form action="/do/site-add"><input type="text" name="host" placeholder="example.com"><input type="submit" value="{}"></form>"#,
        lang.t("Add site", "Añadir sitio"),
    );
    for (host, site) in &data.config.sites {
        let toggle = |label: &str, what: &str, blocked: bool| {
            let state = if blocked { lang.t("blocked", "bloqueado") } else { lang.t("allowed", "permitido") };
            button(&format!("{label}: {state}"), "site-toggle", &[("host", host), ("what", what)])
        };
        let controls = toggle("JavaScript", "javascript", site.no_javascript)
            + &toggle("Cookies", "cookies", site.no_cookies)
            + &toggle(lang.t("Styles and images", "Estilos e imágenes"), "resources", site.no_resources)
            + &button(lang.t("Forget", "Quitar"), "site-forget", &[("host", host)]);
        html += &row(&escape(host), &controls);
    }

    html += &format!("<h2>Cookies ({})</h2>", data.cookies.len());
    let mut domain = "";
    for cookie in data.cookies.iter().take(LONG) {
        if cookie.domain != domain {
            domain = &cookie.domain;
            html += &row(
                &format!("<b>{}</b>", escape(domain)),
                &button(lang.t("Delete all of this site", "Borrar las de este sitio"), "cookies-delete", &[("domain", domain)]),
            );
        }
        html += &format!(
            r#"<div class="item small">{} {} · <a class="link" href="{}">{}</a></div>"#,
            escape(&cookie.name),
            escape(&cookie.path),
            escape(&act("cookie-delete", &[("domain", &cookie.domain), ("name", &cookie.name)])),
            lang.t("delete", "borrar"),
        );
    }
    html
}

fn password_input(name: &str, placeholder: &str) -> String {
    format!(r#"<input type="password" name="{name}" placeholder="{placeholder}">"#)
}

fn passwords(lang: Lang, data: &Data<'_>) -> String {
    let note = |text: &str| format!("<p class=\"small\">{text}</p>");
    let forget = button(lang.t("Delete all passwords", "Borrar todas las contraseñas"), "password-reset", &[]);
    match data.passwords.state() {
        State::Locked => {
            return format!(
                r#"<h2>{}</h2>{}<form action="/do/password-unlock">{}<input type="submit" value="{}"></form>{}{forget}"#,
                lang.t("Passwords are locked", "Las contraseñas están bloqueadas"),
                note(lang.t("Type your master password:", "Escribe tu contraseña maestra:")),
                password_input("master", lang.t("Master password", "Contraseña maestra")),
                lang.t("Unlock", "Desbloquear"),
                note(lang.t(
                    "Forgot it? The passwords cannot be recovered, only deleted.",
                    "¿La olvidaste? Las contraseñas no se pueden recuperar, solo borrar.",
                )),
            );
        }
        State::Unreadable => {
            return note(lang.t(
                "passwords.json or its key is damaged or missing. It is left untouched.",
                "passwords.json o su clave están dañados o faltan. No se toca.",
            )) + &forget;
        }
        State::Open => {}
    }
    let mut html = row(
        lang.t("Offer to save passwords", "Ofrecer guardar contraseñas"),
        &switch(lang, data.config, "privacy.offer_passwords"),
    );
    let master = data.passwords.has_master();
    html += &note(if master {
        lang.t(
            "Encrypted with AES-256, with a key made from your master password.",
            "Cifradas con AES-256, con una clave derivada de tu contraseña maestra.",
        )
    } else {
        lang.t(
            "Encrypted with AES-256. The key is in a file next to them, so anyone who can read your files can \
             decrypt them. Set a master password to prevent that.",
            "Cifradas con AES-256. La clave está en un archivo junto a ellas, así que quien pueda leer tus archivos \
             puede descifrarlas. Pon una contraseña maestra para evitarlo.",
        )
    });
    // Blitz does not draw placeholders: say what the boxes are for.
    html += &note(lang.t("New master password, typed twice:", "Nueva contraseña maestra, escrita dos veces:"));
    html += &format!(
        r#"<form action="/do/password-master">{}{}<input type="submit" value="{}"></form>"#,
        password_input("master", lang.t("New master password", "Nueva contraseña maestra")),
        password_input("repeat", lang.t("Repeat it", "Repítela")),
        if master { lang.t("Change", "Cambiar") } else { lang.t("Set", "Poner") },
    );
    if master {
        html += &button(lang.t("Lock now", "Bloquear ahora"), "password-lock", &[]);
        html += &button(lang.t("Remove master password", "Quitar contraseña maestra"), "password-master-remove", &[]);
    }
    for (i, login) in data.passwords.logins().iter().enumerate() {
        let index = i.to_string();
        let shown = if data.reveal == Some(i) { escape(&login.password) } else { "••••••••".into() };
        let label = format!(
            r#"{}<div class="small">{} · <code>{shown}</code></div>"#,
            escape(&login.origin),
            escape(&login.user),
        );
        let controls = button(lang.t("Show", "Ver"), "password-reveal", &[("i", &index)])
            + &button(lang.t("Delete", "Borrar"), "password-delete", &[("i", &index)]);
        html += &row(&label, &controls);
    }
    if !data.passwords.never().is_empty() {
        html += &format!("<h2>{}</h2>", lang.t("Never saved for", "Nunca guardar en"));
        for origin in data.passwords.never() {
            html += &row(&escape(origin), &button(lang.t("Remove", "Quitar"), "never-remove", &[("origin", origin)]));
        }
    }
    html
}

fn extensions(lang: Lang, data: &Data<'_>) -> String {
    let mut html = String::new();
    if data.dialog {
        html += &format!(
            r#"<div class="box"><p><b>{}</b></p><p>{}</p><a class="b on" href="{}">OK</a></div>"#,
            lang.t("Extensions are not supported yet", "Las extensiones aún no están disponibles"),
            lang.t(
                "Support for browser extensions is planned. Nothing is installed for now.",
                "Está previsto darles compatibilidad. De momento no se instala nada.",
            ),
            escape(&act("open", &[("u", "kyanite://settings/extensions")])),
        );
    }
    html + &row(
        lang.t("No extensions installed", "No hay extensiones instaladas"),
        &button(lang.t("Add extension", "Añadir extensión"), "extension-add", &[]),
    )
}

fn developer(lang: Lang, data: &Data<'_>) -> String {
    let c = data.config;
    let mut html = row(lang.t("Developer mode", "Modo desarrollador"), &switch(lang, c, "developer.enabled"));
    if !c.on("developer.enabled") {
        return html + &format!(
            "<p>{}</p>",
            lang.t("Turn it on to change these settings.", "Actívalo para cambiar estos ajustes.")
        );
    }
    html += &row("JavaScript", &switch(lang, c, "developer.javascript"));
    html += &row(lang.t("Styles, images and fonts", "Estilos, imágenes y fuentes"), &switch(lang, c, "developer.resources"));
    html += &row("Content-Security-Policy", &switch(lang, c, "developer.csp"));
    html += &row("User agent", &field(lang, c, "developer.user_agent", c.user_agent()));
    html += &row("Proxy", &field(lang, c, "developer.proxy", "socks5://127.0.0.1:9050"));
    html += &format!(
        "<h2>{}</h2><p class=\"small\">{}</p>",
        lang.t("Browser features for scripts", "Funciones del navegador para los scripts"),
        lang.t(
            "A feature that is off does not exist for pages. Applies when a page is loaded.",
            "Una función desactivada no existe para las páginas. Se aplica al cargar la página.",
        )
    );
    let disabled = c.disabled_apis();
    let names = APIS.iter().map(|a| a.to_string()).chain(disabled.iter().filter(|d| !APIS.contains(&d.as_str())).cloned());
    for name in names {
        let state = if disabled.contains(&name) { lang.t("Off", "No") } else { lang.t("On", "Sí") };
        let class = if disabled.contains(&name) { "b" } else { "b on" };
        let link = format!(r#"<a class="{class}" href="{}">{state}</a>"#, escape(&act("api-toggle", &[("name", &name)])));
        html += &row(&escape(&name), &link);
    }
    html += &format!(
        r#"<form action="/do/api-toggle"><input type="text" name="name" placeholder="{}"><input type="submit" value="{}"></form>"#,
        lang.t("Another global name", "Otro nombre global"),
        lang.t("Switch", "Cambiar"),
    );
    html
}

fn config(lang: Lang, data: &Data<'_>) -> String {
    let mut html = format!(
        "<p class=\"small\">{}</p>",
        lang.t(
            "Every setting by name. developer.* keys only work with developer.enabled.",
            "Todos los ajustes por su nombre. Las claves developer.* solo actúan con developer.enabled.",
        )
    );
    for (key, default) in DEFAULTS {
        let changed = data.config.get(key) != *default;
        let mut controls = field(lang, data.config, key, default);
        if changed {
            controls += &button(lang.t("Reset", "Restaurar"), "reset", &[("key", key)]);
        }
        let name = if changed { format!("<b>{key}</b>") } else { (*key).to_owned() };
        html += &row(&name, &controls);
    }
    html
}
