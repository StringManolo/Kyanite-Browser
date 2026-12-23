// The part of the web platform written in JavaScript, over the natives.
(() => {
  "use strict";
  const g = globalThis;
  const nodes = new Map();      // handle -> wrapper
  const listeners = new Map();  // target key -> [{type, fn, once}]

  const wrap = (h) => {
    if (h === null || h === undefined) return null;
    let n = nodes.get(h);
    if (!n) nodes.set(h, (n = __tag(h) === null ? new Text(h) : new Element(h)));
    return n;
  };
  const report = (e) => __log("error", String(e) + (e && e.stack ? "\n" + e.stack : ""));
  const safe = (fn, self, ...args) => { try { return fn.apply(self, args); } catch (e) { report(e); } };

  class EventTarget {
    addEventListener(type, fn, options) {
      if (!fn) return;
      const list = listeners.get(this._key) || [];
      if (!list.some((l) => l.type === type && l.fn === fn))
        list.push({ type, fn, once: !!(options && options.once) });
      listeners.set(this._key, list);
    }
    removeEventListener(type, fn) {
      const list = listeners.get(this._key) || [];
      listeners.set(this._key, list.filter((l) => l.type !== type || l.fn !== fn));
    }
    _fire(event) {
      event.currentTarget = this;
      for (const l of [...(listeners.get(this._key) || [])]) {
        if (l.type !== event.type) continue;
        if (l.once) this.removeEventListener(l.type, l.fn);
        safe(typeof l.fn === "function" ? l.fn : l.fn.handleEvent.bind(l.fn), this, event);
      }
      let handler = this["on" + event.type];
      if (handler === undefined && this.getAttribute) {
        const code = this.getAttribute("on" + event.type);
        if (code !== null) handler = safe(Function, null, "event", code);
      }
      if (typeof handler === "function" && safe(handler, this, event) === false) event.preventDefault();
    }
    dispatchEvent(event) {
      const path = [this];
      for (let n = this.parentNode; n; n = n.parentNode) path.push(n);
      if (this._h !== undefined) path.push(document, g.window_);
      return run(path, event);
    }
  }

  class Event {
    constructor(type, init = {}) {
      this.type = type;
      this.bubbles = !!init.bubbles;
      this.detail = init.detail;
      this.key = init.key;
      this.defaultPrevented = false;
      this._stop = false;
    }
    preventDefault() { this.defaultPrevented = true; }
    stopPropagation() { this._stop = true; }
  }
  g.Event = g.CustomEvent = Event;

  function run(path, event) {
    event.target = path[0];
    for (const target of path) {
      target._fire(event);
      if (event._stop || !event.bubbles) break;
    }
    return !event.defaultPrevented;
  }

  class Node extends EventTarget {
    constructor(h) { super(); this._h = h; this._key = h; }
    get parentNode() { return wrap(__parent(this._h)); }
    get parentElement() { return this.parentNode; }
    get childNodes() { return __children(this._h).map(wrap); }
    get firstChild() { return this.childNodes[0] || null; }
    get lastChild() { return this.childNodes.at(-1) || null; }
    get nextSibling() {
      const p = this.parentNode;
      if (!p) return null;
      const s = p.childNodes;
      return s[s.indexOf(this) + 1] || null;
    }
    get textContent() { return __getText(this._h); }
    set textContent(v) { __setText(this._h, String(v ?? "")); }
    remove() { __remove(this._h); }
  }

  class Text extends Node {
    get nodeType() { return 3; }
    get nodeValue() { return this.textContent; }
    set nodeValue(v) { this.textContent = v; }
    get data() { return this.textContent; }
    set data(v) { this.textContent = v; }
  }

  const toNode = (x) => (x instanceof Node ? x : document.createTextNode(String(x)));

  class Element extends Node {
    get nodeType() { return 1; }
    get tagName() { return __tag(this._h).toUpperCase(); }
    get nodeName() { return this.tagName; }
    get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
    getAttribute(n) { return __getAttr(this._h, n); }
    setAttribute(n, v) { __setAttr(this._h, n, String(v)); }
    removeAttribute(n) { __removeAttr(this._h, n); }
    hasAttribute(n) { return __getAttr(this._h, n) !== null; }
    get innerHTML() { return __getHtml(this._h); }
    set innerHTML(v) { __setHtml(this._h, String(v)); }
    get innerText() { return this.textContent; }
    set innerText(v) { this.textContent = v; }
    appendChild(c) { __insert(this._h, c._h, null); return c; }
    insertBefore(c, ref) { __insert(this._h, c._h, ref ? ref._h : null); return c; }
    removeChild(c) { __remove(c._h); return c; }
    replaceChild(c, old) { this.insertBefore(c, old); old.remove(); return old; }
    append(...items) { items.forEach((i) => this.appendChild(toNode(i))); }
    prepend(...items) { const first = this.firstChild; items.forEach((i) => this.insertBefore(toNode(i), first)); }
    replaceChildren(...items) { this.childNodes.forEach((c) => c.remove()); this.append(...items); }
    querySelectorAll(s) { return __query(this._h, String(s)).map(wrap); }
    querySelector(s) { return this.querySelectorAll(s)[0] || null; }
    getElementsByTagName(t) { return this.querySelectorAll(t); }
    getElementsByClassName(c) { return this.querySelectorAll("." + c); }
    matches(s) { return document.querySelectorAll(s).includes(this); }
    closest(s) {
      const all = document.querySelectorAll(s);
      for (let n = this; n; n = n.parentNode) if (all.includes(n)) return n;
      return null;
    }
    get classList() {
      const el = this;
      const get = () => (el.getAttribute("class") || "").split(/\s+/).filter(Boolean);
      const set = (l) => el.setAttribute("class", l.join(" "));
      return {
        contains: (c) => get().includes(c),
        add: (...c) => set([...new Set([...get(), ...c])]),
        remove: (...c) => set(get().filter((x) => !c.includes(x))),
        toggle(c, force) {
          const on = force === undefined ? !get().includes(c) : !!force;
          on ? this.add(c) : this.remove(c);
          return on;
        },
        replace(a, b) { if (get().includes(a)) { this.remove(a); this.add(b); } },
      };
    }
    get style() {
      const el = this;
      const read = () => new Map((el.getAttribute("style") || "").split(";")
        .map((d) => d.split(/:(.*)/s)).filter((p) => p.length > 1).map((p) => [p[0].trim(), p[1].trim()]));
      const css = (k) => (k.startsWith("--") ? k : k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase()));
      const write = (k, v) => {
        const m = read();
        v === "" || v === null ? m.delete(k) : m.set(k, String(v));
        el.setAttribute("style", [...m].map(([a, b]) => a + ":" + b).join(";"));
      };
      return new Proxy({}, {
        get: (_, k) => k === "setProperty" ? write
          : k === "removeProperty" ? (n) => write(n, "")
          : k === "getPropertyValue" ? (n) => read().get(n) || ""
          : k === "cssText" ? el.getAttribute("style") || ""
          : read().get(css(String(k))) || "",
        set: (_, k, v) => { k === "cssText" ? el.setAttribute("style", v) : write(css(String(k)), v); return true; },
      });
    }
    get dataset() {
      const el = this;
      const name = (k) => "data-" + String(k).replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
      return new Proxy({}, {
        get: (_, k) => el.getAttribute(name(k)) ?? undefined,
        set: (_, k, v) => { el.setAttribute(name(k), v); return true; },
      });
    }
    get value() { return __value(this._h) ?? this.getAttribute("value") ?? ""; }
    set value(v) { this.setAttribute("value", v ?? ""); }
  }
  for (const [prop, attr] of [["id", "id"], ["className", "class"], ["href", "href"], ["src", "src"],
                              ["type", "type"], ["name", "name"], ["title", "title"], ["alt", "alt"]]) {
    Object.defineProperty(Element.prototype, prop, {
      get() { return this.getAttribute(attr) || ""; },
      set(v) { this.setAttribute(attr, v); },
    });
  }
  for (const attr of ["hidden", "disabled", "checked"]) {
    Object.defineProperty(Element.prototype, attr, {
      get() { return this.hasAttribute(attr); },
      set(v) { v ? this.setAttribute(attr, "") : this.removeAttribute(attr); },
    });
  }

  const root = () => wrap(__root());
  const document = new (class extends EventTarget {
    constructor() { super(); this._key = "document"; this.readyState = "loading"; }
    get documentElement() { return root(); }
    get head() { return root().querySelector("head"); }
    get body() { return root().querySelector("body"); }
    get title() { return root().querySelector("title")?.textContent || ""; }
    set title(v) {
      let t = root().querySelector("title");
      if (!t) this.head?.appendChild((t = this.createElement("title")));
      if (t) t.textContent = v;
    }
    createElement(t) { return wrap(__create(String(t))); }
    createTextNode(t) { return wrap(__text(String(t))); }
    getElementById(id) { return root().querySelector("#" + String(id).replace(/[^\w-]/g, "\\$&")); }
    querySelectorAll(s) { return root().querySelectorAll(s); }
    querySelector(s) { return root().querySelector(s); }
    getElementsByTagName(t) { return root().querySelectorAll(t); }
    getElementsByClassName(c) { return root().querySelectorAll("." + c); }
    get location() { return g.location; }
    set location(v) { __navigate(String(v)); }
  })();
  g.document = document;

  const win = new (class extends EventTarget { constructor() { super(); this._key = "window"; } })();
  g.window_ = win;
  g.window = g.self = g;
  g.addEventListener = (t, f, o) => win.addEventListener(t, f, o);
  g.removeEventListener = (t, f) => win.removeEventListener(t, f);
  g.dispatchEvent = (e) => run([win], e);

  const parts = /^(\w+:)\/\/([^/?#]*)([^?#]*)(\?[^#]*)?(#.*)?$/.exec(__href) || [];
  const location = {
    get href() { return __href; },
    set href(v) { __navigate(String(v)); },
    protocol: parts[1] || "", host: parts[2] || "", hostname: (parts[2] || "").replace(/:\d+$/, ""),
    pathname: parts[3] || "/", search: parts[4] || "", hash: parts[5] || "",
    origin: (parts[1] || "") + "//" + (parts[2] || ""),
    assign: (v) => __navigate(String(v)),
    replace: (v) => __navigate(String(v)),
    reload: () => __navigate(__href),
    toString: () => __href,
  };
  Object.defineProperty(g, "location", { get: () => location, set: (v) => __navigate(String(v)) });
  g.navigator = { userAgent: "KyaniteBrowser/0.1", language: "es-ES", languages: ["es-ES", "es"] };

  const show = (x) => {
    if (typeof x === "string") return x;
    if (x instanceof Error) return String(x);
    try { return JSON.stringify(x) ?? String(x); } catch { return String(x); }
  };
  g.console = {};
  for (const level of ["log", "info", "warn", "error", "debug"])
    g.console[level] = (...a) => __log(level, a.map(show).join(" "));
  g.alert = (m) => __log("alert", show(m));

  const storage = () => {
    const m = new Map();  // in memory only, for now
    return {
      getItem: (k) => (m.has(String(k)) ? m.get(String(k)) : null),
      setItem: (k, v) => void m.set(String(k), String(v)),
      removeItem: (k) => void m.delete(String(k)),
      clear: () => m.clear(),
      key: (i) => [...m.keys()][i] ?? null,
      get length() { return m.size; },
    };
  };
  g.localStorage = storage();
  g.sessionStorage = storage();

  // Timers
  let nextId = 1;
  const timers = new Map();
  const add = (fn, ms, args, repeat) => {
    const delay = Math.max(repeat ? 16 : 4, Number(ms) || 0);
    timers.set(nextId, { fn, args, delay, due: Date.now() + delay, repeat });
    return nextId++;
  };
  g.setTimeout = (fn, ms, ...a) => add(fn, ms, a, false);
  g.setInterval = (fn, ms, ...a) => add(fn, ms, a, true);
  g.clearTimeout = g.clearInterval = g.cancelAnimationFrame = (id) => void timers.delete(id);
  g.requestAnimationFrame = (fn) => add(() => fn(Date.now()), 16, [], false);
  g.queueMicrotask = (fn) => Promise.resolve().then(fn).catch(report);
  g.__nextTimer = () => {
    let due = Infinity;
    for (const t of timers.values()) due = Math.min(due, t.due);
    return due === Infinity ? -1 : Math.max(0, due - Date.now());
  };
  g.__runTimers = () => {
    const now = Date.now();
    for (const [id, t] of [...timers].filter(([, t]) => t.due <= now).sort((a, b) => a[1].due - b[1].due)) {
      if (!timers.has(id)) continue;
      t.repeat ? (t.due = now + t.delay) : timers.delete(id);
      safe(typeof t.fn === "function" ? t.fn : Function(String(t.fn)), g, ...t.args);
    }
  };

  // fetch, same origin
  const pending = new Map();
  let requestId = 1;
  g.fetch = (url, init = {}) => new Promise((resolve, reject) => {
    const id = requestId++;
    pending.set(id, { resolve, reject, url: String(url) });
    if (!__request(id, String(url), String(init.method || "GET"), String(init.body ?? ""))) {
      pending.delete(id);
      reject(new TypeError("fetch: solo se permite el mismo origen"));
    }
  });
  g.__respond = (id, status, body) => {
    const p = pending.get(id);
    if (!p) return;
    pending.delete(id);
    if (!status) return p.reject(new TypeError("fetch: " + body));
    p.resolve({
      status, ok: status >= 200 && status < 300, url: p.url,
      text: () => Promise.resolve(body),
      json: () => new Promise((r) => r(JSON.parse(body))),
    });
  };

  // Events coming from the user
  g.__dispatch = (chain, type, key, bubbles) => {
    const path = chain.map(wrap).filter((n) => n.nodeType === 1);
    if (!path.length) return false;
    path.push(document, win);
    return !run(path, new Event(type, { bubbles, key }));
  };
  g.__loaded = () => {
    document.readyState = "interactive";
    run([document, win], new Event("DOMContentLoaded", { bubbles: true }));
    document.readyState = "complete";
    run([win], new Event("load"));
  };
})();
