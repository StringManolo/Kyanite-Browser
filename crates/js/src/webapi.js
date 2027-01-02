// Web Crypto, storage, indexedDB and workers, on top of the prelude.
(() => {
  "use strict";
  const g = globalThis;
  const report = g.reportError;
  const safe = (fn, self, ...args) => { try { fn?.apply(self, args); } catch (e) { report(e); } };
  const failure = (name, message) => {
    if (typeof g.DOMException === "function") return new g.DOMException(message, name);
    const e = new Error(message);
    e.name = name;
    return e;
  };

  // ---- bytes -------------------------------------------------------------
  let socketId = 0;
  const EMPTY = new Uint8Array(0);
  const bytes = (data) => {
    if (data instanceof ArrayBuffer) return new Uint8Array(data);
    if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
    throw new TypeError("Expected an ArrayBuffer or a view of one");
  };
  const toBase64 = (data) => {
    let text = "";
    for (let i = 0; i < data.length; i += 0x8000) text += String.fromCharCode.apply(null, data.subarray(i, i + 0x8000));
    return btoa(text);
  };
  const fromBase64 = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
  const toUrl64 = (data) => toBase64(data).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  const fromUrl64 = (text) => fromBase64(String(text).replace(/-/g, "+").replace(/_/g, "/"));
  const native = (op, hash = "", a = EMPTY, b = EMPTY, c = EMPTY, d = EMPTY, n = 0) => {
    try { return __crypto(op, hash, [a, b, c, d], n); } catch (e) { throw failure("OperationError", e.message); }
  };

  // ---- crypto ------------------------------------------------------------
  const random = (length) => native("random", "", EMPTY, EMPTY, EMPTY, EMPTY, length);
  const NAMES = ["AES-GCM", "HMAC", "PBKDF2", "HKDF", "ECDH", "ECDSA"];
  const HASHES = ["SHA-1", "SHA-256", "SHA-384", "SHA-512"];
  const nameIn = (list, algorithm) => {
    const given = String(typeof algorithm === "string" ? algorithm : algorithm?.name).toUpperCase();
    const found = list.find((n) => n === given);
    if (!found) throw failure("NotSupportedError", "Algorithm not supported: " + given);
    return found;
  };
  const hashName = (h) => nameIn(HASHES, h);
  const blockBytes = (hash) => (hash === "SHA-384" || hash === "SHA-512" ? 128 : 64);

  const material = new WeakMap();  // CryptoKey -> bytes, out of reach of scripts
  class CryptoKey {
    constructor() { throw new TypeError("Illegal constructor"); }
  }
  g.CryptoKey = CryptoKey;
  const makeKey = (type, extractable, algorithm, usages, data) => {
    const key = Object.create(CryptoKey.prototype);
    Object.assign(key, { type, extractable: !!extractable, algorithm, usages: [...(usages || [])] });
    material.set(key, data);
    return key;
  };
  const read = (key, name, usage) => {
    if (!material.has(key)) throw new TypeError("Not a CryptoKey");
    if (name && key.algorithm.name !== name) throw failure("InvalidAccessError", "Key of another algorithm");
    if (usage && !key.usages.includes(usage)) throw failure("InvalidAccessError", "The key does not allow " + usage);
    return material.get(key);
  };
  const elliptic = (name) => name === "ECDH" || name === "ECDSA";
  const curve = (algorithm) => {
    if (algorithm.namedCurve && algorithm.namedCurve !== "P-256")
      throw failure("NotSupportedError", "Only the P-256 curve is supported");
    return "P-256";
  };

  function importKey(format, data, algorithm, extractable, usages) {
    const name = nameIn(NAMES, algorithm);
    if (elliptic(name)) {
      const described = { name, namedCurve: curve(algorithm) };
      const make = (type, value) => makeKey(type, extractable, described, usages, value);
      if (format === "raw") return make("public", native("ec-point", "", bytes(data)));
      if (format === "spki") return make("public", native("spki-import", "", bytes(data)));
      if (format === "pkcs8") return make("private", native("pkcs8-import", "", bytes(data)));
      if (format === "jwk") {
        if (data.d) {
          const d = fromUrl64(data.d);
          native("ec-public", "", d);
          return make("private", d);
        }
        const point = new Uint8Array(65);
        point[0] = 4;
        point.set(fromUrl64(data.x), 1);
        point.set(fromUrl64(data.y), 33);
        return make("public", native("ec-point", "", point));
      }
      throw failure("NotSupportedError", "Unsupported key format " + format);
    }
    let secret;
    if (format === "raw") secret = new Uint8Array(bytes(data));
    else if (format === "jwk" && data.kty === "oct") secret = fromUrl64(data.k);
    else throw failure("NotSupportedError", "Unsupported key format " + format);
    const described = { name };
    if (name === "AES-GCM") {
      if (secret.length !== 16 && secret.length !== 32) throw failure("DataError", "AES keys here are 128 or 256 bits");
      described.length = secret.length * 8;
    }
    if (name === "HMAC") {
      described.hash = { name: hashName(algorithm.hash) };
      described.length = secret.length * 8;
    }
    return makeKey("secret", extractable, described, usages, secret);
  }

  function exportKey(format, key) {
    const data = read(key);
    if (!key.extractable && key.type !== "public") throw failure("InvalidAccessError", "The key is not extractable");
    const name = key.algorithm.name, isPublic = key.type === "public";
    if (elliptic(name)) {
      if (format === "raw" && isPublic) return new Uint8Array(data).buffer;
      if (format === "spki" && isPublic) return native("spki-export", "", data).buffer;
      if (format === "pkcs8" && !isPublic) return native("pkcs8-export", "", data).buffer;
      if (format === "jwk") {
        const point = isPublic ? data : native("ec-public", "", data);
        const jwk = { kty: "EC", crv: "P-256", x: toUrl64(point.subarray(1, 33)), y: toUrl64(point.subarray(33)),
                      ext: true, key_ops: [...key.usages] };
        if (!isPublic) jwk.d = toUrl64(data);
        return jwk;
      }
    } else {
      if (format === "raw") return new Uint8Array(data).buffer;
      if (format === "jwk") return { kty: "oct", k: toUrl64(data), ext: true, key_ops: [...key.usages] };
    }
    throw failure("NotSupportedError", "Unsupported key format " + format);
  }

  function generateKey(algorithm, extractable, usages) {
    const name = nameIn(NAMES, algorithm);
    if (elliptic(name)) {
      const described = { name, namedCurve: curve(algorithm) };
      const pair = native("ec-generate");
      const of = (...wanted) => usages.filter((u) => wanted.includes(u));
      return {
        privateKey: makeKey("private", extractable, described, of("sign", "deriveKey", "deriveBits"), pair.slice(0, 32)),
        publicKey: makeKey("public", true, described, of("verify"), pair.slice(32)),
      };
    }
    let length;
    if (name === "AES-GCM") length = algorithm.length / 8;
    else if (name === "HMAC") length = algorithm.length ? algorithm.length / 8 : blockBytes(hashName(algorithm.hash));
    else throw failure("NotSupportedError", "Cannot generate " + name + " keys");
    return importKey("raw", random(length), algorithm, extractable, usages);
  }

  function derive(algorithm, key, length) {
    const name = nameIn(NAMES, algorithm);
    const wanted = new Uint8Array(length);
    if (name === "PBKDF2") {
      return native("pbkdf2", hashName(algorithm.hash), read(key, name), bytes(algorithm.salt), wanted, EMPTY,
                    algorithm.iterations);
    }
    if (name === "HKDF") {
      return native("hkdf", hashName(algorithm.hash), read(key, name), bytes(algorithm.salt), wanted,
                    bytes(algorithm.info ?? EMPTY));
    }
    if (name === "ECDH") {
      const shared = native("ecdh", "", read(key, name), read(algorithm.public, name));
      if (length > shared.length) throw failure("OperationError", "Too many bits asked for");
      return shared.slice(0, length);
    }
    throw failure("NotSupportedError", "Cannot derive with " + name);
  }

  const gcm = (encrypting, algorithm, key, data) => {
    nameIn(["AES-GCM"], algorithm);
    if (algorithm.tagLength !== undefined && algorithm.tagLength !== 128)
      throw failure("NotSupportedError", "Only 128 bit tags are supported");
    const iv = bytes(algorithm.iv);
    if (iv.length !== 12 && iv.length !== 16)
      throw failure("NotSupportedError", "Only 12 and 16 byte IVs are supported");
    return native(encrypting ? "aes-encrypt" : "aes-decrypt", "", read(key, "AES-GCM", encrypting ? "encrypt" : "decrypt"),
                  iv, bytes(data), bytes(algorithm.additionalData ?? EMPTY)).buffer;
  };

  const subtle = {
    digest: (algorithm, data) => native("digest", hashName(algorithm), bytes(data)).buffer,
    importKey,
    exportKey,
    generateKey,
    deriveBits(algorithm, key, length) {
      read(key, null, key.usages.includes("deriveBits") ? "deriveBits" : "deriveKey");
      return derive(algorithm, key, length === null || length === undefined ? 32 : length / 8).buffer;
    },
    deriveKey(algorithm, key, derived, extractable, usages) {
      read(key, null, "deriveKey");
      const name = nameIn(NAMES, derived);
      let length = derived.length;
      if (!length && name === "HMAC") length = blockBytes(hashName(derived.hash)) * 8;
      if (!length) length = 256;
      return importKey("raw", derive(algorithm, key, length / 8), derived, extractable, usages);
    },
    encrypt: (algorithm, key, data) => gcm(true, algorithm, key, data),
    decrypt: (algorithm, key, data) => gcm(false, algorithm, key, data),
    sign(algorithm, key, data) {
      const name = nameIn(["HMAC", "ECDSA"], algorithm);
      if (name === "HMAC") return native("hmac", key.algorithm.hash.name, read(key, name, "sign"), bytes(data)).buffer;
      return native("ecdsa-sign", hashName(algorithm.hash), read(key, name, "sign"), bytes(data)).buffer;
    },
    verify(algorithm, key, signature, data) {
      const name = nameIn(["HMAC", "ECDSA"], algorithm);
      const given = bytes(signature);
      if (name === "ECDSA")
        return native("ecdsa-verify", hashName(algorithm.hash), read(key, name, "verify"), bytes(data), given)[0] === 1;
      const right = native("hmac", key.algorithm.hash.name, read(key, name, "verify"), bytes(data));
      let difference = right.length ^ given.length;
      for (let i = 0; i < right.length; i++) difference |= right[i] ^ given[i];
      return difference === 0;
    },
    wrapKey(format, key, wrapping, algorithm) {
      const out = exportKey(format, key);
      const data = format === "jwk" ? new TextEncoder().encode(JSON.stringify(out)) : out;
      return gcm(true, algorithm, wrapping, data);
    },
    unwrapKey(format, wrapped, unwrapping, algorithm, unwrapped, extractable, usages) {
      let data = gcm(false, algorithm, unwrapping, wrapped);
      if (format === "jwk") data = JSON.parse(new TextDecoder().decode(data));
      return importKey(format, data, unwrapped, extractable, usages);
    },
  };
  g.SubtleCrypto = function SubtleCrypto() {};
  g.Crypto = function Crypto() {};
  g.crypto = {
    subtle: Object.fromEntries(Object.entries(subtle).map(([name, fn]) =>
      [name, (...args) => new Promise((resolve) => resolve(fn(...args)))])),
    getRandomValues(array) {
      if (array.byteLength > 65536) throw failure("QuotaExceededError", "At most 65536 bytes at once");
      bytes(array).set(random(array.byteLength));
      return array;
    },
    randomUUID() {
      const b = random(16);
      b[6] = (b[6] & 15) | 64;
      b[8] = (b[8] & 63) | 128;
      const h = Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");
      return h.replace(/(.{8})(.{4})(.{4})(.{4})/, "$1-$2-$3-$4-");
    },
  };

  // ---- structured clone --------------------------------------------------
  // Values cross between pages, workers and storage as tagged JSON.
  function encode(value, seen) {
    switch (typeof value) {
      case "string": case "boolean": return value;
      case "number": return Number.isFinite(value) ? value : { $: "n", v: String(value) };
      case "undefined": return { $: "u" };
      case "bigint": return { $: "B", v: String(value) };
      case "function": case "symbol": throw failure("DataCloneError", "This value cannot be cloned");
    }
    if (value === null) return null;
    if (material.has(value)) {
      const { type, extractable, algorithm, usages } = value;
      return { $: "K", type, extractable, algorithm, usages, d: toBase64(material.get(value)) };
    }
    if (value instanceof ArrayBuffer) return { $: "A", d: toBase64(new Uint8Array(value)) };
    if (ArrayBuffer.isView(value))
      return { $: "V", t: value[Symbol.toStringTag] || "DataView", d: toBase64(bytes(value)) };
    if (value instanceof Date) return { $: "D", v: value.getTime() };
    if (value instanceof RegExp) return { $: "R", s: value.source, f: value.flags };
    if (seen.has(value)) throw failure("DataCloneError", "Cyclic values cannot be cloned");
    seen.add(value);
    let out;
    if (Array.isArray(value)) out = Array.from(value, (x) => encode(x, seen));
    else if (value instanceof Map) out = { $: "M", e: [...value].map(([k, v]) => [encode(k, seen), encode(v, seen)]) };
    else if (value instanceof Set) out = { $: "S", e: [...value].map((v) => encode(v, seen)) };
    else if (value instanceof Error) out = { $: "E", name: value.name, message: value.message };
    else out = { $: "O", e: Object.keys(value).map((k) => [k, encode(value[k], seen)]) };
    seen.delete(value);
    return out;
  }
  function decode(value) {
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map(decode);
    switch (value.$) {
      case "u": return undefined;
      case "n": return Number(value.v);
      case "B": return BigInt(value.v);
      case "A": return fromBase64(value.d).buffer;
      case "V": {
        const buffer = fromBase64(value.d).buffer;
        return new (g[value.t] || Uint8Array)(buffer);
      }
      case "D": return new Date(value.v);
      case "R": return new RegExp(value.s, value.f);
      case "M": return new Map(value.e.map(([k, v]) => [decode(k), decode(v)]));
      case "S": return new Set(value.e.map(decode));
      case "E": return Object.assign(new Error(value.message), { name: value.name });
      case "K": return makeKey(value.type, value.extractable, value.algorithm, value.usages, fromBase64(value.d));
    }
    return Object.fromEntries(value.e.map(([k, v]) => [k, decode(v)]));
  }
  const pack = (value) => JSON.stringify(encode(value, new Set()));
  const unpack = (text) => decode(JSON.parse(text));
  g.structuredClone = (value) => unpack(pack(value));

  // ---- localStorage and sessionStorage ------------------------------------
  class Storage {
    constructor() { throw new TypeError("Illegal constructor"); }
  }
  const storage = (area) => {
    const methods = Object.assign(Object.create(Storage.prototype), {
      getItem: (k) => __storeGet(area, String(k)) ?? null,
      setItem(k, v) {
        if (!__storeSet(area, String(k), String(v))) throw failure("QuotaExceededError", "The storage is full");
      },
      removeItem: (k) => __storeRemove(area, String(k)),
      clear: () => __storeClear(area),
      key: (i) => __storeKeys(area)[i] ?? null,
    });
    // `localStorage.name` and `Object.keys(localStorage)` work too.
    const own = (k) => typeof k === "string" && !(k in methods) && k !== "length";
    return new Proxy(methods, {
      get: (t, k) => (k === "length" ? __storeKeys(area).length : own(k) ? __storeGet(area, k) : t[k]),
      set: (t, k, v) => { own(k) ? t.setItem(k, v) : (t[k] = v); return true; },
      has: (t, k) => (own(k) ? __storeGet(area, k) !== undefined && __storeGet(area, k) !== null : true),
      deleteProperty: (t, k) => { if (own(k)) __storeRemove(area, k); return true; },
      ownKeys: () => __storeKeys(area),
      getOwnPropertyDescriptor: (t, k) => {
        const value = typeof k === "string" ? __storeGet(area, k) : undefined;
        return value === undefined || value === null ? undefined
          : { value, writable: true, enumerable: true, configurable: true };
      },
    });
  };
  g.Storage = Storage;
  Object.defineProperty(g, "localStorage", { value: storage(0), configurable: true, writable: true });
  Object.defineProperty(g, "sessionStorage", { value: storage(1), configurable: true, writable: true });

  // ---- indexedDB ---------------------------------------------------------
  // The whole database lives in memory and is written after each transaction.
  const later = (fn) => Promise.resolve().then(fn).catch(report);
  const opened = new Map();  // name -> database
  const rank = (k) => (typeof k === "number" ? 1 : k instanceof Date ? 2 : typeof k === "string" ? 3
    : Array.isArray(k) ? 5 : 4);
  const compare = (a, b) => {
    if (rank(a) !== rank(b)) return rank(a) < rank(b) ? -1 : 1;
    if (Array.isArray(a)) {
      for (let i = 0; i < Math.min(a.length, b.length); i++) {
        const c = compare(a[i], b[i]);
        if (c) return c;
      }
      return Math.sign(a.length - b.length);
    }
    return a < b ? -1 : a > b ? 1 : 0;
  };
  class IDBKeyRange {
    constructor(lower, upper, lowerOpen = false, upperOpen = false) {
      Object.assign(this, { lower, upper, lowerOpen, upperOpen });
    }
    static only(v) { return new IDBKeyRange(v, v); }
    static lowerBound(v, open) { return new IDBKeyRange(v, undefined, !!open); }
    static upperBound(v, open) { return new IDBKeyRange(undefined, v, false, !!open); }
    static bound(a, b, lowerOpen, upperOpen) { return new IDBKeyRange(a, b, !!lowerOpen, !!upperOpen); }
    includes(k) {
      if (this.lower !== undefined && compare(k, this.lower) < (this.lowerOpen ? 1 : 0)) return false;
      return !(this.upper !== undefined && compare(k, this.upper) > (this.upperOpen ? -1 : 0));
    }
  }
  g.IDBKeyRange = IDBKeyRange;
  const matcher = (query) => (query === undefined || query === null ? () => true
    : query instanceof IDBKeyRange ? (k) => query.includes(k) : (k) => compare(k, query) === 0);
  const at = (value, path) => (Array.isArray(path) ? path.map((p) => at(value, p))
    : String(path).split(".").reduce((v, p) => v?.[p], value));
  const list = (names) => Object.assign([...names], { contains(n) { return this.includes(n); }, item(i) { return this[i] ?? null; } });

  const save = (database) => {
    if (!__storeSet(2, database.name, pack({ version: database.version, stores: database.stores })))
      report(failure("QuotaExceededError", "indexedDB is full"));
  };

  class Request extends g.EventTarget {
    constructor(source, transaction) {
      super();
      Object.assign(this, { source, transaction, readyState: "pending", result: undefined, error: null });
    }
    _done(type, extra) {
      this.readyState = "done";
      this.dispatchEvent(Object.assign(new g.Event(type), extra));
    }
  }

  class Transaction extends g.EventTarget {
    constructor(database, names, mode) {
      super();
      Object.assign(this, { db: database, mode, error: null, objectStoreNames: list(names), _waiting: 0, _over: false });
      this._check();
    }
    objectStore(name) {
      if (!this.db._data.stores.has(name)) throw failure("NotFoundError", "No object store " + name);
      return new ObjectStore(this, name);
    }
    // Commits once no request is left, after their handlers had a chance.
    _check() {
      later(() => later(() => {
        if (this._over || this._waiting) return;
        this._over = true;
        if (this.mode !== "readonly") save(this.db._data);
        this.dispatchEvent(new g.Event("complete"));
      }));
    }
    _request(source, run) {
      const request = new Request(source, this);
      this._waiting++;
      let result, error = null;
      try { result = run(); } catch (e) { error = e; }
      later(() => {
        this._waiting--;
        if (error) {
          request.error = this.error = error;
          request._done("error");
          this._over = true;
          this.dispatchEvent(new g.Event("error"));
        } else {
          request.result = result;
          request._done("success");
        }
        this._check();
      });
      return request;
    }
    commit() {}
    abort() {
      this._over = true;
      later(() => this.dispatchEvent(new g.Event("abort")));
    }
  }

  class Source {
    getAll(query, count) { return this.transaction._request(this, () => this._find(query).slice(0, count || undefined).map((r) => g.structuredClone(r[1]))); }
    getAllKeys(query, count) { return this.transaction._request(this, () => this._find(query).slice(0, count || undefined).map((r) => r[2])); }
    get(query) { return this.transaction._request(this, () => g.structuredClone(this._find(query)[0]?.[1])); }
    getKey(query) { return this.transaction._request(this, () => this._find(query)[0]?.[2]); }
    count(query) { return this.transaction._request(this, () => this._find(query).length); }
    openCursor(query, direction = "next") {
      let rows, i = 0, request;
      const step = () => {
        if (i >= rows.length) return null;
        const [key, value, primaryKey] = rows[i];
        const again = (by) => {
          i += by;
          this.transaction._waiting++;
          later(() => {
            this.transaction._waiting--;
            request.result = step();
            request._done("success");
            this.transaction._check();
          });
        };
        const store = this.store || this;
        return { key, primaryKey, value: g.structuredClone(value), direction, source: this,
                 continue: () => again(1), advance: (n) => again(n),
                 delete: () => store.delete(primaryKey), update: (v) => store.put(v, store.keyPath ? undefined : primaryKey) };
      };
      request = this.transaction._request(this, () => {
        rows = this._find(query);
        if (direction.startsWith("prev")) rows.reverse();
        return step();
      });
      return request;
    }
    openKeyCursor(query, direction) { return this.openCursor(query, direction); }
  }

  class ObjectStore extends Source {
    constructor(transaction, name) {
      super();
      this.transaction = transaction;
      this.name = name;
      this._data = transaction.db._data.stores.get(name);
      this.keyPath = this._data.keyPath;
      this.autoIncrement = this._data.autoIncrement;
    }
    get indexNames() { return list(this._data.indexes.keys()); }
    // Rows are [key, value, primary key], sorted by key.
    _find(query) {
      const match = matcher(query);
      return this._data.records.filter((r) => match(r[0])).map((r) => [r[0], r[1], r[0]]);
    }
    _put(value, key, replace) {
      if (this.transaction.mode === "readonly") throw failure("ReadOnlyError", "The transaction is read only");
      const data = this._data;
      const copy = g.structuredClone(value);
      if (this.keyPath !== null) key = at(copy, this.keyPath);
      if (key === undefined && this.autoIncrement) {
        key = data.next++;
        if (this.keyPath !== null) copy[this.keyPath] = key;
      }
      if (key === undefined || key === null) throw failure("DataError", "No key for the value");
      if (typeof key === "number") data.next = Math.max(data.next, Math.floor(key) + 1);
      let i = 0;
      while (i < data.records.length && compare(data.records[i][0], key) < 0) i++;
      const there = i < data.records.length && compare(data.records[i][0], key) === 0;
      if (there && !replace) throw failure("ConstraintError", "The key is already there");
      data.records.splice(i, there ? 1 : 0, [key, copy]);
      return key;
    }
    put(value, key) { return this.transaction._request(this, () => this._put(value, key, true)); }
    add(value, key) { return this.transaction._request(this, () => this._put(value, key, false)); }
    delete(query) {
      return this.transaction._request(this, () => {
        const match = matcher(query);
        this._data.records = this._data.records.filter((r) => !match(r[0]));
      });
    }
    clear() { return this.transaction._request(this, () => { this._data.records = []; }); }
    createIndex(name, keyPath, options = {}) {
      this._data.indexes.set(name, { keyPath, unique: !!options.unique, multiEntry: !!options.multiEntry });
      return this.index(name);
    }
    deleteIndex(name) { this._data.indexes.delete(name); }
    index(name) {
      const options = this._data.indexes.get(name);
      if (!options) throw failure("NotFoundError", "No index " + name);
      return new Index(this, name, options);
    }
  }

  class Index extends Source {
    constructor(store, name, options) {
      super();
      Object.assign(this, { store, name, objectStore: store, transaction: store.transaction }, options);
    }
    _find(query) {
      const match = matcher(query);
      const rows = [];
      for (const [primary, value] of this.store._data.records) {
        const found = at(value, this.keyPath);
        for (const key of this.multiEntry && Array.isArray(found) ? found : [found])
          if (key !== undefined && match(key)) rows.push([key, value, primary]);
      }
      return rows.sort((a, b) => compare(a[0], b[0]));
    }
  }

  class Database extends g.EventTarget {
    constructor(data) { super(); this._data = data; this.name = data.name; }
    get version() { return this._data.version; }
    get objectStoreNames() { return list([...this._data.stores.keys()].sort()); }
    createObjectStore(name, options = {}) {
      this._data.stores.set(name, { keyPath: options.keyPath ?? null, autoIncrement: !!options.autoIncrement,
                                    next: 1, indexes: new Map(), records: [] });
      return this._upgrade.objectStore(name);
    }
    deleteObjectStore(name) { this._data.stores.delete(name); }
    transaction(names, mode = "readonly") {
      if (this._upgrade && !this._upgrade._over) return this._upgrade;
      return new Transaction(this, typeof names === "string" ? [names] : [...names], mode);
    }
    close() {}
  }

  const load = (name) => {
    let data = opened.get(name);
    if (!data) {
      const saved = __storeGet(2, name);
      data = saved ? { name, ...unpack(saved) } : { name, version: 0, stores: new Map() };
      opened.set(name, data);
    }
    return data;
  };
  g.indexedDB = {
    open(name, version) {
      const request = new Request(null, null);
      later(() => {
        const data = load(String(name));
        const database = new Database(data);
        const old = data.version;
        const wanted = version ?? (old || 1);
        if (wanted < old) {
          request.error = failure("VersionError", "The database is newer");
          return request._done("error");
        }
        request.result = database;
        const finish = () => {
          database._upgrade = null;
          request.transaction = null;
          request._done("success");
        };
        if (wanted === old) return finish();
        data.version = wanted;
        const upgrade = (database._upgrade = new Transaction(database, data.stores.keys(), "versionchange"));
        request.transaction = upgrade;
        upgrade.addEventListener("complete", finish);
        request._done("upgradeneeded", { oldVersion: old, newVersion: wanted });
      });
      return request;
    },
    deleteDatabase(name) {
      const request = new Request(null, null);
      opened.delete(String(name));
      __storeRemove(2, String(name));
      later(() => request._done("success"));
      return request;
    },
    databases: () => Promise.resolve(__storeKeys(2).map((name) => ({ name, version: load(name).version }))),
    cmp: compare,
  };
  g.IDBDatabase = Database;
  g.IDBTransaction = Transaction;
  g.IDBObjectStore = ObjectStore;
  g.IDBIndex = Index;
  g.IDBRequest = g.IDBOpenDBRequest = Request;

  // ---- WebAssembly ---------------------------------------------------------
  class CompileError extends Error { get name() { return "CompileError"; } }
  class LinkError extends Error { get name() { return "LinkError"; } }
  class RuntimeError extends Error { get name() { return "RuntimeError"; } }
  const external = new WeakSet();  // views of wasm memory
  // Such a view may not move to another buffer: it would outlive the memory.
  for (const method of ["transfer", "transferToFixedLength", "transferToImmutable"]) {
    const original = ArrayBuffer.prototype[method];
    if (original) ArrayBuffer.prototype[method] = function (...args) {
      if (external.has(this)) throw new TypeError("WebAssembly memory cannot be detached");
      return original.apply(this, args);
    };
  }
  const asText = (x) => (typeof x === "bigint" ? String(BigInt.asIntN(64, x)) : String(Number(x)));
  const asValue = (t) => {
    const body = t.slice(1);
    if (t[0] === "l") return BigInt(body);
    if (t[0] === "i") return Number(body);
    if (t[0] === "f") return body === "inf" ? Infinity : body === "-inf" ? -Infinity : Number(body);
    return null;
  };
  const trap = (run) => {
    try { return run(); } catch (e) { throw new RuntimeError(e.message); }
  };
  const PAGE = 65536;

  class Memory {
    constructor({ initial = 0, maximum } = {}) {
      this._bound = null;  // [instance, name] once wasm owns it
      this._buffer = new ArrayBuffer(initial * PAGE);
      this._maximum = maximum;
    }
    get buffer() {
      if (this._bound && !this._buffer) {
        const [instance, name] = this._bound;
        this._span = __wasmSpan(instance.id, name);
        this._buffer = __wasmView(instance.id, name);
        external.add(this._buffer);
      }
      return this._buffer;
    }
    grow(pages) {
      const before = this.buffer.byteLength / PAGE;
      if (this._bound) {
        const [instance, name] = this._bound;
        try { __wasmGrow(instance.id, name, pages); } catch (e) { throw new RangeError(e.message); }
        instance.refresh();
      } else {
        if (this._maximum !== undefined && before + pages > this._maximum) throw new RangeError("Too many pages");
        const bigger = new ArrayBuffer((before + pages) * PAGE);
        new Uint8Array(bigger).set(new Uint8Array(this._buffer));
        this._buffer = bigger;
      }
      return before;
    }
    _bind(instance, name) {
      const old = this._bound ? null : this._buffer;
      this._bound = [instance, name];
      this._buffer = null;
      instance.memories.push(this);
      if (old?.byteLength) {
        const missing = old.byteLength / PAGE - this.buffer.byteLength / PAGE;
        if (missing > 0) this.grow(missing);
        new Uint8Array(this.buffer).set(new Uint8Array(old));
      }
    }
  }

  class Global {
    constructor(descriptor, value = 0) {
      this._value = descriptor?.value === "i64" ? BigInt(value) : value;
      this.mutable = !!descriptor?.mutable;
    }
    get value() { return this._read ? this._read() : this._value; }
    set value(v) {
      if (this._read || !this.mutable) throw new TypeError("This global cannot be changed");
      this._value = v;
    }
    valueOf() { return this.value; }
  }

  class Table {
    constructor() { this._items = []; }
    get(i) { return this._instance ? this._instance.entry(this._name, i) : this._items[i] ?? null; }
    set(i, v) { this._items[i] = v; }
    grow() { throw new RangeError("Tables cannot grow here"); }
  }

  class Module {
    constructor(source) {
      try { this._id = __wasmCompile(new Uint8Array(bytes(source))); } catch (e) { throw new CompileError(e.message); }
    }
    static imports(m) { return __wasmShape(m._id, false).map(([module, name, kind]) => ({ module, name, kind })); }
    static exports(m) { return __wasmShape(m._id, true).map(([name, kind]) => ({ name, kind })); }
  }

  class Running {
    constructor(module, imports) {
      this.memories = [];
      this.functions = [];
      this.entries = new Map();
      const shared = [];
      const values = __wasmShape(module._id, false).map(([from, name, kind], i) => {
        const item = imports?.[from]?.[name];
        if (item === undefined) throw new LinkError("Missing import " + from + "." + name);
        if (kind === "function") {
          if (typeof item !== "function") throw new LinkError(from + "." + name + " is not a function");
          this.functions[i] = item;
        } else if (kind === "memory") {
          if (!(item instanceof Memory)) throw new LinkError(from + "." + name + " is not a memory");
          shared.push([item, "#" + i]);
        } else if (kind === "global") {
          return asText(item instanceof Global ? item.value : item);
        }
        return "0";
      });
      try { this.id = __wasmInstantiate(module._id, values); } catch (e) { throw new LinkError(e.message); }
      shared.forEach(([memory, name]) => memory._bind(this, name));
    }
    // Drops the views of memories that moved.
    refresh() {
      for (const m of this.memories)
        if (m._buffer && __wasmSpan(this.id, m._bound[1]) !== m._span) {
          external.delete(m._buffer);
          __wasmDetach(m._buffer);
          m._buffer = null;
        }
    }
    call(name, args) {
      let out = trap(() => __wasmCall(this.id, name, args.map(asText)));
      for (;;) {
        this.refresh();
        if (out[0] === "ok") break;
        let result;
        try { result = this.functions[out[1]](...out.slice(2).map(asValue)); } catch (e) {
          __wasmAbandon(this.id);
          throw e;
        }
        const list = result === undefined ? [] : Array.isArray(result) ? result : [result];
        out = trap(() => __wasmResume(this.id, list.map(asText)));
      }
      const results = out.slice(1).map(asValue);
      return results.length > 1 ? results : results[0];
    }
    entry(table, index) {
      const name = table + "\u0001" + index;
      let fn = this.entries.get(name);
      if (!fn) this.entries.set(name, (fn = (...args) => this.call(name, args)));
      return fn;
    }
  }

  class Instance {
    constructor(module, imports) {
      const running = new Running(module, imports);
      const exports = Object.create(null);
      for (const [name, kind] of __wasmShape(module._id, true)) {
        if (kind === "function") exports[name] = (...args) => running.call(name, args);
        else if (kind === "memory") {
          const memory = running.memories.find((m) => m._bound[1] === name) ?? new Memory();
          if (!memory._bound) memory._bind(running, name);
          exports[name] = memory;
        } else if (kind === "table") {
          exports[name] = Object.assign(new Table(), { _instance: running, _name: name });
        } else {
          const global = new Global({ mutable: false });
          global._read = () => asValue(__wasmGlobal(running.id, name));
          exports[name] = global;
        }
      }
      this.exports = Object.freeze(exports);
    }
  }

  const instantiate = (source, imports) => new Promise((resolve) => {
    if (source instanceof Module) return resolve(new Instance(source, imports));
    const module = new Module(source);
    resolve({ module, instance: new Instance(module, imports) });
  });
  const downloaded = async (source) => (await source).arrayBuffer();
  g.WebAssembly = {
    Module, Instance, Memory, Global, Table, CompileError, LinkError, RuntimeError,
    compile: (source) => new Promise((resolve) => resolve(new Module(source))),
    instantiate,
    validate(source) { try { new Module(source); return true; } catch { return false; } },
    compileStreaming: async (source) => new Module(await downloaded(source)),
    instantiateStreaming: async (source, imports) => instantiate(await downloaded(source), imports),
  };

  // ---- WebSocket -----------------------------------------------------------
  const sockets = new Map();  // id -> WebSocket
  g.__newSocketId = () => ++socketId;
  class WebSocket extends g.EventTarget {
    constructor(url, protocols = []) {
      super();
      const target = new URL(String(url), location.href);
      const scheme = target.href.slice(0, target.href.indexOf(":"));
      const secured = { http: "ws", https: "wss", ws: "ws", wss: "wss" }[scheme];
      if (!secured) throw failure("SyntaxError", "Not a WebSocket address: " + url);
      this.url = secured + target.href.slice(scheme.length);
      Object.assign(this, { readyState: 0, protocol: "", extensions: "", bufferedAmount: 0, binaryType: "blob",
                            onopen: null, onmessage: null, onerror: null, onclose: null });
      this._id = g.__newSocketId();
      sockets.set(this._id, this);
      __wsOpen(this._id, this.url, [protocols].flat().map(String));
    }
    send(data) {
      if (this.readyState === 0) throw failure("InvalidStateError", "The socket is not open yet");
      if (this.readyState !== 1) return;
      if (typeof data === "string") __wsSend(this._id, data, false);
      else __wsSend(this._id, toBase64(data instanceof Blob ? data._bytes : bytes(data)), true);
    }
    close(code, reason) {
      if (this.readyState > 1) return;
      this.readyState = 2;
      __wsClose(this._id, code ?? 1000, String(reason ?? ""));
    }
  }
  for (const [name, value] of ["CONNECTING", "OPEN", "CLOSING", "CLOSED"].map((n, i) => [n, i]))
    WebSocket[name] = WebSocket.prototype[name] = value;
  g.WebSocket = WebSocket;
  g.__wsEvent = (id, kind, data, binary, code) => {
    const socket = sockets.get(id);
    if (!socket) return;
    let event;
    if (kind === "open") {
      socket.readyState = 1;
      socket.protocol = data;
      event = new g.Event("open");
    } else if (kind === "message") {
      let value = data;
      if (binary) {
        const raw = fromBase64(data);
        value = socket.binaryType === "arraybuffer" ? raw.buffer : new Blob([raw]);
      }
      event = new g.MessageEvent("message", { data: value, origin: new URL(socket.url).origin });
    } else if (kind === "error") {
      event = new g.Event("error");
    } else {
      socket.readyState = 3;
      sockets.delete(id);
      event = Object.assign(new g.Event("close"), { code, reason: data, wasClean: code !== 1006 });
    }
    socket.dispatchEvent(event);
  };

  // ---- WebRTC --------------------------------------------------------------
  // Data channels only. The transport is native: orders go out through __rtc,
  // news come back to __rtcEvent.
  const peers = new Map();  // id -> RTCPeerConnection
  let peerId = 0, channelId = 0, askId = 0;
  const order = (pc, command, data = "", binary = false) => __rtc(pc._id, JSON.stringify(command), data, binary);
  const emit = (target, type, extra) => target.dispatchEvent(Object.assign(new g.Event(type), extra));

  class RTCSessionDescription {
    constructor(init = {}) { this.type = init.type; this.sdp = init.sdp ?? ""; }
    toJSON() { return { type: this.type, sdp: this.sdp }; }
  }
  class RTCIceCandidate {
    constructor(init = {}) {
      this.candidate = init.candidate ?? "";
      this.sdpMid = init.sdpMid ?? null;
      this.sdpMLineIndex = init.sdpMLineIndex ?? null;
    }
    toJSON() { return { candidate: this.candidate, sdpMid: this.sdpMid, sdpMLineIndex: this.sdpMLineIndex }; }
  }

  class RTCDataChannel extends g.EventTarget {
    constructor(pc, label, options = {}) {
      super();
      Object.assign(this, {
        label: String(label), ordered: options.ordered ?? true, protocol: String(options.protocol ?? ""),
        negotiated: !!options.negotiated, id: options.negotiated ? options.id : null,
        maxRetransmits: options.maxRetransmits ?? null, maxPacketLifeTime: options.maxPacketLifeTime ?? null,
        readyState: "connecting", binaryType: "arraybuffer", bufferedAmount: 0, bufferedAmountLowThreshold: 0,
        onopen: null, onmessage: null, onerror: null, onclose: null, onbufferedamountlow: null, onclosing: null,
      });
      this._pc = pc;
    }
    send(data) {
      if (this.readyState !== "open") throw failure("InvalidStateError", "The channel is not open");
      const binary = typeof data !== "string";
      const raw = !binary ? new TextEncoder().encode(data) : data instanceof Blob ? data._bytes : bytes(data);
      if (raw.length > 262144) throw failure("TypeError", "The message is too large");
      this.bufferedAmount += raw.length;
      order(this._pc, { op: "send", ch: this._ch, binary }, binary ? toBase64(raw) : data, binary);
    }
    close() {
      if (this.readyState === "closing" || this.readyState === "closed") return;
      this.readyState = "closing";
      order(this._pc, { op: "closeChannel", ch: this._ch });
    }
  }

  class RTCPeerConnection extends g.EventTarget {
    constructor(configuration = {}) {
      super();
      Object.assign(this, {
        connectionState: "new", iceConnectionState: "new", iceGatheringState: "new", signalingState: "stable",
        localDescription: null, remoteDescription: null, canTrickleIceCandidates: null,
        onnegotiationneeded: null, onicecandidate: null, onicegatheringstatechange: null,
        oniceconnectionstatechange: null, onconnectionstatechange: null, onsignalingstatechange: null,
        ondatachannel: null, ontrack: null,
      });
      this._id = ++peerId;
      this._channels = new Map();  // number -> RTCDataChannel
      this._asked = new Map();     // token -> [resolve, reject]
      this._configuration = configuration;
      this._candidates = [];
      this._stats = { local: "", remote: "", localType: "host", sent: 0, received: 0 };
      this.sctp = { maxMessageSize: 262144, state: "connecting" };
      peers.set(this._id, this);
      const iceServers = [configuration.iceServers ?? []].flat().flatMap((s) => [s.urls ?? s.url ?? []].flat()
        .map((url) => ({ url: String(url), username: String(s.username ?? ""), credential: String(s.credential ?? "") })));
      order(this, { op: "create", iceServers, policy: String(configuration.iceTransportPolicy ?? "all") });
    }
    getConfiguration() { return this._configuration; }
    setConfiguration(configuration) { this._configuration = configuration; }
    _closed() { return this.signalingState === "closed"; }
    _ask(command) {
      if (this._closed()) return Promise.reject(failure("InvalidStateError", "The connection is closed"));
      return new Promise((resolve, reject) => {
        this._asked.set(++askId, [resolve, reject]);
        order(this, { ...command, token: askId });
      });
    }
    _state(name, value) {
      if (this[name] === value) return;
      this[name] = value;
      emit(this, name.toLowerCase() + "change");
    }
    createDataChannel(label, options) {
      if (this._closed()) throw failure("InvalidStateError", "The connection is closed");
      const channel = new RTCDataChannel(this, label, options);
      channel._ch = ++channelId;
      const first = this._channels.size === 0;
      this._channels.set(channel._ch, channel);
      order(this, {
        op: "channel", ch: channel._ch, label: channel.label, ordered: channel.ordered, protocol: channel.protocol,
        maxRetransmits: channel.maxRetransmits, maxPacketLifeTime: channel.maxPacketLifeTime,
        negotiated: channel.negotiated ? channel.id : null,
      });
      if (first && !this.localDescription)
        setTimeout(() => {
          if (this.signalingState === "stable" && !this.localDescription) emit(this, "negotiationneeded");
        }, 0);
      return channel;
    }
    async createOffer() {
      const { sdp } = await this._ask({ op: "offer" });
      return { type: "offer", sdp };
    }
    async createAnswer() {
      if (this.signalingState !== "have-remote-offer" || !this._answer)
        throw failure("InvalidStateError", "There is no offer to answer");
      return { type: "answer", sdp: this._answer };
    }
    async setLocalDescription(description) {
      const type = description?.type ?? (this.signalingState === "have-remote-offer" ? "answer" : "offer");
      if (type === "rollback") {
        order(this, { op: "rollback" });
        this.localDescription = null;
        this._state("signalingState", "stable");
        return;
      }
      if (!description?.sdp) description = type === "answer" ? await this.createAnswer() : await this.createOffer();
      if (this._closed()) throw failure("InvalidStateError", "The connection is closed");
      this.localDescription = new RTCSessionDescription(description);
      this._state("signalingState", type === "offer" ? "have-local-offer" : "stable");
      if (this.iceGatheringState === "new") setTimeout(() => this._gathered(), 0);
    }
    // Candidates were collected before the description was made.
    _gathered() {
      if (this._closed() || this.iceGatheringState !== "new") return;
      this._state("iceGatheringState", "gathering");
      const mid = /a=mid:(\S+)/.exec(this.localDescription?.sdp ?? "")?.[1] ?? "0";
      for (const candidate of this._candidates) {
        const line = candidate.replace(/^a=/, "").trim();
        emit(this, "icecandidate", {
          candidate: new RTCIceCandidate({ candidate: line, sdpMid: mid, sdpMLineIndex: 0 }),
        });
      }
      this._state("iceGatheringState", "complete");
      emit(this, "icecandidate", { candidate: null });
    }
    async setRemoteDescription(description) {
      const type = description?.type;
      if (type === "rollback") {
        this.remoteDescription = null;
        this._state("signalingState", "stable");
        return;
      }
      if (type === "offer") {
        const { sdp } = await this._ask({ op: "answer", sdp: String(description.sdp) });
        this._answer = sdp;
        this.remoteDescription = new RTCSessionDescription(description);
        this.canTrickleIceCandidates = /a=ice-options:.*trickle/.test(description.sdp);
        this._state("signalingState", "have-remote-offer");
      } else {
        if (this.signalingState !== "have-local-offer")
          throw failure("InvalidStateError", "No offer was made");
        await this._ask({ op: "accept", sdp: String(description.sdp) });
        this.remoteDescription = new RTCSessionDescription(description);
        this.canTrickleIceCandidates = /a=ice-options:.*trickle/.test(description.sdp);
        this._state("signalingState", "stable");
      }
    }
    addIceCandidate(candidate) {
      if (candidate?.candidate && !this._closed())
        order(this, { op: "candidate", candidate: String(candidate.candidate) });
      return Promise.resolve();
    }
    getStats() {
      const s = this._stats;
      return Promise.resolve(new Map([
        ["T", { id: "T", type: "transport", bytesSent: s.sent, bytesReceived: s.received, selectedCandidatePairId: "P" }],
        ["L", { id: "L", type: "local-candidate", address: s.local, candidateType: s.localType, protocol: "udp" }],
        ["R", { id: "R", type: "remote-candidate", address: s.remote, candidateType: "host", protocol: "udp" }],
        ["P", { id: "P", type: "candidate-pair", localCandidateId: "L", remoteCandidateId: "R",
                state: this.connectionState === "connected" ? "succeeded" : "in-progress",
                nominated: this.connectionState === "connected", bytesSent: s.sent, bytesReceived: s.received }],
      ]));
    }
    getSenders() { return []; }
    getReceivers() { return []; }
    getTransceivers() { return []; }
    addTrack() { throw failure("NotSupportedError", "Audio and video are not supported"); }
    addTransceiver() { throw failure("NotSupportedError", "Audio and video are not supported"); }
    removeTrack() {}
    restartIce() {}
    close() {
      if (this._closed()) return;
      this.signalingState = this.connectionState = this.iceConnectionState = this.sctp.state = "closed";
      for (const channel of this._channels.values()) channel.readyState = "closed";
      for (const [, reject] of this._asked.values()) reject(failure("InvalidStateError", "The connection is closed"));
      this._asked.clear();
      order(this, { op: "close" });
    }
    _channelClosed(channel) {
      this._channels.delete(channel._ch);
      if (channel.readyState === "closed") return;
      channel.readyState = "closed";
      emit(channel, "close");
    }
    _news(news, data) {
      const channel = this._channels.get(news.ch);
      const asked = this._asked.get(news.token);
      this._asked.delete(news.token);
      switch (news.ev) {
        case "sdp":
          this._candidates = news.candidates;
          asked?.[0](news);
          break;
        case "ok": asked?.[0](news); break;
        case "error":
          console.warn("WebRTC: " + news.message);
          asked?.[1](failure("OperationError", news.message));
          break;
        case "ice":
          this._state("iceConnectionState", news.state);
          if (news.state === "disconnected") this._state("connectionState", "disconnected");
          else if (this._up && news.state !== "checking") this._state("connectionState", "connected");
          else if (news.state === "checking") this._state("connectionState", "connecting");
          break;
        case "connected":
          this._up = true;
          this.sctp.state = "connected";
          Object.assign(this._stats, { local: news.local, localType: news.localType, remote: news.remote });
          if (this.iceConnectionState !== "completed") this._state("iceConnectionState", "connected");
          this._state("connectionState", "connected");
          break;
        case "open": {
          let opened = channel;
          if (news.remote) {
            opened = new RTCDataChannel(this, news.label, { ordered: news.ordered, protocol: news.protocol });
            opened._ch = news.ch;
            this._channels.set(news.ch, opened);
          }
          if (!opened || opened.readyState !== "connecting") break;
          opened.id = news.id;
          opened.readyState = "open";
          if (news.remote) emit(this, "datachannel", { channel: opened });
          emit(opened, "open");
          break;
        }
        case "message": {
          if (channel?.readyState !== "open") break;
          this._stats.received += data.length;
          const value = !news.binary ? new TextDecoder().decode(data)
            : channel.binaryType === "blob" ? new Blob([data]) : data.buffer;
          channel.dispatchEvent(new g.MessageEvent("message", { data: value }));
          break;
        }
        case "sent": {
          if (!channel) break;
          this._stats.sent += news.bytes;
          const before = channel.bufferedAmount;
          channel.bufferedAmount = Math.max(0, before - news.bytes);
          if (before > channel.bufferedAmountLowThreshold && channel.bufferedAmount <= channel.bufferedAmountLowThreshold)
            emit(channel, "bufferedamountlow");
          break;
        }
        case "closed":
          if (channel) this._channelClosed(channel);
          break;
        case "failed":
          console.warn("WebRTC: " + news.message);
          this._state("iceConnectionState", "failed");
          this._state("connectionState", "failed");
          break;
        case "shut":
          peers.delete(this._id);
          if (this._closed()) break;
          // The other side ended it.
          for (const open of [...this._channels.values()]) this._channelClosed(open);
          if (this.connectionState !== "failed") this._state("connectionState", "closed");
          break;
        case "log": console.warn("WebRTC: " + news.message); break;
      }
    }
  }
  g.RTCPeerConnection = g.webkitRTCPeerConnection = RTCPeerConnection;
  g.RTCSessionDescription = RTCSessionDescription;
  g.RTCIceCandidate = RTCIceCandidate;
  g.RTCDataChannel = RTCDataChannel;
  g.__rtcEvent = (id, news, data) => peers.get(id)?._news(JSON.parse(news), fromBase64(data));

  // ---- Media Source --------------------------------------------------------
  // The bytes go to the browser's player, which answers with what it now holds.
  const MP4 = /^(video|audio)\/mp4$/;
  // Larger pictures are turned down: they are decoded without the video chip.
  const playable = (type) => {
    const [kind, ...parameters] = String(type).toLowerCase().split(";");
    if (!MP4.test(kind.trim())) return "";
    const text = parameters.join(";");
    const size = (name) => Number(new RegExp(name + "\\s*=\\s*(\\d+)").exec(text)?.[1] ?? 0);
    if (size("width") > 640 || size("height") > 480 || size("framerate") > 30) return "";
    const list = /codecs\s*=\s*"?([^";]*)/.exec(text)?.[1];
    if (!list) return "maybe";
    return list.split(",").every((c) => /^(avc1|mp4a\.40)/.test(c.trim())) ? "probably" : "";
  };
  const streams = new Map();
  const byId = new Map();
  const nothing = new Uint8Array(0);
  const timeRanges = (list) => ({
    length: list.length,
    start: (i) => list[i][0],
    end: (i) => list[i][1],
  });
  const announce = (target, name) => target.dispatchEvent(new g.Event(name));
  const wrong = (message) => failure("InvalidStateError", message);
  let sourceCount = 0, bufferCount = 0;

  class SourceBuffer extends g.EventTarget {
    constructor(source) {
      super();
      this._source = source;
      this._id = ++bufferCount;
      this._ranges = [];
      this._offset = 0;
      this.updating = false;
      this.mode = "segments";
      this.appendWindowStart = 0;
      this.appendWindowEnd = Infinity;
    }
    get buffered() { return timeRanges(this._ranges); }
    get timestampOffset() { return this._offset; }
    set timestampOffset(v) {
      this._offset = Number(v);
      __mse(this._source._id, this._id, "offset", nothing, this._offset, 0);
    }
    _start(command, data, a, b) {
      if (this.updating) throw wrong("the buffer is updating");
      if (this._source.readyState === "closed") throw wrong("the source is closed");
      this._source.readyState = "open";
      this.updating = true;
      __mse(this._source._id, this._id, command, data, a, b);
      announce(this, "updatestart");
    }
    appendBuffer(data) {
      const bytes = ArrayBuffer.isView(data)
        ? new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
        : new Uint8Array(data);
      this._start("append", bytes, 0, 0);
    }
    remove(from, to) { this._start("remove", nothing, Number(from), Math.min(Number(to), 1e12)); }
    abort() {
      this.updating = false;
      __mse(this._source._id, this._id, "abort", nothing, 0, 0);
    }
    changeType() {}
  }

  class MediaSource extends g.EventTarget {
    static isTypeSupported(type) { return playable(type) === "probably"; }
    constructor() {
      super();
      this._id = ++sourceCount;
      this._duration = NaN;
      this.readyState = "closed";
      const list = [];
      list.addEventListener = list.removeEventListener = () => {};
      this.sourceBuffers = this.activeSourceBuffers = list;
      byId.set(this._id, this);
    }
    get duration() { return this._duration; }
    set duration(v) {
      this._duration = Number(v);
      __mse(this._id, 0, "duration", nothing, this._duration, 0);
    }
    addSourceBuffer(type) {
      if (this.readyState !== "open") throw wrong("the source is not open");
      if (!MediaSource.isTypeSupported(type)) throw failure("NotSupportedError", "cannot play " + type);
      const buffer = new SourceBuffer(this);
      this.sourceBuffers.push(buffer);
      return buffer;
    }
    removeSourceBuffer(buffer) {
      const at = this.sourceBuffers.indexOf(buffer);
      if (at >= 0) this.sourceBuffers.splice(at, 1);
    }
    endOfStream() {
      if (this.readyState !== "open") throw wrong("the source is not open");
      this.readyState = "ended";
      __mse(this._id, 0, "end", nothing, 0, 0);
      setTimeout(() => announce(this, "sourceended"), 0);
    }
    setLiveSeekableRange() {}
    clearLiveSeekableRange() {}
  }
  g.MediaSource = MediaSource;
  g.SourceBuffer = SourceBuffer;

  g.__mseEvent = (id, track, name, ranges) => {
    const source = byId.get(id);
    if (!source) return;
    if (name === "sourceopen") {
      source.readyState = "open";
      return announce(source, name);
    }
    const buffer = source.sourceBuffers.find((b) => b._id === track);
    if (!buffer) return;
    buffer._ranges = [];
    for (let i = 0; i + 1 < ranges.length; i += 2) buffer._ranges.push([ranges[i], ranges[i + 1]]);
    buffer.updating = false;
    if (name === "full") return announce(buffer, "error"), announce(buffer, "updateend");
    announce(buffer, "update");
    announce(buffer, "updateend");
  };

  // ---- files -----------------------------------------------------------------
  class Blob {
    constructor(parts = [], options = {}) {
      const chunks = Array.from(parts, (p) => (p instanceof Blob ? p._bytes
        : p instanceof ArrayBuffer || ArrayBuffer.isView(p) ? bytes(p) : new TextEncoder().encode(String(p))));
      const all = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
      chunks.reduce((at, c) => (all.set(c, at), at + c.length), 0);
      this._bytes = all;
      this.type = String(options.type ?? "").toLowerCase();
    }
    get size() { return this._bytes.length; }
    slice(start, end, type) { return new Blob([this._bytes.slice(start, end)], { type }); }
    arrayBuffer() { return Promise.resolve(this._bytes.slice().buffer); }
    bytes() { return Promise.resolve(this._bytes.slice()); }
    text() { return Promise.resolve(new TextDecoder().decode(this._bytes)); }
  }
  class File extends Blob {
    constructor(parts, name, options = {}) {
      super(parts, options);
      this.name = String(name);
      this.lastModified = options.lastModified ?? Date.now();
    }
  }
  const dataUrl = (blob) => "data:" + (blob.type || "application/octet-stream") + ";base64," + toBase64(blob._bytes);
  class FileReader extends g.EventTarget {
    constructor() {
      super();
      Object.assign(this, { readyState: 0, result: null, error: null, onload: null, onloadend: null, onerror: null });
    }
    _read(make) {
      this.readyState = 1;
      setTimeout(() => {
        this.result = make();
        this.readyState = 2;
        this.dispatchEvent(new g.Event("load"));
        this.dispatchEvent(new g.Event("loadend"));
      }, 0);
    }
    readAsArrayBuffer(blob) { this._read(() => blob._bytes.slice().buffer); }
    readAsText(blob) { this._read(() => new TextDecoder().decode(blob._bytes)); }
    readAsDataURL(blob) { this._read(() => dataUrl(blob)); }
  }
  g.Blob = Blob;
  g.File = File;
  g.FileReader = FileReader;
  g.URL.createObjectURL = (object) => {
    if (!(object instanceof g.MediaSource)) return dataUrl(object);
    const address = "blob:kyanite-mse/" + object._id;
    streams.set(address, object);
    return address;
  };
  // A revoked stream stays usable by the element that already has it.
  g.URL.revokeObjectURL = () => {};

  // ---- small things --------------------------------------------------------
  g.Option = function Option(text, value, defaultSelected, selected) {
    const option = document.createElement("option");
    if (text !== undefined) option.textContent = text;
    if (value !== undefined) option.setAttribute("value", value);
    if (defaultSelected) option.setAttribute("selected", "");
    if (selected !== undefined) option.selected = !!selected;
    return option;
  };
  g.Notification = class Notification {
    static permission = "denied";
    static requestPermission() { return Promise.resolve("denied"); }
    close() {}
  };
  navigator.storage = {
    estimate: () => Promise.resolve({ usage: 0, quota: 5 * 1024 * 1024 }),
    persist: () => Promise.resolve(true),
    persisted: () => Promise.resolve(true),
  };
  if (g.AbortSignal) g.AbortSignal.timeout ||= (ms) => {
    const controller = new g.AbortController();
    setTimeout(() => controller.abort(failure("TimeoutError", "Timed out")), ms);
    return controller.signal;
  };

  // ---- elements the prelude leaves bare ------------------------------------
  const method = (cls, name, value) => Object.defineProperty(cls.prototype, name,
    { value, writable: true, configurable: true });
  const property = (cls, name, get, set) => Object.defineProperty(cls.prototype, name,
    { get, set, configurable: true });
  const Select = g.HTMLSelectElement, Dialog = g.HTMLDialogElement, Form = g.HTMLFormElement;
  method(Select, "add", function (option, before) {
    const at = typeof before === "number" ? this.options[before] : before;
    at ? at.parentNode.insertBefore(option, at) : this.appendChild(option);
  });
  method(Select, "item", function (i) { return this.options[i] ?? null; });
  const removeSelf = g.Element.prototype.remove;
  method(Select, "remove", function (i) {
    if (i === undefined) removeSelf.call(this); else this.options[i]?.remove();
  });
  property(Select, "selectedOptions", function () { return this.options.filter((o) => o.selected); });

  // A dialog is drawn over the page; the style is added the first time.
  let styled = false;
  const style = () => {
    if (styled || !document.head) return;
    styled = true;
    const sheet = document.createElement("style");
    sheet.textContent = ":where(dialog[open]){display:block}:where(dialog[data-kyanite-modal]){position:fixed;" +
      "left:0;right:0;top:8%;margin:0 auto;max-height:84%;overflow:auto;z-index:2147483646}";
    document.head.appendChild(sheet);
  };
  const open = (dialog, modal) => {
    style();
    if (modal) dialog.setAttribute("data-kyanite-modal", "");
    dialog.setAttribute("open", "");
  };
  property(Dialog, "open", function () { return this.hasAttribute("open"); },
           function (v) { v ? open(this, false) : this.close(); });
  property(Dialog, "returnValue", function () { return this._returned ?? ""; }, function (v) { this._returned = String(v); });
  method(Dialog, "show", function () { open(this, false); });
  method(Dialog, "showModal", function () { open(this, true); });
  method(Dialog, "close", function (value) {
    if (!this.open) return;
    if (value !== undefined) this.returnValue = value;
    this.removeAttribute("open");
    this.removeAttribute("data-kyanite-modal");
    setTimeout(() => this.dispatchEvent(new g.Event("close")), 0);
  });
  // `<form method="dialog">` closes its dialog instead of sending anything.
  document.addEventListener("submit", (event) => {
    const form = event.target;
    const by = event.submitter;
    const how = (by?.getAttribute("formmethod") || form.getAttribute("method") || "").toLowerCase();
    if (how !== "dialog" || event.defaultPrevented) return;
    event.preventDefault();
    form.closest("dialog")?.close(by?.value);
  });

  const invalid = (el) => el.hasAttribute("required") && !el.disabled
    && (el.type === "checkbox" ? !el.checked : !el.value);
  method(Form, "checkValidity", function () { return ![...this.elements].some(invalid); });
  method(Form, "reportValidity", Form.prototype.checkValidity);
  for (const cls of [g.HTMLInputElement, g.HTMLTextAreaElement, Select]) {
    method(cls, "setCustomValidity", function () {});
    method(cls, "checkValidity", function () { return !invalid(this); });
    method(cls, "reportValidity", function () { return !invalid(this); });
  }
  property(g.HTMLInputElement, "valueAsNumber", function () { return this.value === "" ? NaN : Number(this.value); },
           function (v) { this.value = v; });
  // Files can be given to an input by script, through a DataTransfer.
  class FileList extends Array {
    item(i) { return this[i] ?? null; }
  }
  const given = new WeakMap();
  property(g.HTMLInputElement, "files",
    function () { return this.type !== "file" ? null : given.get(this) ?? new FileList(); },
    function (list) { if (this.type === "file" && list instanceof FileList) given.set(this, list); });
  // As in browsers, emptying the value of a file input forgets the files.
  let owner = g.HTMLInputElement.prototype, value;
  while (owner && !(value = Object.getOwnPropertyDescriptor(owner, "value"))) owner = Object.getPrototypeOf(owner);
  if (value?.set) property(g.HTMLInputElement, "value", value.get, function (v) {
    if (this.type === "file" && v === "") given.delete(this);
    value.set.call(this, v);
  });
  g.FileList = FileList;
  g.DataTransfer = class DataTransfer {
    constructor() {
      const data = new Map(), files = new FileList();
      const items = [];
      items.add = (thing, type) => {
        if (thing instanceof g.File) { files.push(thing); items.push({ kind: "file", type: thing.type, getAsFile: () => thing }); }
        else { data.set(String(type), String(thing)); items.push({ kind: "string", type: String(type), getAsFile: () => null }); }
        return items[items.length - 1];
      };
      items.clear = () => { items.length = 0; files.length = 0; data.clear(); };
      items.remove = (i) => {
        const [gone] = items.splice(i, 1);
        if (gone?.kind === "file") files.splice(files.indexOf(gone.getAsFile()), 1);
        else if (gone) data.delete(gone.type);
      };
      Object.assign(this, { items, files, dropEffect: "none", effectAllowed: "all" });
      this.setData = (type, text) => void data.set(String(type), String(text));
      this.getData = (type) => data.get(String(type)) ?? "";
      this.clearData = (type) => void (type === undefined ? data.clear() : data.delete(String(type)));
      Object.defineProperty(this, "types", { get: () => [...data.keys(), ...(files.length ? ["Files"] : [])] });
    }
  };

  for (const part of ["protocol", "host", "hostname", "port", "pathname", "search", "hash", "origin"])
    property(g.HTMLAnchorElement, part, function () {
      return this.hasAttribute("href") ? new URL(this.getAttribute("href"), location.href)[part] : "";
    });
  method(g.Element, "setPointerCapture", function () {});
  method(g.Element, "releasePointerCapture", function () {});
  method(g.Element, "requestFullscreen", () => Promise.reject(failure("NotSupportedError", "No full screen")));
  const media = g.HTMLVideoElement;
  for (const cls of [media, g.HTMLAudioElement]) {
    // MP4 with H.264 and AAC.
    method(cls, "canPlayType", (type) => playable(type));
    method(cls, "play", function () {
      this.__state.paused = false;
      __media(this._h, "play", 0);
      return Promise.resolve();
    });
    method(cls, "pause", function () {
      this.__state.paused = true;
      __media(this._h, "pause", 0);
    });
    method(cls, "load", function () {});
    property(cls, "__state", function () {
      return this.__media ??= { position: 0, duration: NaN, width: 0, height: 0, paused: true,
                                ended: false, muted: this.hasAttribute("muted"), ready: 0 };
    });
    property(cls, "currentTime", function () { return this.__state.position; }, function (v) {
      this.__state.position = Number(v);
      __media(this._h, "seek", Number(v));
      this.__state.seeking = true;
      setTimeout(() => {
        this.__state.seeking = false;
        for (const name of ["seeking", "timeupdate", "seeked"]) this.dispatchEvent(new g.Event(name));
      }, 0);
    });
    property(cls, "seeking", function () { return !!this.__state.seeking; });
    // Of a stream: what every one of its buffers holds.
    property(cls, "buffered", function () {
      const source = streams.get(this.getAttribute("src"));
      if (!source) return timeRanges([]);
      let common = null;
      for (const buffer of source.sourceBuffers) {
        const held = buffer._ranges;
        common = common === null ? held : common.flatMap(([a, b]) => held
          .map(([c, d]) => [Math.max(a, c), Math.min(b, d)]).filter(([from, to]) => to > from));
      }
      return timeRanges(common ?? []);
    });
    property(cls, "muted", function () { return this.__state.muted; }, function (v) {
      this.__state.muted = !!v;
      __media(this._h, "muted", v ? 1 : 0);
    });
    for (const name of ["duration", "paused", "ended"])
      property(cls, name, function () { return this.__state[name]; });
    property(cls, "readyState", function () { return this.__state.ready; });
  }
  property(media, "videoWidth", function () { return this.__state.width; });
  property(media, "videoHeight", function () { return this.__state.height; });
  g.Audio = function Audio(src) {
    const audio = document.createElement("audio");
    if (src) audio.setAttribute("src", src);
    return audio;
  };

  const channels = new Set();
  g.BroadcastChannel = class BroadcastChannel extends g.EventTarget {
    constructor(name) { super(); this.name = String(name); this.onmessage = null; channels.add(this); }
    postMessage(data) {
      const copy = pack(data);
      for (const other of channels)
        if (other !== this && other.name === this.name)
          setTimeout(() => other.dispatchEvent(message(unpack(copy))), 0);
    }
    close() { channels.delete(this); }
  };

  // ---- select ----------------------------------------------------------------
  // The renderer draws no options: the chosen one is shown through an
  // attribute, and a click opens a list of them over the page.
  let listStyled = false, choices = null;
  const listStyle = () => {
    if (listStyled || !document.head) return;
    listStyled = true;
    const sheet = document.createElement("style");
    sheet.textContent = ':where(select[data-kyanite-value])::after{content:attr(data-kyanite-value) " \\25BE"}' +
      "kyanite-options{position:fixed;left:0;right:0;top:0;bottom:0;background:rgba(0,0,0,.45);display:flex;" +
      "flex-direction:column;align-items:center;justify-content:center;z-index:2147483647}" +
      "kyanite-options>div{max-height:80%;overflow:auto;width:80%;max-width:360px;background:#fff;color:#111;" +
      "border-radius:10px;padding:6px 0;font:16px sans-serif;text-align:left}" +
      "kyanite-options p{margin:0;padding:11px 18px;cursor:pointer}" +
      "kyanite-options p[aria-selected=true]{background:#dbe7fb;font-weight:bold}";
    document.head.appendChild(sheet);
  };
  const label = (option) => (option?.getAttribute("label") || option?.textContent || "").trim();
  g.__afterTurn = () => {
    for (const select of document.querySelectorAll("select:not([multiple])")) {
      const text = label(select.options[select.selectedIndex]);
      if (select.getAttribute("data-kyanite-value") === text) continue;
      listStyle();
      select.setAttribute("data-kyanite-value", text);
    }
  };
  const closeList = () => { choices?.remove(); choices = null; };
  const openList = (select) => {
    closeList();
    listStyle();
    choices = document.createElement("kyanite-options");
    const box = choices.appendChild(document.createElement("div"));
    box.setAttribute("role", "listbox");
    [...select.options].forEach((option, i) => {
      const row = box.appendChild(document.createElement("p"));
      row.textContent = label(option) || "\u00a0";
      row.setAttribute("role", "option");
      row.setAttribute("aria-selected", String(i === select.selectedIndex));
      row.addEventListener("click", (event) => {
        event.stopPropagation();
        closeList();
        if (option.disabled || i === select.selectedIndex) return;
        select.selectedIndex = i;
        select.dispatchEvent(new g.Event("input", { bubbles: true }));
        select.dispatchEvent(new g.Event("change", { bubbles: true }));
      });
    });
    choices.addEventListener("click", (event) => { event.stopPropagation(); closeList(); });
    document.body.appendChild(choices);
  };
  document.addEventListener("click", (event) => {
    const select = event.target?.closest?.("select");
    if (select && !select.disabled && !select.multiple && !event.defaultPrevented) openList(select);
  });

  // ---- workers -----------------------------------------------------------
  // Each worker is another context, run between the turns of the page.
  const workers = new Map();  // id -> Worker
  const message = (data) => new g.MessageEvent("message", { data, origin: location.origin, ports: [] });
  g.Worker = class Worker extends g.EventTarget {
    constructor(url, options = {}) {
      super();
      this.onmessage = this.onerror = null;
      this._id = __workerStart(String(url), options.type === "module", String(options.name ?? ""));
      if (!this._id) throw failure("SecurityError", "Workers can only run code of this site that its Content-Security-Policy allows: " + url);
      workers.set(this._id, this);
    }
    postMessage(data) { if (workers.has(this._id)) __workerSend(this._id, pack(data)); }
    terminate() {
      workers.delete(this._id);
      __workerStop(this._id);
    }
  };
  g.__fromWorker = (id, data) => workers.get(id)?.dispatchEvent(message(unpack(data)));
  g.__workerFailed = (id, text) => workers.get(id)?.dispatchEvent(
    Object.assign(new g.ErrorEvent("error"), { message: text }));

  // Makes this context the inside of a worker.
  g.__enterWorker = (firstFetch, name) => {
    g.__setFetchIds(firstFetch);
    socketId = firstFetch;
    for (const gone of ["window", "document", "parent", "top", "frames", "Window", "alert", "confirm", "prompt",
                        "localStorage", "sessionStorage", "Worker", "__afterTurn",
                        "RTCPeerConnection", "webkitRTCPeerConnection"])
      delete g[gone];
    g.name = name;
    g.onmessage = g.onerror = null;
    g.postMessage = (data) => __workerOut(pack(data));
    let closed = false;
    g.close = () => { closed = true; };
    g.__deliver = (data) => { if (!closed) g.dispatchEvent(message(unpack(data))); };
    g.WorkerGlobalScope = g.DedicatedWorkerGlobalScope = function WorkerGlobalScope() {};
    g.importScripts = (...urls) => {
      for (const url of urls) __runScript(0, new URL(url, location.href).href, "", false, null);
    };
  };
})();
