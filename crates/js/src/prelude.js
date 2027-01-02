// The part of the web platform written in JavaScript, over the natives.
(() => {
  "use strict";
  const g = globalThis;
  const nodes = new Map();      // handle -> wrapper
  const listeners = new Map();  // target key -> [{type, fn, once}]

  const tagClasses = new Map();  // tag -> wrapper class
  // `form.user` is the control of that name or id.
  const controls = (list, name) =>
    list.find((c) => c.getAttribute("name") === name || c.getAttribute("id") === name);
  const named = (form) => new Proxy(form, {
    get(target, key, receiver) {
      if (typeof key !== "string" || key in target) return Reflect.get(target, key, receiver);
      return controls(receiver.querySelectorAll("input,select,textarea,button"), key);
    },
  });
  const wrap = (h) => {
    if (h === null || h === undefined) return null;
    let n = nodes.get(h);
    if (!n) {
      const kind = __kind(h);
      if (kind === 1) {
        const tag = __tag(h);
        if (tag === "#document-fragment" || tag === "kyanite-fragment") n = new DocumentFragment(h);
        else n = new (tagClasses.get(tag) || Element)(h);
        if (tag === "form") n = named(n);
      } else n = new (kind === 8 ? Comment : Text)(h);
      nodes.set(h, n);
    }
    return n;
  };
  const report = (e) => __log("error", String(e) + (e && e.stack ? "\n" + e.stack : ""));
  // An optional callback that is not there is not an error.
  const Compile = Function;
  const safe = (fn, self, ...args) => { if (typeof fn !== "function") return; try { return fn.apply(self, args); } catch (e) { report(e); } };
  g.reportError = report;

  const captures = (options) => options === true || !!(options && options.capture);

  class EventTarget {
    constructor() { if (this._key === undefined) this._key = Symbol(); }
    addEventListener(type, fn, options) {
      if (!fn) return;
      const list = listeners.get(this._key) || [];
      const capture = captures(options);
      if (list.some((l) => l.type === type && l.fn === fn && l.capture === capture)) return;
      const entry = { type, fn, capture, once: !!(options && options.once) };
      list.push(entry);
      listeners.set(this._key, list);
      options?.signal?.addEventListener("abort", () => this.removeEventListener(type, fn, options));
    }
    removeEventListener(type, fn, options) {
      const list = listeners.get(this._key);
      if (!list) return;
      const capture = captures(options);
      listeners.set(this._key, list.filter((l) => l.type !== type || l.fn !== fn || l.capture !== capture));
    }
    // phase: 1 capturing, 2 at the target, 3 bubbling
    _fire(event, phase) {
      event._current = this;
      event._phase = phase;
      const list = [...(listeners.get(this._key) || [])]
        .filter((l) => l.type === event.type && (phase === 2 || l.capture === (phase === 1)));
      if (phase === 2) list.sort((a, b) => b.capture - a.capture);
      for (const l of list) {
        if (event._now) return;
        if (l.once) this.removeEventListener(l.type, l.fn, l.capture);
        if (typeof l.fn === "function") safe(l.fn, this, event);
        else safe(l.fn.handleEvent, l.fn, event);
      }
      if (phase === 1) return;
      let handler = this["on" + event.type];
      if (handler == null && this.getAttribute) {
        const code = this.getAttribute("on" + event.type);
        if (code !== null) {
          if (__cspHandler(code)) handler = safe(Compile, null, "event", code);
          else report(new Error("on" + event.type + ": blocked by the page's Content-Security-Policy"));
        }
      }
      if (typeof handler === "function" && safe(handler, this, event) === false) event.preventDefault();
    }
    dispatchEvent(event) {
      const path = [this];
      if (this instanceof Node) {
        let n = this;
        while (n.parentNode) path.push((n = n.parentNode));
        if (n === document) path.push(win);
      } else if (this === document) path.push(win);
      return run(path, event);
    }
  }

  class Event {
    constructor(type, init = {}) {
      // Extra members of `init`, never over the accessors below.
      for (const key in init) if (!(key in this)) this[key] = init[key];
      this._composed = !!init.composed;
      this.type = String(type);
      this.bubbles = !!init.bubbles;
      this.cancelable = !!init.cancelable;
      this.defaultPrevented = false;
      this.isTrusted = false;
      this.timeStamp = Date.now();
      this._phase = 0;
      this._target = this._current = null;
      this._stop = this._now = false;
      this._path = [];
    }
    // Accessors, as in browsers: polyfills of shadow DOM redefine them.
    get target() { return this._target; }
    get currentTarget() { return this._current; }
    get eventPhase() { return this._phase; }
    get composed() { return this._composed; }
    preventDefault() { this.defaultPrevented = true; }
    stopPropagation() { this._stop = true; }
    stopImmediatePropagation() { this._stop = this._now = true; }
    composedPath() { return [...this._path]; }
    get srcElement() { return this.target; }
    initEvent(type, bubbles, cancelable) { Object.assign(this, { type, bubbles: !!bubbles, cancelable: !!cancelable }); }
    initCustomEvent(type, bubbles, cancelable, detail) { this.initEvent(type, bubbles, cancelable); this.detail = detail; }
  }
  g.Event = Event;
  for (const name of ["CustomEvent", "UIEvent", "MouseEvent", "KeyboardEvent", "PointerEvent", "FocusEvent",
                      "InputEvent", "TouchEvent", "WheelEvent", "AnimationEvent", "TransitionEvent",
                      "CompositionEvent", "DragEvent", "ClipboardEvent", "MessageEvent", "ErrorEvent",
                      "PopStateEvent", "HashChangeEvent", "ProgressEvent", "StorageEvent"])
    g[name] = class extends Event {};

  function run(path, event) {
    event._target = path[0];
    event._path = path;
    event._stop = event._now = false;
    for (let i = path.length - 1; i > 0 && !event._stop; i--) path[i]._fire(event, 1);
    if (!event._stop) path[0]._fire(event, 2);
    if (event.bubbles)
      for (let i = 1; i < path.length && !event._stop; i++) path[i]._fire(event, 3);
    event._phase = 0;
    event._current = null;
    return !event.defaultPrevented;
  }

  const observers = new Set();  // MutationObservers that are watching
  let delivering = false;
  function mutated(target, change) {
    for (const observer of observers) {
      for (const [watched, options] of observer._targets) {
        if (!options[change.type]) continue;
        if (watched !== target && !(options.subtree && watched.contains(target))) continue;
        const filter = options.attributeFilter;
        if (change.type === "attributes" && filter && !filter.includes(change.attributeName)) continue;
        observer._records.push({
          target, addedNodes: [], removedNodes: [], previousSibling: null, nextSibling: null,
          attributeName: null, attributeNamespace: null, ...change,
          oldValue: options.attributeOldValue || options.characterDataOldValue ? change.oldValue ?? null : null,
        });
        break;
      }
    }
    if (delivering) return;
    delivering = true;
    Promise.resolve().then(() => {
      delivering = false;
      for (const observer of [...observers]) {
        const records = observer.takeRecords();
        if (records.length) safe(observer._callback, observer, records, observer);
      }
    });
  }

  const toNode = (x) => (x instanceof Node ? x : document.createTextNode(String(x)));

  // What the tree methods do. They call these and never each other: polyfills
  // redefine one method in terms of another (`remove` with `removeChild`, say).
  function insert(parent, child, ref) {
    // A fragment hands over its children.
    if (child instanceof DocumentFragment) {
      for (const c of __children(child._h).map(wrap)) insert(parent, c, ref);
      return child;
    }
    if (parent._h === undefined || child?._h === undefined)
      throw new TypeError("insertBefore: not a node of this document");
    const moved = child.isConnected ? customIn(child) : [];
    const from = observers.size ? wrap(__parent(child._h)) : null;
    __insert(parent._h, child._h, ref?._h ?? null);
    if (from) mutated(from, { type: "childList", removedNodes: [child] });
    if (observers.size) mutated(parent, { type: "childList", addedNodes: [child] });
    disconnect(moved);
    if (definitions.size && child.isConnected) connect(customIn(child));
    if (child.localName === "script") startScript(child);
    else if (child.localName === "link") startLink(child);
    return child;
  }
  function detach(node) {
    const leaving = customIn(node);
    const from = observers.size ? node.parentNode : null;
    __remove(node._h);
    if (from) mutated(from, { type: "childList", removedNodes: [node] });
    disconnect(leaving);
  }

  class Node extends EventTarget {
    constructor(h) { super(); this._h = h; this._key = h; }
    get ownerDocument() { return document; }
    get parentNode() {
      // Only an element without a parent element can be the root: ask then.
      const parent = __parent(this._h);
      if (parent == null && this === root()) return document;
      return wrap(parent);
    }
    get parentElement() { const p = wrap(__parent(this._h)); return p && p.nodeType === 1 ? p : null; }
    get childNodes() { return __children(this._h).map(wrap); }
    get firstChild() { return wrap(__child(this._h, 0)); }
    get lastChild() { return wrap(__child(this._h, -1)); }
    get nextSibling() { return wrap(__sibling(this._h, 1)); }
    get previousSibling() { return wrap(__sibling(this._h, -1)); }
    get isConnected() { return __connected(this._h); }
    get textContent() { return __getText(this._h); }
    set textContent(v) {
      const text = String(v ?? "");
      if (!observers.size) return __setText(this._h, text);
      if (this.nodeType === 3 || this.nodeType === 8) {
        const oldValue = this.textContent;
        __setText(this._h, text);
        mutated(this, { type: "characterData", oldValue });
      } else {
        const removedNodes = this.childNodes;
        __setText(this._h, text);
        mutated(this, { type: "childList", removedNodes, addedNodes: this.childNodes });
      }
    }
    hasChildNodes() { return __child(this._h, 0) !== undefined && __child(this._h, 0) !== null; }
    contains(other) {
      for (let n = other; n && n !== document; n = n.parentNode) if (n === this) return true;
      return false;
    }
    getRootNode() { return this.isConnected ? document : this; }
    insertBefore(child, ref) { return insert(this, child, ref); }
    appendChild(child) { return insert(this, child, null); }
    removeChild(child) { detach(child); return child; }
    replaceChild(child, old) { insert(this, child, old); if (old !== child) detach(old); return old; }
    remove() { detach(this); }
    before(...items) { const p = this.parentNode; if (p) items.forEach((i) => insert(p, toNode(i), this)); }
    after(...items) {
      const p = this.parentNode, next = this.nextSibling;
      if (p) items.forEach((i) => insert(p, toNode(i), next));
    }
    replaceWith(...items) { this.before(...items); detach(this); }
    cloneNode(deep) { return wrap(__clone(this._h, !!deep)); }
    normalize() {}
    compareDocumentPosition(other) {
      if (other === this) return 0;
      if (this.contains(other)) return 20;
      if (other.contains(this)) return 10;
      const chain = (n) => { const c = []; for (; n && n !== document; n = n.parentNode) c.unshift(n); return c; };
      const a = chain(this), b = chain(other);
      let i = 0;
      while (a[i] && a[i] === b[i]) i++;
      if (!i) return 33;
      const siblings = a[i - 1].childNodes;
      return siblings.indexOf(a[i]) < siblings.indexOf(b[i]) ? 4 : 2;
    }
  }
  Object.assign(Node, { ELEMENT_NODE: 1, TEXT_NODE: 3, COMMENT_NODE: 8, DOCUMENT_NODE: 9, DOCUMENT_FRAGMENT_NODE: 11 });

  class CharacterData extends Node {
    get nodeValue() { return this.textContent; }
    set nodeValue(v) { this.textContent = v; }
    get data() { return this.textContent; }
    set data(v) { this.textContent = v; }
    get length() { return this.textContent.length; }
  }
  class Text extends CharacterData {
    get nodeType() { return 3; }
    get nodeName() { return "#text"; }
  }
  class Comment extends CharacterData {
    get nodeType() { return 8; }
    get nodeName() { return "#comment"; }
  }

  // Selector helpers shared by elements and fragments.
  const queries = {
    querySelectorAll(s) { return __query(this._h, String(s)).map(wrap); },
    querySelector(s) { return wrap(__queryOne(this._h, String(s))); },
    getElementsByTagName(t) { return this.querySelectorAll(t); },
    getElementsByClassName(c) { return this.querySelectorAll("." + String(c).trim().split(/\s+/).join(".")); },
    append(...items) { items.forEach((i) => insert(this, toNode(i), null)); },
    prepend(...items) { const first = this.firstChild; items.forEach((i) => insert(this, toNode(i), first)); },
    replaceChildren(...items) {
      this.childNodes.forEach(detach);
      items.forEach((i) => insert(this, toNode(i), null));
    },
  };
  const elementChildren = {
    children: { get() { return this.childNodes.filter((n) => n.nodeType === 1); }, configurable: true },
    childElementCount: { get() { return this.children.length; } },
    firstElementChild: { get() { return this.children[0] || null; } },
    lastElementChild: { get() { return this.children.at(-1) || null; } },
  };

  class DocumentFragment extends Node {
    get nodeType() { return 11; }
    get nodeName() { return "#document-fragment"; }
    getElementById(id) { return this.querySelector("#" + escapeId(id)); }
  }
  Object.assign(DocumentFragment.prototype, queries);
  Object.defineProperties(DocumentFragment.prototype, elementChildren);
  const escapeId = (id) => String(id).replace(/[^\w-]/g, "\\$&");

  const NAMESPACES = { svg: "http://www.w3.org/2000/svg", math: "http://www.w3.org/1998/Math/MathML" };

  class Element extends Node {
    get nodeType() { return 1; }
    get localName() { return __tag(this._h); }
    get namespaceURI() { return __namespace(this._h); }
    get tagName() {
      return this.namespaceURI === "http://www.w3.org/1999/xhtml" ? this.localName.toUpperCase() : this.localName;
    }
    get nodeName() { return this.tagName; }
    get nodeValue() { return null; }
    get nextElementSibling() { let n = this.nextSibling; while (n && n.nodeType !== 1) n = n.nextSibling; return n; }
    get previousElementSibling() {
      let n = this.previousSibling; while (n && n.nodeType !== 1) n = n.previousSibling; return n;
    }
    getAttribute(n) { return __getAttr(this._h, String(n)) ?? null; }
    setAttribute(n, v) {
      // Objects that only borrow the prototype have no node behind them.
      if (this._h === undefined) return;
      const before = upgraded.has(this) ? this.getAttribute(n) : null;
      const oldValue = observers.size ? this.getAttribute(n) : null;
      __setAttr(this._h, String(n), String(v));
      if (observers.size) mutated(this, { type: "attributes", attributeName: String(n), oldValue });
      safeCallback(this, String(n), before, String(v));
      if (n === "src" && this.localName === "script") startScript(this);
    }
    removeAttribute(n) {
      const before = upgraded.has(this) ? this.getAttribute(n) : null;
      const oldValue = observers.size ? this.getAttribute(n) : null;
      __removeAttr(this._h, String(n));
      if (oldValue !== null) mutated(this, { type: "attributes", attributeName: String(n), oldValue });
      if (before !== null) safeCallback(this, String(n), before, null);
    }
    hasAttribute(n) { return this.getAttribute(n) !== null; }
    toggleAttribute(n, force) {
      const on = force === undefined ? !this.hasAttribute(n) : !!force;
      on ? this.setAttribute(n, "") : this.removeAttribute(n);
      return on;
    }
    getAttributeNS(_, n) { return this.getAttribute(n); }
    setAttributeNS(_, n, v) { this.setAttribute(String(n).replace(/^\w+:/, ""), v); }
    removeAttributeNS(_, n) { this.removeAttribute(n); }
    hasAttributeNS(_, n) { return this.hasAttribute(n); }
    getAttributeNames() { return __attrNames(this._h); }
    get attributes() {
      // An array that also answers like a NamedNodeMap.
      const list = this.getAttributeNames().map((name) =>
        ({ name, localName: name, nodeName: name, value: this.getAttribute(name), specified: true, ownerElement: this,
          nodeType: 2, namespaceURI: null, prefix: null, nodeValue: this.getAttribute(name) }));
      const find = (name) => list.find((a) => a.name === String(name).toLowerCase() || a.name === String(name)) ?? null;
      return Object.defineProperties(list, {
        item: { value: (i) => list[i] ?? null },
        getNamedItem: { value: find },
        removeNamedItem: { value: (name) => { const a = find(name); this.removeAttribute(name); return a; } },
        setNamedItem: { value: (a) => { this.setAttribute(a.name, a.value); return null; } },
      });
    }
    get innerHTML() { return __getHtml(this._h); }
    set innerHTML(v) {
      const leaving = this.childNodes.length && definitions.size ? customIn(this).filter((n) => n !== this) : [];
      const removedNodes = observers.size ? this.childNodes : null;
      __setHtml(this._h, String(v));
      // Template content stays inert.
      if (this.localName !== "template") g.customElements.upgrade(this);
      if (removedNodes) mutated(this, { type: "childList", removedNodes, addedNodes: this.childNodes });
      disconnect(leaving);
      if (definitions.size && this.isConnected) connect(customIn(this));
    }
    get outerHTML() { return __outer(this._h); }
    set outerHTML(v) {
      const box = document.createElement("div");
      box.innerHTML = String(v);
      this.replaceWith(...box.childNodes);
    }
    get innerText() { return this.textContent; }
    set innerText(v) { this.textContent = v; }
    insertAdjacentElement(where, el) {
      const at = String(where).toLowerCase();
      if (at === "beforeend") this.append(el);
      else if (at === "afterbegin") this.prepend(el);
      else if (at === "beforebegin") this.before(el);
      else this.after(el);
      return el;
    }
    insertAdjacentHTML(where, html) {
      const box = document.createElement("div");
      box.innerHTML = String(html);
      const items = box.childNodes;
      if (String(where).toLowerCase() === "afterbegin" || String(where).toLowerCase() === "afterend") items.reverse();
      items.forEach((i) => this.insertAdjacentElement(where, i));
    }
    insertAdjacentText(where, text) { this.insertAdjacentElement(where, document.createTextNode(text)); }
    matches(s) { return __matches(this._h, String(s)); }
    closest(s) {
      for (let n = this; n && n.nodeType === 1; n = n.parentNode) if (n.matches(s)) return n;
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
        item: (i) => get()[i] ?? null,
        forEach: (f) => get().forEach(f),
        get length() { return get().length; },
        get value() { return el.getAttribute("class") || ""; },
        toString: () => el.getAttribute("class") || "",
        [Symbol.iterator]: () => get()[Symbol.iterator](),
      };
    }
    get style() {
      const el = this;
      const read = () => new Map((el.getAttribute("style") || "").split(/;(?![^(]*\))/)
        .map((d) => d.split(/:(.*)/s)).filter((p) => p.length > 1).map((p) => [p[0].trim(), p[1].trim()]));
      const css = (k) => (k.startsWith("--") ? k : k === "cssFloat" ? "float"
        : k.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase()));
      const write = (k, v) => {
        const m = read();
        v === "" || v === null || v === undefined ? m.delete(k) : m.set(k, String(v));
        el.setAttribute("style", [...m].map(([a, b]) => a + ":" + b).join(";"));
      };
      return new Proxy({}, {
        get: (_, k) => k === "setProperty" ? (n, v, p) => write(n, p && v ? v + " !" + p : v)
          : k === "removeProperty" ? (n) => write(n, "")
          : k === "getPropertyValue" ? (n) => read().get(n) || ""
          : k === "getPropertyPriority" ? () => ""
          : k === "cssText" ? el.getAttribute("style") || ""
          : typeof k !== "string" ? undefined : read().get(css(k)) || "",
        set: (_, k, v) => { k === "cssText" ? el.setAttribute("style", v) : write(css(String(k)), v); return true; },
        has: () => true,
      });
    }
    set style(v) { this.setAttribute("style", v); }
    get dataset() {
      const el = this;
      const name = (k) => "data-" + String(k).replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
      return new Proxy({}, {
        get: (_, k) => el.getAttribute(name(k)) ?? undefined,
        set: (_, k, v) => { el.setAttribute(name(k), v); return true; },
        has: (_, k) => el.hasAttribute(name(k)),
        deleteProperty: (_, k) => { el.removeAttribute(name(k)); return true; },
      });
    }
    getBoundingClientRect() {
      const [x = 0, y = 0, width = 0, height = 0] = __rect(this._h);
      return { x, y, width, height, top: y, left: x, right: x + width, bottom: y + height };
    }
    getClientRects() { return [this.getBoundingClientRect()]; }
    get offsetWidth() { return Math.round(this.getBoundingClientRect().width); }
    get offsetHeight() { return Math.round(this.getBoundingClientRect().height); }
    get clientWidth() { return this.offsetWidth; }
    get clientHeight() { return this.offsetHeight; }
    get scrollWidth() { return this.offsetWidth; }
    get scrollHeight() { return this.offsetHeight; }
    get offsetTop() { return Math.round(this.getBoundingClientRect().top); }
    get offsetLeft() { return Math.round(this.getBoundingClientRect().left); }
    get offsetParent() { return this.parentElement; }
    get tabIndex() { return Number(this.getAttribute("tabindex") ?? -1); }
    set tabIndex(v) { this.setAttribute("tabindex", v); }
    focus() {
      const before = document._focus;
      if (before === this) return;
      document._focus = this;
      before?.dispatchEvent(new Event("blur"));
      before?.dispatchEvent(new Event("focusout", { bubbles: true }));
      this.dispatchEvent(new Event("focus"));
      this.dispatchEvent(new Event("focusin", { bubbles: true }));
    }
    blur() {
      if (document._focus !== this) return;
      document._focus = null;
      this.dispatchEvent(new Event("blur"));
      this.dispatchEvent(new Event("focusout", { bubbles: true }));
    }
    scrollIntoView() {}
    scrollTo() {}
    animate() { return { cancel() {}, finish() {}, finished: Promise.resolve(), onfinish: null }; }
    getContext() { return null; }  // there is no canvas
    click() {
      const box = this.localName === "input" && (this.type === "checkbox" || this.type === "radio");
      const was = box && this.checked;
      if (box) __setChecked(this._h, this.type === "radio" ? true : !was);
      const event = new MouseEvent("click", { bubbles: true, cancelable: true, button: 0 });
      if (!this.dispatchEvent(event)) { if (box) __setChecked(this._h, was); return; }
      followFragment(this);
      if (box && was !== this.checked) {
        this.dispatchEvent(new Event("input", { bubbles: true }));
        this.dispatchEvent(new Event("change", { bubbles: true }));
      }
      const link = this.closest("a[href]");
      if (link) __navigate(link.getAttribute("href"));
      // A scripted click on a submit or reset button does what the button does.
      const button = this.closest("button, input");
      if (!button || button.disabled) return;
      const kind = (button.getAttribute("type") || (button.localName === "button" ? "submit" : "")).toLowerCase();
      const form = button.closest("form");
      if (!form) return;
      if (kind === "submit" || kind === "image") form.requestSubmit(button);
      else if (kind === "reset") form.reset();
    }
  }
  Object.assign(Element.prototype, queries);
  Object.defineProperties(Element.prototype, elementChildren);
  // Own members of these two, as in browsers: polyfills look with `hasOwnProperty`.
  for (const proto of [CharacterData.prototype, Element.prototype])
    for (const name of ["remove", "before", "after", "replaceWith"])
      Object.defineProperty(proto, name, Object.getOwnPropertyDescriptor(Node.prototype, name));

  // Shadow trees exist for scripts to fill, but are not drawn yet: the page
  // shows what is in the element itself.
  const shadows = new WeakMap();
  Element.prototype.attachShadow = function attachShadow(init) {
    if (shadows.has(this)) throw new g.DOMException("Shadow root already there", "NotSupportedError");
    const h = __create("kyanite-fragment", "");
    const root = new g.ShadowRoot(h);
    nodes.set(h, root);
    const host = this;
    Object.defineProperties(root, {
      host: { value: host }, mode: { value: init?.mode === "closed" ? "closed" : "open" },
      innerHTML: { get: () => __getHtml(h), set: (v) => __setHtml(h, String(v)), configurable: true },
    });
    root.adoptedStyleSheets = [];
    root.getElementById = (id) => root.querySelectorAll("[id]").find((e) => e.id === String(id)) ?? null;
    shadows.set(this, root);
    return root;
  };
  Object.defineProperty(Element.prototype, "shadowRoot", {
    configurable: true,
    get() { const root = shadows.get(this); return root?.mode === "open" ? root : null; },
  });
  Element.prototype.attachInternals = function attachInternals() {
    const host = this;
    return {
      get shadowRoot() { return shadows.get(host) ?? null; },
      get form() { return host.closest("form"); },
      states: new Set(), labels: [], willValidate: true, validity: { valid: true }, validationMessage: "",
      setFormValue() {}, setValidity() {}, checkValidity: () => true, reportValidity: () => true,
    };
  };

  // Attributes that are reflected as properties.
  const reflect = (proto, prop, attr) => Object.defineProperty(proto, prop, {
    get() { return this.getAttribute(attr) || ""; },
    set(v) { this.setAttribute(attr, v); },
    configurable: true,
  });
  const flag = (proto, attr, prop = attr) => Object.defineProperty(proto, prop, {
    get() { return this.hasAttribute(attr); },
    set(v) { v ? this.setAttribute(attr, "") : this.removeAttribute(attr); },
    configurable: true,
  });
  for (const [prop, attr] of [["id", "id"], ["className", "class"], ["name", "name"], ["title", "title"],
                              ["alt", "alt"], ["rel", "rel"], ["target", "target"], ["htmlFor", "for"],
                              ["placeholder", "placeholder"], ["lang", "lang"], ["dir", "dir"],
                              ["crossOrigin", "crossorigin"], ["integrity", "integrity"], ["media", "media"],
                              ["role", "role"]])
    reflect(Element.prototype, prop, attr);
  // URL attributes read back as absolute addresses.
  for (const attr of ["href", "src", "action"])
    Object.defineProperty(Element.prototype, attr, {
      get() {
        const v = this.getAttribute(attr);
        return v === null ? "" : (__url(v, __base())?.[0] ?? v);
      },
      set(v) { this.setAttribute(attr, v); },
      configurable: true,
    });
  Object.defineProperty(Element.prototype, "type", {
    get() {
      return this.getAttribute("type") ?? (this.localName === "input" ? "text"
        : this.localName === "button" ? "submit" : this.localName === "textarea" ? "textarea" : "");
    },
    set(v) { this.setAttribute("type", v); },
    configurable: true,
  });
  for (const attr of ["hidden", "disabled", "required", "multiple", "autofocus"]) flag(Element.prototype, attr);
  flag(Element.prototype, "readonly", "readOnly");

  // One class per tag, so that `instanceof` and property descriptors behave.
  const define = (name, tags) => {
    const C = class extends Element {};
    Object.defineProperty(C, "name", { value: name });
    for (const t of tags) tagClasses.set(t, C);
    g[name] = C;
    return C;
  };
  const Input = define("HTMLInputElement", ["input"]);
  const TextArea = define("HTMLTextAreaElement", ["textarea"]);
  const Select = define("HTMLSelectElement", ["select"]);
  const Option = define("HTMLOptionElement", ["option"]);
  const Form = define("HTMLFormElement", ["form"]);
  for (const [name, tags] of [
    ["HTMLAnchorElement", ["a"]], ["HTMLButtonElement", ["button"]], ["HTMLDivElement", ["div"]],
    ["HTMLSpanElement", ["span"]], ["HTMLImageElement", ["img"]], ["HTMLIFrameElement", ["iframe"]],
    ["HTMLScriptElement", ["script"]], ["HTMLStyleElement", ["style"]], ["HTMLLinkElement", ["link"]],
    ["HTMLCanvasElement", ["canvas"]], ["HTMLVideoElement", ["video"]], ["HTMLAudioElement", ["audio"]],
    ["HTMLLabelElement", ["label"]], ["HTMLUListElement", ["ul"]], ["HTMLLIElement", ["li"]],
    ["HTMLParagraphElement", ["p"]], ["HTMLTableElement", ["table"]], ["HTMLBodyElement", ["body"]],
    ["HTMLHeadElement", ["head"]], ["HTMLHtmlElement", ["html"]], ["HTMLTemplateElement", ["template"]],
    ["HTMLDialogElement", ["dialog"]], ["HTMLSlotElement", ["slot"]], ["HTMLMetaElement", ["meta"]],
    ["HTMLTableSectionElement", ["thead", "tbody", "tfoot"]], ["HTMLTableRowElement", ["tr"]],
    ["HTMLTableCellElement", ["td", "th"]], ["HTMLDetailsElement", ["details"]],
  ]) define(name, tags);
  // Only on their own elements: on every element they would swallow the
  // methods and fields that custom elements give these names (Polymer's `async`).
  flag(g.HTMLScriptElement.prototype, "async");
  flag(g.HTMLScriptElement.prototype, "defer");
  flag(g.HTMLDialogElement.prototype, "open");
  flag(g.HTMLDetailsElement.prototype, "open");
  reflect(g.HTMLMetaElement.prototype, "content", "content");
  // Custom elements. `HTMLElement` shares the prototype of `Element`, so that
  // every element is an instance of it, and is what custom classes extend: its
  // constructor hands them the element being upgraded, or makes one.
  const definitions = new Map();  // name -> { cls, observed }
  const definedNames = new Map(); // cls -> name
  const awaited = new Map();      // name -> resolvers of whenDefined
  const constructing = [];
  const upgraded = new WeakSet();
  const inDocument = new WeakSet();
  g.HTMLElement = function HTMLElement() {
    const cls = new.target;
    if (!cls) throw new TypeError("Illegal constructor");
    const waiting = constructing.at(-1);
    if (waiting && definitions.get(waiting.localName)?.cls === cls) {
      Object.setPrototypeOf(waiting, cls.prototype);
      return waiting;
    }
    const name = definedNames.get(cls);
    if (!name) throw new TypeError("Illegal constructor");
    const h = __create(name, "");
    const element = Reflect.construct(Element, [h], cls);
    nodes.set(h, element);
    upgraded.add(element);
    return element;
  };
  g.HTMLElement.prototype = Element.prototype;
  Object.setPrototypeOf(g.HTMLElement, Element);

  function upgrade(element) {
    const definition = definitions.get(element.localName);
    if (!definition || upgraded.has(element)) return;
    upgraded.add(element);
    constructing.push(element);
    try { new definition.cls(); } catch (e) { report(e); } finally { constructing.pop(); }
    for (const name of definition.observed)
      if (element.hasAttribute(name))
        safe(element.attributeChangedCallback, element, name, null, element.getAttribute(name), null);
  }
  // The custom elements of a tree, its root first.
  const customIn = (node) => {
    if (!definitions.size || !node || node.nodeType === 3 || node.nodeType === 8) return [];
    const found = node.querySelectorAll ? node.querySelectorAll([...definitions.keys()].join()) : [];
    return node.nodeType === 1 && definitions.has(node.localName) ? [node, ...found] : found;
  };
  function connect(list) {
    for (const element of list) {
      if (!element.isConnected || inDocument.has(element)) continue;
      upgrade(element);
      inDocument.add(element);
      safe(element.connectedCallback, element);
    }
  }
  function disconnect(list) {
    for (const element of list) {
      if (!inDocument.delete(element)) continue;
      safe(element.disconnectedCallback, element);
    }
  }
  const safeCallback = (element, name, before, after) => {
    if (upgraded.has(element) && definitions.get(element.localName)?.observed.includes(name))
      safe(element.attributeChangedCallback, element, name, before, after, null);
  };
  // A prototype of its own: polyfills replace `define` there.
  g.CustomElementRegistry = function CustomElementRegistry() { throw new TypeError("Illegal constructor"); };
  g.CustomElementRegistry.prototype = {
    define(name, cls) {
      name = String(name);
      if (!name.includes("-")) throw new SyntaxError("Not a custom element name: " + name);
      if (definitions.has(name) || definedNames.has(cls)) throw new Error("Already defined: " + name);
      definitions.set(name, { cls, observed: [...(cls.observedAttributes || [])] });
      definedNames.set(cls, name);
      connect(document.querySelectorAll(name));
      awaited.get(name)?.forEach((resolve) => resolve(cls));
      awaited.delete(name);
    },
    get: (name) => definitions.get(name)?.cls,
    getName: (cls) => definedNames.get(cls) ?? null,
    whenDefined(name) {
      const definition = definitions.get(name);
      if (definition) return Promise.resolve(definition.cls);
      return new Promise((resolve) => awaited.set(name, [...(awaited.get(name) || []), resolve]));
    },
    upgrade(root) { customIn(root).forEach(upgrade); },
  };
  g.customElements = Object.create(g.CustomElementRegistry.prototype);
  g.HTMLMediaElement = g.HTMLVideoElement;
  Object.defineProperty(g.HTMLTemplateElement.prototype, "content",
    { get() { return wrap(__template(this._h)); }, configurable: true });
  // Interfaces that scripts patch or test with `instanceof`, one per name.
  for (const name of ("Area Base BR Data DataList Details Directory DList Embed FieldSet Font FrameSet Frame " +
      "Heading HR Legend Map Marquee Menu Meter Mod OList Object OptGroup Output Param Picture Pre Progress " +
      "Quote Source TableCaption TableCell TableCol TableRow TableSection Time Title Track Unknown").split(" "))
    if (!g["HTML" + name + "Element"]) g["HTML" + name + "Element"] = class extends Element {};
  for (const [name, parent] of [["ShadowRoot", DocumentFragment], ["CDATASection", Text],
      ["ProcessingInstruction", CharacterData], ["DocumentType", Node], ["Attr", Node],
      ["MathMLElement", Element]])
    if (!g[name]) g[name] = class extends parent {};
  // These two can be built by scripts. Adopted style sheets are kept, not applied.
  g.Range = function Range() { return document.createRange(); };
  g.CSSStyleSheet = class CSSStyleSheet {
    constructor() { this.cssRules = []; this.disabled = false; }
    get rules() { return this.cssRules; }
    insertRule(text, index = 0) { this.cssRules.splice(index, 0, { cssText: String(text) }); return index; }
    deleteRule(index) { this.cssRules.splice(index, 1); }
    replaceSync(text) { this.cssRules = [{ cssText: String(text) }]; }
    replace(text) { this.replaceSync(text); return Promise.resolve(this); }
  };
  for (const name of ["StaticRange", "Selection", "NamedNodeMap", "DOMTokenList", "CSSStyleDeclaration",
      "StyleSheet", "CSSRule", "Navigator", "Screen", "Location", "History", "Performance"])
    if (!g[name]) g[name] = function () { throw new TypeError("Illegal constructor"); };
  g.SVGSVGElement = class extends Element {
    static [Symbol.hasInstance](x) { return x instanceof g.SVGElement && x.localName === "svg"; }
  };
  g.SVGElement = class extends Element {
    static [Symbol.hasInstance](x) { return x instanceof Element && x.namespaceURI === NAMESPACES.svg; }
  };

  const accessor = (proto, prop, get, set) => Object.defineProperty(proto, prop, { get, set, configurable: true });
  const setValue = function (v) { __setValue(this._h, String(v ?? "")); };
  accessor(Input.prototype, "value", function () {
    return __value(this._h) ?? this.getAttribute("value")
      ?? (this.type === "checkbox" || this.type === "radio" ? "on" : "");
  }, setValue);
  accessor(Input.prototype, "checked", function () { return __checked(this._h) ?? this.hasAttribute("checked"); },
           function (v) { __setChecked(this._h, !!v); });
  Input.prototype.select = TextArea.prototype.select = function () {};
  Input.prototype.setSelectionRange = TextArea.prototype.setSelectionRange = function () {};
  accessor(TextArea.prototype, "value", function () { return __value(this._h) ?? this.textContent; },
           function (v) { __setValue(this._h, String(v ?? "")); this.textContent = v; });
  for (const C of [Input, TextArea, Select]) accessor(C.prototype, "defaultValue",
    function () { return this.getAttribute("value") ?? ""; }, function (v) { this.setAttribute("value", v); });
  accessor(Select.prototype, "options", function () { return this.querySelectorAll("option"); });
  accessor(Select.prototype, "selectedIndex",
    function () { const o = this.options; const i = o.findIndex((x) => x.selected); return i < 0 && o.length ? 0 : i; },
    function (i) { this.options.forEach((o, n) => (o.selected = n === i)); });
  accessor(Select.prototype, "value",
    function () { return this.options[this.selectedIndex]?.value ?? ""; },
    function (v) { this.options.forEach((o) => (o.selected = o.value === String(v))); });
  accessor(Option.prototype, "value", function () { return this.getAttribute("value") ?? this.textContent; },
           function (v) { this.setAttribute("value", v); });
  flag(Option.prototype, "selected");
  accessor(Element.prototype, "value", function () { return this.getAttribute("value") ?? ""; },
           function (v) { this.setAttribute("value", v ?? ""); });
  accessor(Form.prototype, "elements", function () {
    const list = this.querySelectorAll("input,select,textarea,button");
    list.namedItem = (name) => controls(list, name) ?? null;
    for (const control of list) {
      const name = control.getAttribute("name") || control.getAttribute("id");
      if (name && !(name in list)) list[name] = control;
    }
    return list;
  });
  Form.prototype.reset = function () {
    for (const el of this.elements) if (el.localName === "input" || el.localName === "textarea")
      el.value = el.getAttribute("value") ?? "";
  };
  Form.prototype.submit = Form.prototype.requestSubmit = function (submitter) {
    const event = new Event("submit", { bubbles: true, cancelable: true });
    Object.defineProperty(event, "submitter", { value: submitter ?? null });
    if (!this.dispatchEvent(event)) return;
    const method = (this.getAttribute("method") || "get").toLowerCase();
    if (method !== "get" && method !== "post") return;
    const data = new URLSearchParams();
    for (const el of this.elements)
      if (el.name && !el.disabled && !((el.type === "checkbox" || el.type === "radio") && !el.checked))
        data.append(el.name, el.value);
    const action = this.getAttribute("action") || location.href;
    if (method === "post") __submit(action, String(data));
    else __navigate(action.split("?")[0] + "?" + data);
  };

  // `"onclick" in element` is how libraries detect events.
  const EVENTS = ("abort animationend animationiteration animationstart beforeinput blur cancel change click close " +
    "compositionend compositionstart compositionupdate contextmenu copy cut dblclick drag dragend dragenter " +
    "dragleave dragover dragstart drop error focus focusin focusout input invalid keydown keypress keyup load " +
    "mousedown mouseenter mouseleave mousemove mouseout mouseover mouseup paste pointercancel pointerdown " +
    "pointerenter pointerleave pointermove pointerout pointerover pointerup reset resize scroll select " +
    "selectionchange submit toggle touchcancel touchend touchmove touchstart transitionend wheel " +
    "popstate hashchange message beforeunload unload readystatechange").split(" ");
  for (const type of EVENTS)
    Object.defineProperty(EventTarget.prototype, "on" + type, { value: null, writable: true, configurable: true });

  // A `<script>` added by another script (how bundlers load their chunks).
  const started_ = new WeakSet();
  // Bundlers wait for `load` on the stylesheets and preloads they add, before
  // running the chunk that needs them. The engine applies the sheet by itself.
  const linked = new WeakSet();
  function startLink(el) {
    const rel = (el.getAttribute("rel") || "").toLowerCase();
    if (linked.has(el) || !el.isConnected || !/\b(stylesheet|preload|modulepreload|prefetch)\b/.test(rel)) return;
    linked.add(el);
    setTimeout(() => el.dispatchEvent(new Event("load")), 0);
  }

  function startScript(el) {
    if (!el.isConnected || started_.has(el)) return;
    const type = (el.getAttribute("type") || "").toLowerCase();
    if (!["", "text/javascript", "application/javascript", "module"].includes(type)) return;
    const src = el.getAttribute("src");
    if (src === null && !el.textContent) return;
    started_.add(el);
    Promise.resolve().then(() => {
      try {
        __runScript(el._h, src, src === null ? el.textContent : "", type === "module", el.nonce || el.getAttribute("nonce"));
        if (src !== null) el.dispatchEvent(new Event("load"));
      } catch (e) {
        report(e);
        el.dispatchEvent(new Event("error"));
      }
    });
  }

  const NodeFilter = {
    FILTER_ACCEPT: 1, FILTER_REJECT: 2, FILTER_SKIP: 3, SHOW_ALL: 0xffffffff, SHOW_ELEMENT: 1,
    SHOW_ATTRIBUTE: 2, SHOW_TEXT: 4, SHOW_CDATA_SECTION: 8, SHOW_PROCESSING_INSTRUCTION: 64,
    SHOW_COMMENT: 128, SHOW_DOCUMENT: 256, SHOW_DOCUMENT_TYPE: 512, SHOW_DOCUMENT_FRAGMENT: 1024,
  };
  g.NodeFilter = NodeFilter;
  class Traversal {
    constructor(root, show = NodeFilter.SHOW_ALL, filter = null) {
      this.root = root;
      this.whatToShow = show >>> 0;
      this.filter = filter;
    }
    _test(node) {
      if (!(this.whatToShow & (1 << (node.nodeType - 1)))) return NodeFilter.FILTER_SKIP;
      const f = this.filter;
      if (!f) return NodeFilter.FILTER_ACCEPT;
      return typeof f === "function" ? f(node) : f.acceptNode(node);
    }
  }
  class TreeWalker extends Traversal {
    constructor(root, show, filter) { super(root, show, filter); this.currentNode = root; }
    parentNode() {
      let n = this.currentNode;
      while (n && n !== this.root) {
        n = n.parentNode;
        if (n && this._test(n) === 1) return (this.currentNode = n);
      }
      return null;
    }
    // First (or last) child, looking inside skipped nodes.
    _inside(first) {
      const child = (n) => (first ? n.firstChild : n.lastChild);
      const next = (n) => (first ? n.nextSibling : n.previousSibling);
      let n = child(this.currentNode);
      while (n) {
        const result = this._test(n);
        if (result === 1) return (this.currentNode = n);
        if (result === 3 && child(n)) { n = child(n); continue; }
        while (n) {
          if (next(n)) { n = next(n); break; }
          const parent = n.parentNode;
          if (!parent || parent === this.root || parent === this.currentNode) return null;
          n = parent;
        }
      }
      return null;
    }
    firstChild() { return this._inside(true); }
    lastChild() { return this._inside(false); }
    _beside(forward) {
      const child = (n) => (forward ? n.firstChild : n.lastChild);
      const next = (n) => (forward ? n.nextSibling : n.previousSibling);
      let n = this.currentNode;
      if (n === this.root) return null;
      for (;;) {
        let sibling = next(n);
        while (sibling) {
          n = sibling;
          const result = this._test(n);
          if (result === 1) return (this.currentNode = n);
          sibling = child(n);
          if (result === 2 || !sibling) sibling = next(n);
        }
        n = n.parentNode;
        if (!n || n === this.root || this._test(n) === 1) return null;
      }
    }
    nextSibling() { return this._beside(true); }
    previousSibling() { return this._beside(false); }
    nextNode() {
      let n = this.currentNode, result = 1;
      for (;;) {
        while (result !== 2 && n.firstChild) {
          n = n.firstChild;
          result = this._test(n);
          if (result === 1) return (this.currentNode = n);
        }
        let t = n;
        for (;;) {
          if (!t || t === this.root) return null;
          if (t.nextSibling) { n = t.nextSibling; break; }
          t = t.parentNode;
        }
        result = this._test(n);
        if (result === 1) return (this.currentNode = n);
      }
    }
    previousNode() {
      let n = this.currentNode;
      while (n !== this.root) {
        let sibling = n.previousSibling;
        while (sibling) {
          n = sibling;
          let result = this._test(n);
          while (result !== 2 && n.lastChild) {
            n = n.lastChild;
            result = this._test(n);
          }
          if (result === 1) return (this.currentNode = n);
          sibling = n.previousSibling;
        }
        if (n === this.root || !n.parentNode) return null;
        n = n.parentNode;
        if (this._test(n) === 1) return (this.currentNode = n);
      }
      return null;
    }
  }
  class NodeIterator extends Traversal {
    constructor(root, show, filter) { super(root, show, filter); this.referenceNode = root; this._before = true; }
    _step(forward) {
      const all = [];
      const walk = (n) => { all.push(n); n.childNodes.forEach(walk); };
      walk(this.root);
      let i = all.indexOf(this.referenceNode), before = this._before;
      for (;;) {
        if (forward) before ? (before = false) : i++;
        else before ? i-- : (before = true);
        if (i < 0 || i >= all.length) return null;
        if (this._test(all[i]) === 1) break;
      }
      this._before = before;
      return (this.referenceNode = all[i]);
    }
    nextNode() { return this._step(true); }
    previousNode() { return this._step(false); }
    detach() {}
  }
  g.TreeWalker = TreeWalker;
  g.NodeIterator = NodeIterator;

  const root = () => wrap(__root());
  const document = new (class Document extends Node {
    // A node with no handle: what is in it is the root element.
    get ownerDocument() { return null; }
    get parentNode() { return null; }
    get parentElement() { return null; }
    get childNodes() { return [root()]; }
    get children() { return [root()]; }
    get firstChild() { return root(); }
    get lastChild() { return root(); }
    get firstElementChild() { return root(); }
    get lastElementChild() { return root(); }
    get nextSibling() { return null; }
    get previousSibling() { return null; }
    get isConnected() { return true; }
    get textContent() { return null; }
    set textContent(v) {}
    hasChildNodes() { return true; }
    getRootNode() { return this; }
    // The handle of the root node: scripts call the getters of Node on it too.
    constructor() { super(__document()); this._key = "document"; nodes.set(this._h, this); this.readyState = "loading"; this._focus = null; }
    get nodeType() { return 9; }
    get nodeName() { return "#document"; }
    get documentElement() { return root(); }
    get scrollingElement() { return root(); }
    get head() { return root().querySelector("head"); }
    get body() { return root().querySelector("body"); }
    get childNodes() { return [root()]; }
    get children() { return [root()]; }
    get firstChild() { return root(); }
    get parentNode() { return null; }
    get ownerDocument() { return null; }
    get isConnected() { return true; }
    get defaultView() { return g; }
    get activeElement() { return this._focus?.isConnected ? this._focus : this.body; }
    get currentScript() { const h = __currentScript(); return h === null || h === undefined ? null : wrap(h); }
    get scripts() { return this.querySelectorAll("script"); }
    get links() { return this.querySelectorAll("a[href]"); }
    get forms() { return this.querySelectorAll("form"); }
    get images() { return this.querySelectorAll("img"); }
    get styleSheets() { return []; }
    get baseURI() { return __base(); }
    get URL() { return location.href; }
    get documentURI() { return location.href; }
    get domain() { return location.hostname; }
    get title() { return root().querySelector("title")?.textContent || ""; }
    set title(v) {
      let t = root().querySelector("title");
      if (!t) this.head?.appendChild((t = this.createElement("title")));
      if (t) t.textContent = v;
    }
    createElement(t) {
      const element = wrap(__create(String(t), ""));
      if (definitions.has(element.localName)) upgrade(element);
      return element;
    }
    createElementNS(ns, t) {
      return wrap(__create(String(t).replace(/^\w+:/, ""), ns === NAMESPACES.svg ? "svg" : ns === NAMESPACES.math ? "math" : ""));
    }
    createTextNode(t) { return wrap(__text(String(t))); }
    createComment(t) { return wrap(__comment(String(t))); }
    createDocumentFragment() { return wrap(__create("kyanite-fragment", "")); }
    createEvent() { return new Event(""); }
    createRange() {
      return { setStart() {}, setEnd() {}, collapse() {}, selectNodeContents() {},
               getBoundingClientRect: () => ({ x: 0, y: 0, width: 0, height: 0, top: 0, left: 0, right: 0, bottom: 0 }),
               getClientRects: () => [],
               createContextualFragment(html) {
                 const box = document.createElement("div"), f = document.createDocumentFragment();
                 box.innerHTML = String(html);
                 f.append(...box.childNodes);
                 return f;
               } };
    }
    createTreeWalker(root, show, filter) { return new TreeWalker(root, show, filter); }
    createNodeIterator(root, show, filter) { return new NodeIterator(root, show, filter); }
    // Unlike a clone of template content, what comes into the document is
    // upgraded at once: scripts set properties on it before attaching it.
    importNode(node, deep) {
      const copy = node.cloneNode(deep);
      g.customElements.upgrade(copy);
      return copy;
    }
    adoptNode(node) { node.remove(); return node; }
    getElementById(id) { return root().querySelector("#" + escapeId(id)); }
    getElementsByName(n) { return this.querySelectorAll('[name="' + String(n).replace(/["\\]/g, "\\$&") + '"]'); }
    querySelectorAll(s) { const r = root(); return r.matches(s) ? [r, ...r.querySelectorAll(s)] : r.querySelectorAll(s); }
    querySelector(s) { const r = root(); return r.matches(s) ? r : r.querySelector(s); }
    getElementsByTagName(t) { return this.querySelectorAll(t); }
    getElementsByClassName(c) { return root().getElementsByClassName(c); }
    appendChild(c) { return root().appendChild(c); }
    contains(n) { return n === this || root().contains(n); }
    getSelection() { return g.getSelection(); }
    hasFocus() { return true; }
    write(html) { this.body?.insertAdjacentHTML("beforeend", String(html)); }
    execCommand() { return false; }
    elementFromPoint() { return null; }
    get location() { return location; }
    set location(v) { __navigate(String(v)); }
  })();
  g.document = document;
  const all = {};
  Object.defineProperties(all, {
    length: { get: () => document.getElementsByTagName("*").length },
    item: { value: (i) => document.getElementsByTagName("*")[i] ?? null },
  });
  __htmlDda(all);
  Object.defineProperty(document, "all", { get: () => all, configurable: true });
  g.Document = g.HTMLDocument = document.constructor;
  for (const [name, value] of Object.entries({ referrer: "", visibilityState: "visible", hidden: false,
                                                characterSet: "UTF-8", compatMode: "CSS1Compat" }))
    Object.defineProperty(document, name, { value, enumerable: true });

  // The window is the global object itself.
  const win = g;
  // Called both as `window.addEventListener(...)` and bare, where there is no `this`.
  for (const method of ["addEventListener", "removeEventListener", "_fire"]) {
    const shared = EventTarget.prototype[method];
    const value = function (...args) { return shared.apply(this ?? g, args); };
    Object.defineProperty(g, method, { value, writable: true, configurable: true });
  }
  Object.defineProperty(g, "_key", { value: "window" });
  g.dispatchEvent = (e) => run([win], e);
  g.window = g.self = g.top = g.parent = g.frames = g;
  // As in browsers: window -> Window.prototype -> EventTarget.prototype.
  g.Window = function Window() { throw new TypeError("Illegal constructor"); };
  g.Window.prototype = Object.create(EventTarget.prototype,
    { constructor: { value: g.Window, writable: true, configurable: true } });
  Object.setPrototypeOf(g, g.Window.prototype);

  // The address. `history.pushState` changes it without loading anything.
  let address = __href;
  const parse = () => __url(address, null) || [address, "", "", "", "/", "", "", "null"];
  const location = {
    get href() { return address; },
    set href(v) { visit(v); },
    get protocol() { return parse()[1]; },
    get hostname() { return parse()[2]; },
    get port() { return parse()[3]; },
    get host() { const p = parse(); return p[3] ? p[2] + ":" + p[3] : p[2]; },
    get pathname() { return parse()[4]; },
    get search() { return parse()[5]; },
    get hash() { return parse()[6]; },
    set hash(v) { visit("#" + String(v).replace(/^#/, "")); },
    get origin() { return parse()[7]; },
    assign: (v) => visit(v),
    replace: (v) => visit(v, true),
    reload: () => __navigate(address),
    toString: () => address,
  };
  Object.defineProperty(g, "location", { get: () => location, set: (v) => visit(v) });
  // The browser owns the history of the tab; the page keeps the state of its
  // own entries, under the key it gave each one.
  const states = new Map([[0, null]]);
  let key = 0, last = 0, length = 1;
  function move(state, url, replace) {
    address = url;
    if (!replace) { key = ++last; length++; }
    states.set(key, state);
    __history(address, key, !!replace);
  }
  const fragmentEvents = (before, state) => {
    run([win], new PopStateEvent("popstate", { state }));
    if (before.split("#")[1] !== address.split("#")[1])
      run([win], new HashChangeEvent("hashchange", { oldURL: before, newURL: address }));
  };
  // Goes to a fragment of this page without loading; anything else is a load.
  function fragment(to, replace) {
    const next = __url(String(to), address)?.[0];
    if (!next || !next.includes("#") || next.split("#")[0] !== address.split("#")[0]) return false;
    if (next === address) return true;
    const before = address;
    move(null, next, replace);
    Promise.resolve().then(() => fragmentEvents(before, null));
    return true;
  }
  function visit(to, replace) {
    if (!fragment(to, replace)) __navigate(__url(String(to), address)?.[0] ?? String(to));
  }
  const sameOrigin = (url) => {
    if (url === undefined || url === null) return address;
    const next = __url(String(url), address);
    if (!next || next[7] !== location.origin) throw new Error("history: the address must keep the origin");
    return next[0];
  };
  g.history = {
    scrollRestoration: "auto",
    get length() { return length; },
    get state() { return states.get(key) ?? null; },
    pushState(state, _, url) { move(state, sameOrigin(url), false); },
    replaceState(state, _, url) { move(state, sameOrigin(url), true); },
    go(n = 0) { if (n) __go(Math.trunc(n)); else __navigate(address); },
    back() { this.go(-1); },
    forward() { this.go(1); },
  };
  // The user, or `history.go`, came back to an entry of this page.
  g.__traverse = (url, to) => {
    const before = address;
    address = url;
    key = to;
    fragmentEvents(before, states.get(to) ?? null);
  };
  g.navigator = {
    userAgent: "Mozilla/5.0 (X11; Linux x86_64; rv:162.0) Gecko/20100101 Firefox/162.0",
    appName: "Netscape", appVersion: "5.0 (X11)", platform: "Linux x86_64", oscpu: "Linux x86_64", vendor: "", product: "Gecko",
    language: "en-US", languages: ["en-US", "en"], onLine: true, cookieEnabled: true,
    hardwareConcurrency: 2, maxTouchPoints: 0, doNotTrack: null,
    // Writing goes to the system's clipboard. Reading is refused: a page could take passwords from it.
    clipboard: {
      writeText: (text) => { __copy(String(text)); return Promise.resolve(); },
      readText: () => Promise.reject(new DOMException("Reading the clipboard is not allowed; paste with Ctrl+V", "NotAllowedError")),
    },
    sendBeacon: () => false,
  };

  const show = (x) => {
    if (typeof x === "string") return x;
    // With the stack, so that the log says where a caught error came from.
    if (x instanceof Error) return x.stack ? String(x) + "\n" + x.stack : String(x);
    try { return JSON.stringify(x) ?? String(x); } catch { return String(x); }
  };
  g.console = {};
  for (const level of ["log", "info", "warn", "error", "debug"])
    g.console[level] = (...a) => __log(level, a.map(show).join(" "));
  g.alert = (m = "") => { __log("alert", show(m)); __dialog(0, show(m), ""); };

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
      // Text as the callback is `eval`: a page's policy may refuse it.
      if (typeof t.fn === "function") safe(t.fn, g, ...t.args);
      else try { Function(String(t.fn)).call(g); } catch (e) { report(e); }
    }
  };

  // fetch: same origin, or other origins that allow it (CORS), without cookies
  class Headers {
    constructor(init) {
      this._m = new Map();
      if (init instanceof Headers) init._m.forEach((v, k) => this._m.set(k, v));
      else if (Array.isArray(init)) init.forEach(([k, v]) => this.append(k, v));
      else if (init) Object.entries(init).forEach(([k, v]) => this.append(k, v));
    }
    append(k, v) { k = String(k).toLowerCase(); this._m.set(k, this._m.has(k) ? this._m.get(k) + ", " + v : String(v)); }
    set(k, v) { this._m.set(String(k).toLowerCase(), String(v)); }
    get(k) { return this._m.get(String(k).toLowerCase()) ?? null; }
    has(k) { return this._m.has(String(k).toLowerCase()); }
    delete(k) { this._m.delete(String(k).toLowerCase()); }
    forEach(f) { this._m.forEach((v, k) => f(v, k, this)); }
    entries() { return this._m.entries(); }
    [Symbol.iterator]() { return this._m.entries(); }
  }
  const viewOf = (data) => data instanceof ArrayBuffer ? new Uint8Array(data)
    : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  const multipart = (form) => {
    const boundary = "----KyaniteFormBoundary" + Math.random().toString(36).slice(2, 12);
    const quote = (t) => String(t).replace(/\r/g, "%0D").replace(/\n/g, "%0A").replace(/"/g, "%22");
    const parts = [];
    for (const [name, value, filename] of form._l) {
      const file = g.Blob && value instanceof g.Blob;
      let head = "--" + boundary + "\r\nContent-Disposition: form-data; name=\"" + quote(name) + "\"";
      if (file) head += "; filename=\"" + quote(filename ?? value.name ?? "blob") + "\"\r\nContent-Type: "
        + (value.type || "application/octet-stream");
      parts.push(__utf8Encode(head + "\r\n\r\n"), file ? value._bytes : __utf8Encode(String(value).toWellFormed()),
        __utf8Encode("\r\n"));
    }
    parts.push(__utf8Encode("--" + boundary + "--\r\n"));
    const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
    parts.reduce((at, p) => (all.set(p, at), at + p.length), 0);
    return [all, "multipart/form-data; boundary=" + boundary];
  };
  // What a request or response carries: its bytes and the type they imply.
  const extract = (body) => {
    if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) return [viewOf(body).slice(), null];
    if (g.Blob && body instanceof g.Blob) return [body._bytes, body.type || null];
    if (body instanceof URLSearchParams)
      return [__utf8Encode(String(body).toWellFormed()), "application/x-www-form-urlencoded;charset=UTF-8"];
    if (g.FormData && body instanceof g.FormData) return multipart(body);
    return [__utf8Encode(String(body).toWellFormed()), "text/plain;charset=UTF-8"];
  };
  class Body {
    _init(body, headers) {
      this.bodyUsed = false;
      this._stream = typeof body?.getReader === "function" ? body : null;
      this._bytes = null;
      if (body === null || body === undefined || this._stream) return;
      const [bytes, type] = extract(body);
      this._bytes = bytes;
      if (type && !headers.has("content-type")) headers.set("content-type", type);
    }
    get body() {
      const bytes = this._bytes;
      if (!this._stream && bytes?.length && g.ReadableStream)
        this._stream = new ReadableStream({ start(c) { c.enqueue(bytes.slice()); c.close(); } });
      return this._stream;
    }
    async _read() {
      this.bodyUsed = true;
      if (this._bytes || !this._stream) return this._bytes ?? new Uint8Array(0);
      const chunks = [];
      for await (const chunk of this._stream)
        chunks.push(typeof chunk === "string" ? __utf8Encode(chunk) : viewOf(chunk).slice());
      const all = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
      chunks.reduce((at, c) => (all.set(c, at), at + c.length), 0);
      return (this._bytes = all);
    }
    text() { return this._read().then((b) => new TextDecoder().decode(b)); }
    json() { return this.text().then(JSON.parse); }
    arrayBuffer() { return this._read().then((b) => b.slice().buffer); }
    bytes() { return this._read().then((b) => b.slice()); }
    blob() {
      return this._read().then((b) => new g.Blob([b], { type: this.headers.get("content-type") ?? "" }));
    }
    async formData() {
      const form = new g.FormData();
      for (const [k, v] of new URLSearchParams(await this.text())) form.append(k, v);
      return form;
    }
    _copyBody(from) {
      this._bytes = from._bytes;
      this._stream = null;
      if (!from._bytes && from._stream) [from._stream, this._stream] = from._stream.tee?.() ?? [from._stream, null];
    }
  }
  class Response extends Body {
    constructor(body = null, init = {}) {
      super();
      this.status = init.status ?? 200;
      this.statusText = init.statusText ?? "";
      this.ok = this.status >= 200 && this.status < 300;
      this.headers = new Headers(init.headers);
      this.url = init.url ?? "";
      this.type = "basic";
      this.redirected = false;
      this._init(body, this.headers);
    }
    static json(data, init = {}) {
      const headers = new Headers(init.headers);
      if (!headers.has("content-type")) headers.set("content-type", "application/json");
      return new Response(JSON.stringify(data), { ...init, headers });
    }
    clone() {
      const copy = new Response(null, this);
      copy._copyBody(this);
      return copy;
    }
  }
  class Request extends Body {
    constructor(input, init = {}) {
      super();
      const from = input instanceof Request ? input : null;
      this.url = from?.url ?? (__url(String(input), __base())?.[0] ?? String(input));
      this.method = String(init.method ?? from?.method ?? "GET").toUpperCase();
      this.headers = new Headers(init.headers ?? from?.headers);
      this.signal = init.signal ?? from?.signal ?? null;
      if (init.body === undefined && from) { this.bodyUsed = false; this._copyBody(from); }
      else this._init(init.body, this.headers);
    }
    clone() { return new Request(this); }
  }
  class AbortSignal extends EventTarget {
    constructor() { super(); this.aborted = false; this.reason = undefined; }
    throwIfAborted() { if (this.aborted) throw this.reason; }
    static timeout(ms) { const c = new AbortController(); setTimeout(() => c.abort(), ms); return c.signal; }
  }
  class AbortController {
    constructor() { this.signal = new AbortSignal(); }
    abort(reason) {
      const s = this.signal;
      if (s.aborted) return;
      s.aborted = true;
      s.reason = reason ?? Object.assign(new Error("The operation was aborted"), { name: "AbortError" });
      s.dispatchEvent(new Event("abort"));
    }
  }
  Object.assign(g, { Headers, Response, Request, AbortController, AbortSignal });

  const pending = new Map();
  let requestId = 1;
  g.__setFetchIds = (first) => { requestId = first; };
  g.fetch = (input, init = {}) => new Promise((resolve, reject) => {
    const request = new Request(input, init);
    if (request.signal?.aborted) return reject(request.signal.reason);
    const id = requestId++;
    pending.set(id, { resolve, reject, url: request.url });
    request.signal?.addEventListener("abort", () => { pending.delete(id); reject(request.signal.reason); });
    const send = (body) => {
      if (!pending.has(id)) return;
      if (!__request(id, request.url, request.method, body, [...request.headers])) {
        pending.delete(id);
        reject(new TypeError("fetch: not allowed: " + request.url));
      }
    };
    // Only a stream has to be waited for.
    if (request._stream && !request._bytes) request._read().then(send, reject);
    else send(request._bytes ?? new Uint8Array(0));
  });
  g.__respond = (id, status, body, headers) => {
    const p = pending.get(id);
    if (!p) return;
    pending.delete(id);
    if (!status) return p.reject(new TypeError("fetch: " + __utf8Decode(body)));
    p.resolve(new Response(body, { status, url: p.url, headers }));
  };

  g.XMLHttpRequest = class XMLHttpRequest extends EventTarget {
    constructor() {
      super();
      this.readyState = 0; this.status = 0; this.statusText = ""; this.responseText = "";
      this.responseType = ""; this.response = ""; this.withCredentials = false; this.timeout = 0;
      this._headers = {}; this._reply = null;
    }
    open(method, url) { this._method = method; this._url = url; this._set(1); }
    setRequestHeader(k, v) { this._headers[k] = v; }
    getResponseHeader(k) { return this._reply?.headers.get(k) ?? null; }
    getAllResponseHeaders() { return this._reply ? [...this._reply.headers].map(([k, v]) => k + ": " + v).join("\r\n") : ""; }
    abort() { this._aborted = true; }
    overrideMimeType(type) { this._mime = String(type); }
    send(body) {
      this._aborted = false;
      fetch(this._url, { method: this._method, headers: this._headers, body }).then(async (r) => {
        if (this._aborted) return;
        const bytes = await r._read();
        this._reply = r; this.status = r.status; this.statusText = r.statusText; this.responseURL = r.url;
        const type = this._mime ?? r.headers.get("content-type") ?? "";
        const charset = /charset=["']?([\w.:-]+)/i.exec(type)?.[1] ?? "utf-8";
        const kind = this.responseType;
        if (kind === "arraybuffer") this.response = bytes.slice().buffer;
        else if (kind === "blob") this.response = new g.Blob([bytes], { type });
        else {
          let text;
          try { text = new TextDecoder(charset).decode(bytes); } catch { text = new TextDecoder().decode(bytes); }
          if (kind === "" || kind === "text") this.response = this.responseText = text;
          else if (kind === "json") { try { this.response = JSON.parse(text); } catch { this.response = null; } }
          else if (kind === "document") this.response = new g.DOMParser().parseFromString(text, "text/html");
        }
        this._set(4);
        this.dispatchEvent(new ProgressEvent("load"));
        this.dispatchEvent(new ProgressEvent("loadend"));
      }).catch(() => {
        this._set(4);
        this.dispatchEvent(new ProgressEvent("error"));
        this.dispatchEvent(new ProgressEvent("loadend"));
      });
    }
    _set(state) { this.readyState = state; this.dispatchEvent(new Event("readystatechange")); }
  };
  Object.assign(g.XMLHttpRequest, { UNSENT: 0, OPENED: 1, HEADERS_RECEIVED: 2, LOADING: 3, DONE: 4 });

  // Web APIs that real sites expect to exist.
  Object.assign(g, { EventTarget, Node, CharacterData, Text, Comment, Element, DocumentFragment });
  g.NodeList = g.HTMLCollection = Array;

  class URLSearchParams {
    constructor(init = "") {
      const decode = (x) => { try { return decodeURIComponent(x.replace(/\+/g, " ")); } catch { return x; } };
      if (typeof init === "string")
        this._l = init.replace(/^\?/, "").split("&").filter(Boolean)
          .map((p) => { const i = p.indexOf("="); return i < 0 ? [decode(p), ""] : [decode(p.slice(0, i)), decode(p.slice(i + 1))]; });
      else
        this._l = (Array.isArray(init) ? init : init instanceof URLSearchParams ? init._l : Object.entries(init))
          .map(([k, v]) => [String(k), String(v)]);
    }
    get(k) { return this._l.find((p) => p[0] === k)?.[1] ?? null; }
    getAll(k) { return this._l.filter((p) => p[0] === k).map((p) => p[1]); }
    has(k) { return this._l.some((p) => p[0] === k); }
    append(k, v) { this._l.push([String(k), String(v)]); }
    delete(k) { this._l = this._l.filter((p) => p[0] !== k); }
    set(k, v) { this.delete(k); this.append(k, v); }
    forEach(f) { this._l.forEach(([k, v]) => f(v, k, this)); }
    entries() { return this._l.map((p) => [...p])[Symbol.iterator](); }
    keys() { return this._l.map((p) => p[0])[Symbol.iterator](); }
    values() { return this._l.map((p) => p[1])[Symbol.iterator](); }
    [Symbol.iterator]() { return this.entries(); }
    toString() { return this._l.map((p) => p.map(encodeURIComponent).join("=")).join("&"); }
  }
  g.URLSearchParams = URLSearchParams;

  g.URL = class URL {
    constructor(input, base) {
      const p = __url(String(input), base === undefined ? null : String(base));
      if (!p) throw new TypeError("Invalid URL");
      [this.href, this.protocol, this.hostname, this.port, this.pathname, this.search, this.hash, this.origin] = p;
      this.host = this.port ? this.hostname + ":" + this.port : this.hostname;
      this.searchParams = new URLSearchParams(this.search);
    }
    toString() { return this.href; }
    toJSON() { return this.href; }
  };

  const cookies = new Map();  // visible to this page's scripts only
  Object.defineProperty(document, "cookie", {
    get: () => __cookieGet() ?? [...cookies].map(([k, v]) => k + "=" + v).join("; "),
    set: (v) => {
      if (__cookieSet(String(v))) return;
      const pair = String(v).split(";")[0], i = pair.indexOf("=");
      if (i > 0) cookies.set(pair.slice(0, i).trim(), pair.slice(i + 1).trim());
    },
  });
  class Observer { observe() {} unobserve() {} disconnect() {} takeRecords() { return []; } }
  g.PerformanceObserver = Observer;
  // Nothing tells scripts about a new layout, so sizes are looked at again a
  // few times, less and less often, after something starts being observed or
  // while they keep changing.
  const resizers = new Set();
  const waits = [16, 100, 400, 1000, 3000, 8000];
  let step = 0, sizeTimer = 0;
  const lookAgain = () => {
    clearTimeout(sizeTimer);
    step = 0;
    sizeTimer = setTimeout(checkSizes, waits[0]);
  };
  function checkSizes() {
    let changed = false;
    for (const observer of resizers) {
      const entries = [];
      for (const [target, last] of observer._sizes) {
        const { width, height } = target.getBoundingClientRect();
        if (last.width === width && last.height === height) continue;
        observer._sizes.set(target, { width, height });
        const box = [{ inlineSize: width, blockSize: height }];
        const contentRect = { x: 0, y: 0, top: 0, left: 0, width, height, right: width, bottom: height };
        entries.push({ target, contentRect, borderBoxSize: box, contentBoxSize: box, devicePixelContentBoxSize: box });
      }
      if (entries.length) {
        changed = true;
        safe(observer._callback, observer, entries, observer);
      }
    }
    // A callback may have observed something new, and set its own timer.
    clearTimeout(sizeTimer);
    step = changed ? 0 : step + 1;
    if (resizers.size && step < waits.length) sizeTimer = setTimeout(checkSizes, waits[step]);
  }
  g.ResizeObserver = class ResizeObserver {
    constructor(callback) { this._callback = callback; this._sizes = new Map(); }
    observe(target) {
      this._sizes.set(target, { width: 0, height: 0 });
      resizers.add(this);
      lookAgain();
    }
    unobserve(target) {
      this._sizes.delete(target);
      if (!this._sizes.size) resizers.delete(this);
    }
    disconnect() { this._sizes.clear(); resizers.delete(this); }
  };
  g.MutationObserver = g.WebKitMutationObserver = class MutationObserver {
    constructor(callback) { this._callback = callback; this._records = []; this._targets = new Map(); }
    observe(target, options = {}) {
      this._targets.set(target, {
        ...options,
        attributes: options.attributes ?? !!(options.attributeFilter || options.attributeOldValue),
        characterData: options.characterData ?? !!options.characterDataOldValue,
      });
      observers.add(this);
    }
    disconnect() { this._targets.clear(); this._records = []; observers.delete(this); }
    takeRecords() { return this._records.splice(0); }
  };
  // Everything counts as visible, so that lazy content appears.
  g.IntersectionObserver = class extends Observer {
    constructor(callback) { super(); this._callback = callback; }
    observe(target) {
      setTimeout(() => safe(this._callback, this,
        [new g.IntersectionObserverEntry(target)], this), 0);
    }
  };
  // Pages look for these two members, and without them bring a polyfill that
  // needs more of the engine than this stand-in does.
  g.IntersectionObserverEntry = class IntersectionObserverEntry {
    constructor(target) { this.target = target; this.boundingClientRect = target.getBoundingClientRect(); }
    get isIntersecting() { return true; }
    get intersectionRect() { return this.boundingClientRect; }
    get rootBounds() { return null; }
    get time() { return performance.now(); }
    get intersectionRatio() { return 1; }
  };
  g.matchMedia = (media) => {
    const q = String(media);
    const min = /min-width:\s*([\d.]+)(px|em|rem)/.exec(q), max = /max-width:\s*([\d.]+)(px|em|rem)/.exec(q);
    const px = (m) => Number(m[1]) * (m[2] === "px" ? 1 : 16);
    const scheme = /prefers-color-scheme:\s*(dark|light)/.exec(q);
    const matches = scheme ? (scheme[1] === "dark") === __dark()
      : !/print|reduce|hover: none|coarse/.test(q) && !!(min || max || /screen|hover|fine/.test(q))
      && (!min || innerWidth >= px(min)) && (!max || innerWidth <= px(max));
    return { media: q, matches, addListener() {}, removeListener() {}, addEventListener() {}, removeEventListener() {} };
  };
  // Read-only, asked property by property. What the engine has no computed
  // value for (shorthands, boxes not styled yet) comes from the inline style.
  const cssName = (name) => name === "cssFloat" ? "float"
    : name.replace(/^(webkit|moz|ms)(?=[A-Z])/, "-$1").replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
  g.getComputedStyle = (el, pseudo) => {
    const value = (name) => pseudo ? ""
      : __computed(el._h, name) ?? el.style?.getPropertyValue(name) ?? "";
    const own = {
      getPropertyValue: (name) => value(String(name).startsWith("--") ? String(name) : String(name).toLowerCase()),
      getPropertyPriority: () => "",
      item: () => "",
      length: 0,
    };
    return new Proxy(own, {
      get: (t, p) => p in t || typeof p !== "string" ? t[p] : value(cssName(p)),
      set: () => true,
    });
  };
  g.getSelection = () => ({ rangeCount: 0, isCollapsed: true, anchorNode: null, focusNode: null,
                            addRange() {}, removeAllRanges() {}, toString: () => "" });
  const started = Date.now();
  g.performance = { now: () => Date.now() - started, timeOrigin: started, mark() {}, measure() {},
                    clearMarks() {}, clearMeasures() {}, getEntriesByType: () => [], getEntriesByName: () => [],
                    timing: { navigationStart: started, responseStart: started, domLoading: started } };
  g.screen = { width: 1280, height: 720, availWidth: 1280, availHeight: 720, colorDepth: 24,
               orientation: { type: "landscape-primary", angle: 0, addEventListener() {} } };
  Object.defineProperties(g, {
    innerWidth: { get: () => __viewport()[0], configurable: true },
    innerHeight: { get: () => __viewport()[1], configurable: true },
  });
  g.devicePixelRatio = 1; g.scrollX = g.scrollY = g.pageXOffset = g.pageYOffset = 0;
  g.scrollTo = g.scrollBy = g.scroll = () => {};
  g.open = (url) => { if (url) __navigate(String(url)); return null; };
  g.close = g.focus = g.blur = g.print = g.stop = () => {};
  g.confirm = (m = "") => __dialog(1, String(m), "") != null;
  g.prompt = (m = "", value = "") => __dialog(2, String(m), String(value)) ?? null;

  g.Image = class Image { constructor() { return document.createElement("img"); } };
  g.MessageChannel = class MessageChannel {
    constructor() {
      const port = () => ({ onmessage: null, start() {}, close() {},
        addEventListener(_, f) { this.onmessage = f; },
        postMessage(data) { const to = this._other; setTimeout(() => to.onmessage?.({ data }), 0); } });
      this.port1 = port(); this.port2 = port();
      this.port1._other = this.port2; this.port2._other = this.port1;
    }
  };
  g.postMessage = (data) => setTimeout(() => run([win], new MessageEvent("message",
    { data, origin: location.origin, source: win })), 0);

  g.TextEncoder = class TextEncoder {
    get encoding() { return "utf-8"; }
    encode(text = "") { return __utf8Encode(String(text).toWellFormed()); }
    encodeInto(text, into) {
      let read = 0, written = 0;
      for (const c of String(text)) {
        const bytes = this.encode(c);
        if (written + bytes.length > into.length) break;
        into.set(bytes, written);
        written += bytes.length;
        read += c.length;
      }
      return { read, written };
    }
  };
  // Labels that browsers read as windows-1252.
  const LATIN = ["latin1", "iso-8859-1", "windows-1252", "ascii", "us-ascii"];
  g.TextDecoder = class TextDecoder {
    constructor(label = "utf-8", options = {}) {
      const name = String(label).trim().toLowerCase();
      this._latin = LATIN.includes(name);
      this._raw = name === "x-user-defined";
      if (!this._latin && !this._raw && !["utf-8", "utf8", "unicode-1-1-utf-8"].includes(name))
        throw new RangeError("TextDecoder: unsupported encoding " + name);
      this.encoding = this._latin ? "windows-1252" : name === "x-user-defined" ? name : "utf-8";
      this.fatal = !!options.fatal;
      this.ignoreBOM = !!options.ignoreBOM;
      this._held = null;
      this._started = false;
    }
    decode(data = new Uint8Array(0), options = {}) {
      let b = data instanceof ArrayBuffer ? new Uint8Array(data)
        : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
      if (this._latin || this._raw) {
        let out = "";
        for (let i = 0; i < b.length; i += 0x8000)
          out += String.fromCharCode.apply(null, this._raw
            ? Array.from(b.subarray(i, i + 0x8000), (c) => c < 128 ? c : 0xf700 + c) : b.subarray(i, i + 0x8000));
        return out;
      }
      if (this._held) {
        const all = new Uint8Array(this._held.length + b.length);
        all.set(this._held);
        all.set(b, this._held.length);
        b = all;
        this._held = null;
      }
      if (options.stream) {
        // A character may be cut in two by the end of a chunk.
        let back = 1;
        while (back <= 3 && back <= b.length && (b[b.length - back] & 0xc0) === 0x80) back++;
        const lead = b[b.length - back];
        const need = lead >= 0xf0 ? 4 : lead >= 0xe0 ? 3 : lead >= 0xc0 ? 2 : 1;
        if (back <= b.length && need > back) {
          this._held = b.slice(b.length - back);
          b = b.subarray(0, b.length - back);
        }
      }
      let text = __utf8Decode(b);
      if (this.fatal && text.includes("\ufffd")) {
        const back = __utf8Encode(text);
        if (back.length !== b.length || back.some((c, i) => c !== b[i])) throw new TypeError("Invalid UTF-8");
      }
      if (!this.ignoreBOM && !this._started && text.charCodeAt(0) === 0xfeff) text = text.slice(1);
      this._started = !!options.stream && (this._started || b.length > 0);
      return text;
    }
  };
  const B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  g.btoa ||= (text) => {
    let out = "", s = String(text);
    for (let i = 0; i < s.length; i += 3) {
      const n = (s.charCodeAt(i) << 16) | ((s.charCodeAt(i + 1) || 0) << 8) | (s.charCodeAt(i + 2) || 0);
      out += B64[n >> 18] + B64[(n >> 12) & 63] + (i + 1 < s.length ? B64[(n >> 6) & 63] : "=")
        + (i + 2 < s.length ? B64[n & 63] : "=");
    }
    return out;
  };
  g.atob ||= (text) => {
    let bits = 0, n = 0, out = "";
    for (const c of String(text).replace(/[\s=]/g, "")) {
      n = ((n << 6) | B64.indexOf(c)) & 0xffffff;
      if ((bits += 6) >= 8) out += String.fromCharCode((n >> (bits -= 8)) & 255);
    }
    return out;
  };
  g.requestIdleCallback = (fn) => setTimeout(() => fn({ didTimeout: false, timeRemaining: () => 10 }), 1);
  g.cancelIdleCallback = (id) => clearTimeout(id);
  g.FormData = class FormData {
    constructor(form) {
      this._l = [];
      for (const el of form?.elements ?? [])
        if (el.name && !el.disabled && !((el.type === "checkbox" || el.type === "radio") && !el.checked))
          this._l.push([el.name, el.value]);
    }
    get(k) { return this._l.find((p) => p[0] === k)?.[1] ?? null; }
    getAll(k) { return this._l.filter((p) => p[0] === k).map((p) => p[1]); }
    has(k) { return this._l.some((p) => p[0] === k); }
    append(k, v, filename) { this._l.push([String(k), v, filename]); }
    set(k, v, filename) { this._l = this._l.filter((p) => p[0] !== k); this.append(k, v, filename); }
    delete(k) { this._l = this._l.filter((p) => p[0] !== k); }
    entries() { return this._l.map(([k, v]) => [k, v])[Symbol.iterator](); }
    forEach(f) { this._l.forEach(([k, v]) => f(v, k, this)); }
    [Symbol.iterator]() { return this.entries(); }
  };
  g.CSS = { supports: () => false, escape: escapeId };

  g.__watch = (promise, name) => promise.catch((e) =>
    __log("error", name + ": " + String(e) + (e && e.stack ? "\n" + e.stack : "")));

  // Events coming from the user
  const KEY_CODES = { Enter: 13, Escape: 27, Backspace: 8, Tab: 9, " ": 32, ArrowLeft: 37, ArrowUp: 38,
                      ArrowRight: 39, ArrowDown: 40, Delete: 46 };
  g.__dispatch = (chain, type, key, bubbles) => {
    const path = chain.map(wrap).filter((n) => n.nodeType === 1);
    if (!path.length) return false;
    path.push(document, win);
    const Kind = type.startsWith("key") ? KeyboardEvent : type === "input" ? InputEvent
      : type.startsWith("mouse") || type.endsWith("click") ? MouseEvent : Event;
    const init = { bubbles, cancelable: true, button: 0, buttons: 0, ctrlKey: false, shiftKey: false,
                   altKey: false, metaKey: false, detail: type === "dblclick" ? 2 : 1 };
    if (key) {
      const code = KEY_CODES[key] ?? (key.length === 1 ? key.toUpperCase().charCodeAt(0) : 0);
      Object.assign(init, { key, keyCode: code, which: code });
    }
    const event = new Kind(type, init);
    event.isTrusted = true;
    if (type !== "click") return !run(path, event);
    const isToggle = (el) => el && el.localName === "input" && (el.type === "checkbox" || el.type === "radio");
    const target = path[0];
    if (isToggle(target)) {
      // Browsers toggle the box before the click handlers run, and React
      // depends on it. So do it here and keep Blitz from doing it again.
      const was = target.checked;
      // Not through the `checked` setter: React watches it to tell its own
      // changes from the user's.
      __setChecked(target._h, target.type === "radio" ? true : !was);
      if (!run(path, event)) __setChecked(target._h, was);
      else if (was !== target.checked) {
        target.dispatchEvent(new Event("input", { bubbles: true }));
        target.dispatchEvent(new Event("change", { bubbles: true }));
      }
      return true;
    }
    if (!run(path, event)) return true;
    const label = target.closest("label");
    const control = label && (label.htmlFor ? document.getElementById(label.htmlFor) : label.querySelector("input"));
    if (isToggle(control)) { control.click(); return true; }
    followFragment(target);
    return false;
  };
  // A link within the page only scrolls, which the engine does; scripts that
  // route by `#hash` still have to hear about the new address.
  function followFragment(target) {
    const link = target.closest("a[href]");
    if (link && link.getAttribute("target") !== "_blank") fragment(link.getAttribute("href"));
  }
  // Declared, so that `onpopstate = f` works in strict code as in a browser.
  for (const type of ["load", "popstate", "hashchange", "resize", "scroll", "error", "message",
                      "beforeunload", "DOMContentLoaded"])
    if (!("on" + type.toLowerCase() in g)) g["on" + type.toLowerCase()] = null;
  // Old pages use an element's id as a global name. Ids added later by scripts
  // are not covered.
  for (const el of document.querySelectorAll("[id]")) {
    const id = el.getAttribute("id");
    if (!id || id in g) continue;
    Object.defineProperty(g, id, {
      configurable: true,
      get: () => document.getElementById(id) ?? undefined,
      set(value) { Object.defineProperty(g, id, { value, writable: true, configurable: true, enumerable: true }); },
    });
  }
  let xpathLibrary;
  document.evaluate = (expression, context, _resolver, type = 0) => {
    if (!xpathLibrary) new Function("exports", __xpathSource())(xpathLibrary = {});
    const parsed = xpathLibrary.parse(String(expression));
    const options = { node: context ?? document, isHtml: true, allowAnyNamespaceForNoPrefix: true };
    let nodes = [], value;
    if (type === 1) value = parsed.evaluateNumber(options);
    else if (type === 2) value = parsed.evaluateString(options);
    else if (type === 3) value = parsed.evaluateBoolean(options);
    else try { nodes = parsed.select(options); } catch { value = parsed.evaluateString(options); }
    let next = 0;
    return {
      resultType: type || (value === undefined ? 4 : 2),
      numberValue: Number(value), stringValue: String(value ?? ""), booleanValue: Boolean(value),
      singleNodeValue: nodes[0] ?? null, snapshotLength: nodes.length, invalidIteratorState: false,
      snapshotItem: (i) => nodes[i] ?? null, iterateNext: () => nodes[next++] ?? null,
    };
  };
  g.XPathResult = { ANY_TYPE: 0, NUMBER_TYPE: 1, STRING_TYPE: 2, BOOLEAN_TYPE: 3,
    UNORDERED_NODE_ITERATOR_TYPE: 4, ORDERED_NODE_ITERATOR_TYPE: 5, UNORDERED_NODE_SNAPSHOT_TYPE: 6,
    ORDERED_NODE_SNAPSHOT_TYPE: 7, ANY_UNORDERED_NODE_TYPE: 8, FIRST_ORDERED_NODE_TYPE: 9 };

  g.__configure = (userAgent, language, disabled) => {
    navigator.userAgent = userAgent;
    // The other names must tell the same story as the user agent.
    const [os, appVersion, platform] = /Windows/.test(userAgent) ? ["Windows NT 10.0; Win64; x64", "5.0 (Windows)", "Win32"]
      : /Android/.test(userAgent) ? ["Linux aarch64", "5.0 (Android 14)", "Linux aarch64"]
      : ["Linux x86_64", "5.0 (X11)", "Linux x86_64"];
    Object.assign(navigator, { oscpu: os, appVersion, platform });
    navigator.language = language;
    navigator.languages = [language, language.split("-")[0]];
    for (const name of disabled) try { delete g[name]; } catch {}
  };
  g.__mediaEvent = (handle, name, paused, [position, duration, width, height]) => {
    const element = wrap(handle);
    const state = element?.__state;
    if (!state) return;
    if (name !== "error")
      Object.assign(state, { position, duration, width, height, paused, ended: name === "ended", ready: 4 });
    const names = name === "loadedmetadata" ? [name, "durationchange", "loadeddata", "canplay"] : [name];
    for (const event of names) element.dispatchEvent(new g.Event(event));
  };
  g.__resized = () => {
    lookAgain();
    g.dispatchEvent(new g.Event("resize"));
  };
  g.__scrolled = (x, y) => {
    g.scrollX = g.pageXOffset = x;
    g.scrollY = g.pageYOffset = y;
    document.dispatchEvent(new g.Event("scroll", { bubbles: true }));
  };
  // The root's size and position, for scripts, are those of the window.
  const htmlElement = document.documentElement;
  if (htmlElement) Object.defineProperties(htmlElement, {
    clientWidth: { get: () => g.innerWidth, configurable: true },
    clientHeight: { get: () => g.innerHeight, configurable: true },
    scrollLeft: { get: () => g.scrollX, set() {}, configurable: true },
    scrollTop: { get: () => g.scrollY, set() {}, configurable: true },
  });
  g.__loaded = () => {
    document.readyState = "interactive";
    run([document, win], new Event("readystatechange"));
    run([document, win], new Event("DOMContentLoaded", { bubbles: true }));
    document.readyState = "complete";
    run([document, win], new Event("readystatechange"));
    run([win], new Event("load"));
  };
})();
