// What real pages ask for and the two files before this one lack. Where the
// browser cannot do something (camera, WebGL, location) it says so the way a
// browser without permission or hardware would, so pages take their fallback.
(() => {
  "use strict";
  const g = globalThis;
  const { document, navigator, Element, Node, Event } = g;
  const report = g.reportError;
  const getter = (target, name, get, set = () => {}) =>
    Object.defineProperty(target, name, { get, set, configurable: true });
  const add = (target, members) => {
    for (const [name, value] of Object.entries(members))
      if (!(name in target)) Object.defineProperty(target, name, { value, writable: true, configurable: true });
  };
  const denied = (name, message) => Promise.reject(new g.DOMException(message, name));

  // ---- other documents ----------------------------------------------------
  // Detached trees that answer like a document. Their scripts do not run.
  const makeDocument = (markup, title) => {
    const root = document.createElement("html");
    root.innerHTML = markup ?? "<head></head><body></body>";
    const part = (tag) => root.querySelector(tag) ?? root.appendChild(document.createElement(tag));
    part("head");
    part("body");
    const other = {
      nodeType: 9, nodeName: "#document", readyState: "complete", defaultView: null, documentElement: root,
      get head() { return part("head"); },
      get body() { return part("body"); },
      get title() { return root.querySelector("title")?.textContent ?? ""; },
      set title(v) {
        (root.querySelector("title") ?? this.head.appendChild(document.createElement("title"))).textContent = v;
      },
      get childNodes() { return [root]; },
      querySelector: (s) => (root.matches(s) ? root : root.querySelector(s)),
      querySelectorAll: (s) => (root.matches(s) ? [root, ...root.querySelectorAll(s)] : root.querySelectorAll(s)),
      getElementById(id) { return root.querySelectorAll("[id]").find((e) => e.id === String(id)) ?? null; },
      getElementsByTagName: (t) => root.getElementsByTagName(t),
      getElementsByClassName: (c) => root.getElementsByClassName(c),
      appendChild: (c) => root.appendChild(c),
      open() { this.body.innerHTML = ""; return this; },
      write(...html) { this.body.insertAdjacentHTML("beforeend", html.join("")); },
      writeln(...html) { this.write(...html, "\n"); },
      close() {},
      addEventListener() {}, removeEventListener() {},
    };
    for (const name of ["createElement", "createElementNS", "createTextNode", "createComment", "createEvent",
                        "createDocumentFragment", "createRange", "createTreeWalker", "createNodeIterator",
                        "importNode"])
      other[name] = (...args) => document[name](...args);
    other.implementation = document.implementation;
    if (title !== undefined) other.title = title;
    return other;
  };

  getter(document, "implementation", () => implementation);
  const implementation = {
    hasFeature: () => true,
    createHTMLDocument: (title) => makeDocument(undefined, title),
    createDocument(_, name) {
      const other = makeDocument();
      if (name) other.body.appendChild(document.createElement(name));
      return other;
    },
  };
  g.DOMParser = class DOMParser {
    parseFromString(text, type) {
      const markup = String(text).replace(/^\s*<!doctype[^>]*>/i, "").replace(/^\s*<\?xml[^>]*>/i, "");
      void type;  // XML is read with the HTML parser
      return makeDocument(markup);
    }
  };
  g.XMLSerializer = class XMLSerializer {
    serializeToString(node) { return (node.documentElement ?? node).outerHTML ?? node.textContent; }
  };

  // Frames are not loaded. An empty one, or one of this origin, gets a blank
  // document of its own; one of another origin only takes messages.
  const frames = new WeakMap();
  const frameWindow = (frame) => {
    if (!frame.isConnected) return null;
    let found = frames.get(frame);
    if (!found) {
      const src = frame.getAttribute("src");
      const foreign = src && !src.startsWith("about:") && new URL(src, location.href).origin !== location.origin;
      const own = { postMessage() {}, addEventListener() {}, removeEventListener() {}, focus() {}, parent: g,
                    top: g, frameElement: frame };
      if (foreign) found = { window: own, document: null };
      else {
        const inner = makeDocument();
        // Everything else (constructors, navigator, screen) is the page's.
        const view = new Proxy(own, {
          get: (o, k) => (k in o ? o[k] : k === "document" ? inner : k === "window" || k === "self" ? view : g[k]),
          has: (o, k) => k in o || k in g,
        });
        inner.defaultView = view;
        found = { window: view, document: inner };
      }
      frames.set(frame, found);
    }
    return found;
  };
  const Frame = g.HTMLIFrameElement;
  getter(Frame.prototype, "contentWindow", function () { return frameWindow(this)?.window ?? null; });
  getter(Frame.prototype, "contentDocument", function () { return frameWindow(this)?.document ?? null; });

  // ---- document -----------------------------------------------------------
  // `document.forms.login` and `document.login`.
  const named = (list) => {
    list.namedItem = (name) =>
      list.find((e) => e.getAttribute("name") === name || e.getAttribute("id") === name) ?? null;
    for (const element of list)
      for (const key of [element.getAttribute("name"), element.getAttribute("id")])
        if (key && !(key in list)) list[key] = element;
    return list;
  };
  for (const [name, selector] of [["forms", "form"], ["images", "img"], ["embeds", "embed"]])
    getter(document, name, () => named(document.querySelectorAll(selector)));
  for (const element of document.querySelectorAll("form[name],img[name]")) {
    const name = element.getAttribute("name");
    if (!(name in document))
      getter(document, name, () => document.querySelector(`[name="${name.replace(/["\\]/g, "\\$&")}"]`));
  }
  getter(document, "domain", () => location.hostname);
  getter(document, "doctype", () => ({ nodeType: 10, name: "html", publicId: "", systemId: "" }));
  // Right after the running script, where the parser would have put it.
  const write = (html) => {
    const script = document.currentScript;
    if (script && script.parentNode && script.parentNode.localName !== "head") {
      const box = document.createElement("div");
      box.innerHTML = html;
      let after = script.__written?.isConnected ? script.__written : script;
      for (const node of box.childNodes) { after.after(node); after = node; }
      script.__written = after;
    } else document.body?.insertAdjacentHTML("beforeend", html);
  };
  document.write = (...html) => write(html.join(""));
  document.writeln = (...html) => write(html.join("") + "\n");
  add(document, {
    open: () => document, close() {},
    createAttribute: (name) => ({ name: String(name), value: "" }),
    elementsFromPoint: () => [],
    queryCommandSupported: () => false, queryCommandEnabled: () => false, queryCommandState: () => false,
    adoptedStyleSheets: [],
    fonts: { status: "loaded", ready: Promise.resolve(), check: () => true, load: () => Promise.resolve([]),
             add() {}, delete() {}, forEach() {}, addEventListener() {}, removeEventListener() {} },
  });

  // ---- elements -----------------------------------------------------------
  add(Element.prototype, {
    hasAttributes() { return this.getAttributeNames().length > 0; },
    getAttributeNode(name) {
      const value = this.getAttribute(name);
      return value === null ? null : { name: String(name), value };
    },
    checkVisibility() {
      const box = this.getBoundingClientRect();
      return this.isConnected && box.width > 0 && box.height > 0;
    },
    getAnimations: () => [],
    requestFullscreen: () => denied("NotAllowedError", "Fullscreen is not supported"),
    setPointerCapture() {}, releasePointerCapture() {}, hasPointerCapture: () => false,
  });
  add(Node.prototype, {
    isSameNode(other) { return this === other; },
    isEqualNode(other) {
      if (!other || other.nodeType !== this.nodeType) return false;
      return this.nodeType === 1 ? this.outerHTML === other.outerHTML : this.textContent === other.textContent;
    },
  });
  // Writing these does nothing in a browser; it must not throw in modules.
  for (const name of ["nodeValue", "namespaceURI", "tagName", "nodeName"]) {
    const d = Object.getOwnPropertyDescriptor(Element.prototype, name);
    if (d?.get && !d.set) Object.defineProperty(Element.prototype, name, { ...d, set() {} });
  }
  for (const name of ["scrollTop", "scrollLeft"]) getter(Element.prototype, name, () => 0);
  getter(Element.prototype, "slot", function () { return this.getAttribute("slot") ?? ""; },
         function (v) { this.setAttribute("slot", v); });

  // `instanceof` for the tags without a class of their own.
  for (const [name, ...tags] of [
    ["HTMLAreaElement", "area"], ["HTMLBaseElement", "base"], ["HTMLBRElement", "br"],
    ["HTMLDataElement", "data"], ["HTMLDataListElement", "datalist"], ["HTMLDetailsElement", "details"],
    ["HTMLDListElement", "dl"], ["HTMLEmbedElement", "embed"], ["HTMLFieldSetElement", "fieldset"],
    ["HTMLHeadingElement", "h1", "h2", "h3", "h4", "h5", "h6"], ["HTMLHRElement", "hr"],
    ["HTMLLegendElement", "legend"], ["HTMLMapElement", "map"], ["HTMLMenuElement", "menu"],
    ["HTMLMeterElement", "meter"], ["HTMLModElement", "del", "ins"], ["HTMLObjectElement", "object"],
    ["HTMLOListElement", "ol"], ["HTMLOptGroupElement", "optgroup"], ["HTMLOutputElement", "output"],
    ["HTMLPictureElement", "picture"], ["HTMLPreElement", "pre"], ["HTMLProgressElement", "progress"],
    ["HTMLQuoteElement", "blockquote", "q"], ["HTMLSourceElement", "source"],
    ["HTMLTableCellElement", "td", "th"], ["HTMLTableRowElement", "tr"],
    ["HTMLTableSectionElement", "thead", "tbody", "tfoot"], ["HTMLTimeElement", "time"],
    ["HTMLTitleElement", "title"], ["HTMLTrackElement", "track"],
  ]) g[name] ??= class extends Element {
    static [Symbol.hasInstance](x) { return x instanceof Element && tags.includes(x.localName); }
  };

  // ---- canvas -------------------------------------------------------------
  // Nothing is painted yet: this keeps scripts running, it does not draw.
  g.ImageData = class ImageData {
    constructor(a, b, c) {
      const given = typeof a !== "number";
      this.width = given ? b : a;
      this.height = given ? (c ?? a.length / 4 / b) : b;
      this.data = given ? a : new Uint8ClampedArray(4 * a * b);
      this.colorSpace = "srgb";
    }
  };
  g.Path2D = class Path2D {};
  for (const m of ["moveTo", "lineTo", "rect", "roundRect", "arc", "arcTo", "ellipse", "bezierCurveTo",
                   "quadraticCurveTo", "closePath", "addPath"]) g.Path2D.prototype[m] = () => {};
  g.CanvasRenderingContext2D = class CanvasRenderingContext2D {};
  const paint = g.CanvasRenderingContext2D.prototype;
  for (const m of ["save", "restore", "scale", "rotate", "translate", "transform", "setTransform",
                   "resetTransform", "clearRect", "fillRect", "strokeRect", "beginPath", "fill", "stroke",
                   "clip", "fillText", "strokeText", "drawImage", "putImageData", "setLineDash", "moveTo",
                   "lineTo", "rect", "roundRect", "arc", "arcTo", "ellipse", "bezierCurveTo",
                   "quadraticCurveTo", "closePath"]) paint[m] = () => {};
  const gradient = () => ({ addColorStop() {} });
  Object.assign(paint, {
    createLinearGradient: gradient, createRadialGradient: gradient, createConicGradient: gradient,
    createPattern: () => null, getLineDash: () => [], isPointInPath: () => false, isPointInStroke: () => false,
    measureText: (t) => ({ width: String(t).length * 6, actualBoundingBoxAscent: 8, actualBoundingBoxDescent: 2,
                           actualBoundingBoxLeft: 0, actualBoundingBoxRight: String(t).length * 6 }),
    createImageData: (w, h) => new g.ImageData(Math.abs(w.width ?? w) || 1, Math.abs(w.height ?? h) || 1),
    getImageData: (x, y, w, h) => new g.ImageData(Math.abs(w) || 1, Math.abs(h) || 1),
  });
  const Canvas = g.HTMLCanvasElement;
  const contexts = new WeakMap();
  Object.assign(Canvas.prototype, {
    getContext(kind) {
      if (kind !== "2d") return null;  // no WebGL
      if (!contexts.has(this))
        contexts.set(this, Object.assign(Object.create(paint), {
          canvas: this, fillStyle: "#000000", strokeStyle: "#000000", font: "10px sans-serif", lineWidth: 1,
          globalAlpha: 1, textAlign: "start", textBaseline: "alphabetic",
        }));
      return contexts.get(this);
    },
    toDataURL: () => "data:,",
    toBlob(done) { setTimeout(() => done(null), 0); },
  });
  for (const [name, fallback] of [["width", 300], ["height", 150]])
    getter(Canvas.prototype, name, function () { return Number(this.getAttribute(name) ?? fallback); },
           function (v) { this.setAttribute(name, Number(v) || 0); });

  // ---- navigator and window ----------------------------------------------
  const listen = { addEventListener() {}, removeEventListener() {} };
  add(navigator, {
    webdriver: false, plugins: [], mimeTypes: [], pdfViewerEnabled: false,
    userActivation: { isActive: false, hasBeenActive: false },
    mediaDevices: {
      enumerateDevices: () => Promise.resolve([]),
      getUserMedia: () => denied("NotFoundError", "There is no camera or microphone"),
      getDisplayMedia: () => denied("NotAllowedError", "Screen capture is not supported"),
      getSupportedConstraints: () => ({}), ...listen,
    },
    permissions: {
      query: ({ name }) => Promise.resolve({ name, state: "denied", onchange: null, ...listen }),
    },
    geolocation: {
      getCurrentPosition(_, fail) {
        setTimeout(() => fail?.({ code: 1, PERMISSION_DENIED: 1, message: "Location is not supported" }), 0);
      },
      watchPosition(ok, fail) { this.getCurrentPosition(ok, fail); return 0; },
      clearWatch() {},
    },
  });
  add(g.performance, { navigation: { type: 0, redirectCount: 0 } });
  const define = (name, value) => { if (!(name in g)) g[name] = value; };
  getter(g, "origin", () => location.origin);
  getter(g, "isSecureContext", () => location.protocol === "https:"
    || /^(localhost|127(\.\d+){3}|\[::1\])$/.test(location.hostname));
  getter(g, "outerWidth", () => g.innerWidth);
  getter(g, "outerHeight", () => g.innerHeight);
  define("screenX", 0); define("screenY", 0); define("screenLeft", 0); define("screenTop", 0);
  define("name", ""); define("status", ""); define("length", 0); define("opener", null);
  define("frameElement", null);
  define("visualViewport", {
    get width() { return g.innerWidth; }, get height() { return g.innerHeight; },
    scale: 1, offsetLeft: 0, offsetTop: 0, pageLeft: 0, pageTop: 0, ...listen,
  });
  define("createImageBitmap", () => denied("InvalidStateError", "Image bitmaps are not supported"));
  for (const name of ["SubmitEvent", "CloseEvent", "PageTransitionEvent", "PromiseRejectionEvent",
                      "BeforeUnloadEvent", "SecurityPolicyViolationEvent"]) define(name, class extends Event {});
  g.DOMRect = g.DOMRectReadOnly = class DOMRect {
    constructor(x = 0, y = 0, width = 0, height = 0) { Object.assign(this, { x, y, width, height }); }
    get left() { return Math.min(this.x, this.x + this.width); }
    get right() { return Math.max(this.x, this.x + this.width); }
    get top() { return Math.min(this.y, this.y + this.height); }
    get bottom() { return Math.max(this.y, this.y + this.height); }
    static fromRect(r = {}) { return new DOMRect(r.x, r.y, r.width, r.height); }
  };
  g.DOMPoint = class DOMPoint {
    constructor(x = 0, y = 0, z = 0, w = 1) { Object.assign(this, { x, y, z, w }); }
  };

  // ---- streams ------------------------------------------------------------
  // The default kind only: no byte streams, and no backpressure.
  class ReadableStream {
    constructor(source = {}) {
      this._queue = []; this._waiting = []; this._state = "open"; this._error = undefined;
      this.locked = false; this._source = source; this._pulling = false;
      const stream = this;
      this._controller = {
        desiredSize: 1,
        enqueue(chunk) {
          if (stream._state !== "open") return;
          const next = stream._waiting.shift();
          next ? next.resolve({ value: chunk, done: false }) : stream._queue.push(chunk);
        },
        close() {
          if (stream._state !== "open") return;
          stream._state = "closed";
          stream._waiting.splice(0).forEach((w) => w.resolve({ value: undefined, done: true }));
        },
        error(e) {
          if (stream._state !== "open") return;
          stream._state = "errored"; stream._error = e; stream._queue = [];
          stream._waiting.splice(0).forEach((w) => w.reject(e));
        },
      };
      this._started = new Promise((done) => done(source.start?.(this._controller)));
      this._started.catch((e) => this._controller.error(e));
    }
    _read() {
      if (this._queue.length) return Promise.resolve({ value: this._queue.shift(), done: false });
      if (this._state === "closed") return Promise.resolve({ value: undefined, done: true });
      if (this._state === "errored") return Promise.reject(this._error);
      const read = new Promise((resolve, reject) => this._waiting.push({ resolve, reject }));
      this._pull();
      return read;
    }
    _pull() {
      if (this._pulling || !this._source.pull) return;
      this._pulling = true;
      this._started.then(() => this._source.pull(this._controller)).then(
        () => { this._pulling = false; if (this._waiting.length) Promise.resolve().then(() => this._pull()); },
        (e) => this._controller.error(e));
    }
    getReader() {
      if (this.locked) throw new TypeError("The stream is already locked");
      this.locked = true;
      return {
        read: () => this._read(),
        releaseLock: () => { this.locked = false; },
        cancel: (reason) => this.cancel(reason),
      };
    }
    cancel(reason) {
      this._queue = [];
      this._controller.close();
      return Promise.resolve(this._source.cancel?.(reason));
    }
    tee() {
      const out = [];
      const reader = this.getReader();
      let reading = null;
      const pull = () => (reading ??= reader.read().then(({ value, done }) => {
        reading = null;
        for (const c of out) done ? c.close() : c.enqueue(value);
      }, (e) => out.forEach((c) => c.error(e))));
      return [0, 1].map(() => new ReadableStream({ start: (c) => void out.push(c), pull }));
    }
    async pipeTo(target) {
      const reader = this.getReader(), writer = target.getWriter();
      try {
        for (;;) {
          const { value, done } = await reader.read();
          if (done) break;
          await writer.write(value);
        }
        await writer.close();
      } catch (e) { writer.abort(e); throw e; }
    }
    pipeThrough(pair) {
      this.pipeTo(pair.writable).catch(report);
      return pair.readable;
    }
    async *[Symbol.asyncIterator]() {
      const reader = this.getReader();
      for (;;) {
        const { value, done } = await reader.read();
        if (done) return;
        yield value;
      }
    }
  }
  class WritableStream {
    constructor(sink = {}) {
      this.locked = false;
      this._sink = sink;
      this._tail = Promise.resolve(sink.start?.({ error() {} }));
    }
    getWriter() {
      this.locked = true;
      const then = (f) => (this._tail = this._tail.then(f));
      return {
        ready: Promise.resolve(), closed: Promise.resolve(), desiredSize: 1,
        write: (chunk) => then(() => this._sink.write?.(chunk, { error() {} })),
        close: () => then(() => this._sink.close?.()),
        abort: (e) => Promise.resolve(this._sink.abort?.(e)),
        releaseLock: () => { this.locked = false; },
      };
    }
  }
  class TransformStream {
    constructor(transformer = {}) {
      let out;
      this.readable = new ReadableStream({ start: (c) => void (out = c) });
      const controller = {
        enqueue: (c) => out.enqueue(c), error: (e) => out.error(e), terminate: () => out.close(),
      };
      transformer.start?.(controller);
      this.writable = new WritableStream({
        write: (c) => (transformer.transform ? transformer.transform(c, controller) : out.enqueue(c)),
        close: async () => { await transformer.flush?.(controller); out.close(); },
        abort: (e) => out.error(e),
      });
    }
  }
  g.ReadableStream = ReadableStream;
  g.WritableStream = WritableStream;
  g.TransformStream = TransformStream;
  if (g.Blob && !g.Blob.prototype.stream) Object.defineProperty(g.Blob.prototype, "stream", {
    writable: true, configurable: true,
    value() {
      const blob = this;
      return new ReadableStream({
        async start(c) {
          const bytes = new Uint8Array(await blob.arrayBuffer());
          if (bytes.length) c.enqueue(bytes);
          c.close();
        },
      });
    },
  });
  // The whole input is gathered and converted at the end; readers see the same bytes.
  const squeeze = __compress;
  const codec = (decompress) => class extends TransformStream {
    constructor(format) {
      if (!["gzip", "deflate", "deflate-raw"].includes(format)) throw new TypeError("Unsupported compression format: " + format);
      const parts = [];
      super({
        transform(chunk) {
          if (!ArrayBuffer.isView(chunk) && !(chunk instanceof ArrayBuffer)) throw new TypeError("Chunks must be bytes");
          parts.push(ArrayBuffer.isView(chunk)
            ? new Uint8Array(chunk.buffer, chunk.byteOffset, chunk.byteLength).slice()
            : new Uint8Array(chunk.slice(0)));
        },
        flush(controller) {
          const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
          let at = 0;
          for (const p of parts) { all.set(p, at); at += p.length; }
          controller.enqueue(squeeze(format, all, decompress));
        },
      });
    }
  };
  g.CompressionStream = codec(false);
  g.DecompressionStream = codec(true);
  g.TextEncoderStream = class extends TransformStream {
    constructor() {
      const encoder = new TextEncoder();
      super({ transform: (text, c) => c.enqueue(encoder.encode(text)) });
    }
  };
  g.TextDecoderStream = class extends TransformStream {
    constructor(label, options) {
      const decoder = new TextDecoder(label, options);
      const put = (text, c) => { if (text) c.enqueue(text); };
      super({
        transform: (chunk, c) => put(decoder.decode(chunk, { stream: true }), c),
        flush: (c) => put(decoder.decode(), c),
      });
    }
  };
  // ---- tables, forms and other per-tag members -----------------------------
  const P = (name) => g[name].prototype;
  const kids = (node, ...tags) => node.children.filter((c) => tags.includes(c.localName));
  // Rows in the order they are shown: head, bodies and loose rows, foot.
  const rowsOf = (table) => {
    if (table.localName !== "table") return kids(table, "tr");
    const inside = (tag) => kids(table, tag).flatMap((s) => kids(s, "tr"));
    const middle = table.children.flatMap((c) =>
      c.localName === "tr" ? [c] : c.localName === "tbody" ? kids(c, "tr") : []);
    return [...inside("thead"), ...middle, ...inside("tfoot")];
  };
  // `insertRow` and `insertCell`: -1, or nothing, is at the end.
  const insertAt = (parent, list, index, tag) => {
    if (index < -1 || index > list.length) throw new g.DOMException("Index out of range", "IndexSizeError");
    const made = document.createElement(tag);
    if (index === -1 || index === list.length) (list.at(-1)?.parentNode ?? parent).appendChild(made);
    else list[index].before(made);
    return made;
  };
  const remove = (list, index) => (index === -1 ? list.at(-1) : list[index])?.remove();
  const section = P("HTMLTableSectionElement");
  for (const proto of [P("HTMLTableElement"), section]) {
    getter(proto, "rows", function () { return rowsOf(this); });
    add(proto, {
      insertRow(index = -1) {
        const rows = rowsOf(this);
        let parent = this;
        if (this.localName === "table" && !rows.length)
          parent = kids(this, "tbody").at(-1) ?? this.appendChild(document.createElement("tbody"));
        return insertAt(parent, rows, index, "tr");
      },
      deleteRow(index) { remove(rowsOf(this), index); },
    });
  }
  const table = P("HTMLTableElement");
  getter(table, "tBodies", function () { return kids(this, "tbody"); });
  for (const [prop, tag, create, drop] of [["caption", "caption", "createCaption", "deleteCaption"],
      ["tHead", "thead", "createTHead", "deleteTHead"], ["tFoot", "tfoot", "createTFoot", "deleteTFoot"]]) {
    getter(table, prop, function () { return kids(this, tag)[0] ?? null; },
           function (v) { kids(this, tag)[0]?.remove(); if (v) this.prepend(v); });
    add(table, {
      [create]() {
        const found = kids(this, tag)[0];
        if (found) return found;
        const made = document.createElement(tag);
        if (tag === "tfoot") this.appendChild(made);
        else this.prepend(made);
        return made;
      },
      [drop]() { kids(this, tag)[0]?.remove(); },
    });
  }
  add(table, { createTBody() { return this.appendChild(document.createElement("tbody")); } });
  const row = P("HTMLTableRowElement");
  getter(row, "cells", function () { return kids(this, "td", "th"); });
  getter(row, "sectionRowIndex", function () { return this.parentNode ? kids(this.parentNode, "tr").indexOf(this) : -1; });
  getter(row, "rowIndex", function () {
    let owner = this.parentNode;
    if (owner && owner.localName !== "table") owner = owner.parentNode;
    return owner ? rowsOf(owner).indexOf(this) : -1;
  });
  add(row, {
    insertCell(index = -1) { return insertAt(this, this.cells, index, "td"); },
    deleteCell(index) { remove(this.cells, index); },
  });
  const cell = P("HTMLTableCellElement");
  getter(cell, "cellIndex", function () { return this.parentNode?.cells?.indexOf(this) ?? -1; });
  for (const name of ["colSpan", "rowSpan"])
    getter(cell, name, function () { return Number(this.getAttribute(name)) || 1; },
           function (v) { this.setAttribute(name, v); });

  getter(P("HTMLSelectElement"), "length", function () { return this.options.length; });
  getter(P("HTMLFormElement"), "length", function () { return this.elements.length; });
  const option = P("HTMLOptionElement");
  getter(option, "text", function () { return this.textContent.trim(); }, function (v) { this.textContent = v; });
  getter(option, "index", function () { return this.closest("select")?.options.indexOf(this) ?? 0; });
  getter(option, "defaultSelected", function () { return this.hasAttribute("selected"); });
  for (const name of ["HTMLScriptElement", "HTMLAnchorElement"])
    getter(P(name), "text", function () { return this.textContent; }, function (v) { this.textContent = v; });
  for (const name of ["HTMLInputElement", "HTMLTextAreaElement", "HTMLSelectElement", "HTMLButtonElement"]) {
    const control = P(name);
    getter(control, "form", function () { return this.closest("form"); });
    getter(control, "labels", function () {
      return document.querySelectorAll("label").filter((label) => label.control === this);
    });
    getter(control, "willValidate", function () { return !this.disabled; });
    getter(control, "validity", () => ({ valid: true, valueMissing: false, typeMismatch: false,
      patternMismatch: false, tooLong: false, tooShort: false, rangeUnderflow: false, rangeOverflow: false,
      stepMismatch: false, badInput: false, customError: false }));
  }
  getter(P("HTMLLabelElement"), "control", function () {
    const id = this.getAttribute("for");
    return id ? document.getElementById(id) : this.querySelector("input,select,textarea,button");
  });
  // The caret is not known: report it at the end, where typing leaves it.
  for (const name of ["HTMLInputElement", "HTMLTextAreaElement"])
    for (const prop of ["selectionStart", "selectionEnd"])
      getter(P(name), prop, function () { return String(this.value).length; });
  const img = P("HTMLImageElement");
  getter(img, "complete", () => true);
  getter(img, "currentSrc", function () { return this.src; });
  getter(img, "naturalWidth", function () { return __imageSize(this._h)[0] ?? 0; });
  getter(img, "naturalHeight", function () { return __imageSize(this._h)[1] ?? 0; });
  add(img, { decode() { return Promise.resolve(); } });
  add(Element.prototype, { scrollBy() {} });
  getter(Element.prototype, "isContentEditable",
         function () { const v = this.closest("[contenteditable]")?.getAttribute("contenteditable"); return v === "" || v === "true"; });
  getter(Element.prototype, "contentEditable",
         function () { return this.getAttribute("contenteditable") ?? "inherit"; },
         function (v) { this.setAttribute("contenteditable", v); });
  getter(Element.prototype, "draggable", function () { return this.getAttribute("draggable") === "true"; },
         function (v) { this.setAttribute("draggable", String(!!v)); });

})();
