// QuickJS has no `Intl`. This one covers English and Spanish, the languages of
// the browser; other locales are formatted as English.
(() => {
  "use strict";
  const g = globalThis;
  if (g.Intl) return;
  const tag = (locales) => {
    const first = String((Array.isArray(locales) ? locales[0] : locales) || g.navigator?.language || "en-US");
    return first.replace("_", "-");
  };
  const spanish = (locale) => /^es\b/i.test(locale);
  const known = (locales) => (locales === undefined ? [] : [locales].flat().map(String))
    .filter((l) => /^(en|es)\b/i.test(l));
  class Base {
    constructor(locales, options = {}) {
      this._locale = tag(locales);
      this._es = spanish(this._locale);
      this._o = { ...options };
    }
    resolvedOptions() { return { locale: this._locale, ...this._o }; }
    static supportedLocalesOf(locales) { return known(locales); }
  }
  // Callable with or without `new`, as the real ones.
  const service = (C) => {
    const F = function (locales, options) { return new C(locales, options); };
    F.prototype = C.prototype;
    F.supportedLocalesOf = C.supportedLocalesOf;
    return F;
  };

  const SYMBOLS = { USD: "$", EUR: "€", GBP: "£", JPY: "¥" };
  class NumberFormat extends Base {
    formatToParts(value) {
      const o = this._o, es = this._es;
      let n = Number(value);
      const style = o.style ?? "decimal";
      const parts = [], push = (type, v) => parts.push({ type, value: v });
      if (Number.isNaN(n)) return [{ type: "nan", value: "NaN" }];
      if (n < 0) push("minusSign", "-");
      n = Math.abs(n);
      if (style === "percent") n *= 100;
      let suffix = "";
      if (o.notation === "compact") {
        const units = es ? [[1e12, "\u00a0B"], [1e6, "\u00a0M"], [1e3, "\u00a0mil"]]
          : [[1e12, "T"], [1e9, "B"], [1e6, "M"], [1e3, "K"]];
        const unit = units.find(([size]) => n >= size);
        if (unit) { n /= unit[0]; suffix = unit[1]; }
      }
      const money = style === "currency";
      const min = o.minimumFractionDigits ?? (money ? (o.currency === "JPY" ? 0 : 2) : 0);
      const max = o.maximumFractionDigits
        ?? Math.max(min, money ? min : style === "percent" ? 0 : suffix ? (n < 100 ? 1 : 0) : 3);
      let text = n === Infinity ? "∞" : n.toFixed(max);
      if (text.includes(".")) {
        while (text.split(".")[1]?.length > min && text.endsWith("0")) text = text.slice(0, -1);
        text = text.replace(/\.$/, "");
      }
      let [whole, fraction] = text.split(".");
      whole = whole.padStart(o.minimumIntegerDigits ?? 1, "0");
      // Spanish does not group four digits.
      if (o.useGrouping !== false && whole.length > (es ? 4 : 3)) {
        const groups = whole.replace(/\B(?=(\d{3})+(?!\d))/g, " ").split(" ");
        groups.forEach((v, i) => { if (i) push("group", es ? "." : ","); push("integer", v); });
      } else push("integer", whole);
      if (fraction) { push("decimal", es ? "," : "."); push("fraction", fraction); }
      if (suffix) push("compact", suffix);
      if (style === "percent") { if (es) push("literal", "\u00a0"); push("percentSign", "%"); }
      if (money) {
        const symbol = SYMBOLS[o.currency] ?? o.currency;
        if (es) { push("literal", "\u00a0"); push("currency", symbol); }
        else parts.splice(parts[0].type === "minusSign" ? 1 : 0, 0, { type: "currency", value: symbol });
      }
      if (style === "unit") { push("literal", " "); push("unit", String(o.unit)); }
      return parts;
    }
    get format() { return (v) => this.formatToParts(v).map((p) => p.value).join(""); }
  }

  const MONTHS = {
    en: "January February March April May June July August September October November December".split(" "),
    es: "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre".split(" "),
  };
  const DAYS = {
    en: "Sunday Monday Tuesday Wednesday Thursday Friday Saturday".split(" "),
    es: "domingo lunes martes miércoles jueves viernes sábado".split(" "),
  };
  class DateTimeFormat extends Base {
    // Local time, or UTC; other time zones are not known here.
    formatToParts(value = Date.now()) {
      const date = new Date(value);
      if (Number.isNaN(date.getTime())) throw new RangeError("Invalid time value");
      const o = { ...this._o }, es = this._es, lang = es ? "es" : "en";
      const utc = /^(utc|etc\/utc|gmt)$/i.test(o.timeZone ?? "");
      const get = (part) => date[(utc ? "getUTC" : "get") + part]();
      if (o.dateStyle) Object.assign(o, {
        full: { weekday: "long", year: "numeric", month: "long", day: "numeric" },
        long: { year: "numeric", month: "long", day: "numeric" },
        medium: { year: "numeric", month: "short", day: "numeric" },
        short: { year: "2-digit", month: "numeric", day: "numeric" },
      }[o.dateStyle]);
      if (o.timeStyle) Object.assign(o, { hour: "numeric", minute: "2-digit" },
        o.timeStyle === "short" ? {} : { second: "2-digit" });
      if (!["weekday", "year", "month", "day", "hour", "minute", "second"].some((k) => o[k]))
        Object.assign(o, { year: "numeric", month: "numeric", day: "numeric" });
      const parts = [], push = (type, v) => parts.push({ type, value: String(v) });
      const text = (name, width) => (width === "long" ? name : width === "narrow" ? name[0] : name.slice(0, 3));
      const two = (n) => String(n).padStart(2, "0");
      const words = o.month === "long" || o.month === "short" || o.month === "narrow";
      const fields = {
        day: o.day && (() => push("day", o.day === "2-digit" ? two(get("Date")) : get("Date"))),
        month: o.month && (() => push("month", words ? text(MONTHS[lang][get("Month")], o.month)
          : o.month === "2-digit" ? two(get("Month") + 1) : get("Month") + 1)),
        year: o.year && (() => push("year", o.year === "2-digit" ? two(get("FullYear") % 100) : get("FullYear"))),
      };
      if (o.weekday) {
        push("weekday", text(DAYS[lang][get("Day")], o.weekday));
        if (fields.day || fields.month) push("literal", ", ");
      }
      const order = (es ? ["day", "month", "year"] : ["month", "day", "year"]).filter((k) => fields[k]);
      order.forEach((k, i) => {
        if (i) {
          const after = order[i - 1];
          push("literal", !words ? "/" : es ? " de " : after === "month" && k === "day" ? " "
            : after === "day" ? ", " : " ");
        }
        fields[k]();
      });
      if (o.hour || o.minute) {
        if (parts.length) push("literal", ", ");
        const half = o.hour12 ?? (o.hourCycle ? /h1[12]/.test(o.hourCycle) : !es);
        if (o.hour) push("hour", half ? get("Hours") % 12 || 12 : two(get("Hours")));
        if (o.minute) { if (o.hour) push("literal", ":"); push("minute", two(get("Minutes"))); }
        if (o.second) { push("literal", ":"); push("second", two(get("Seconds"))); }
        if (o.hour && half) {
          push("literal", " ");
          push("dayPeriod", get("Hours") < 12 ? (es ? "a. m." : "AM") : (es ? "p. m." : "PM"));
        }
      }
      return parts;
    }
    get format() { return (v) => this.formatToParts(v).map((p) => p.value).join(""); }
    resolvedOptions() {
      return { locale: this._locale, calendar: "gregory", numberingSystem: "latn", timeZone: "UTC", ...this._o };
    }
  }

  class Collator extends Base {
    get compare() {
      const plain = (x) => {
        let s = String(x);
        if (this._o.sensitivity === "base") s = s.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
        if (["base", "accent"].includes(this._o.sensitivity)) s = s.toLowerCase();
        return s;
      };
      return (a, b) => {
        const x = plain(a), y = plain(b);
        const i = this._o.numeric ? x.localeCompare(y) && parseFloat(x) - parseFloat(y) : 0;
        return i ? Math.sign(i) : x.localeCompare(y);
      };
    }
  }
  class PluralRules extends Base {
    select(n) {
      if (this._o.type === "ordinal" && !this._es) {
        const t = n % 100, u = n % 10;
        return u === 1 && t !== 11 ? "one" : u === 2 && t !== 12 ? "two" : u === 3 && t !== 13 ? "few" : "other";
      }
      return this._o.type !== "ordinal" && Number(n) === 1 ? "one" : "other";
    }
    resolvedOptions() {
      return { ...super.resolvedOptions(), type: this._o.type ?? "cardinal", pluralCategories: ["one", "other"] };
    }
  }
  const UNITS = {
    year: ["año", "años"], quarter: ["trimestre", "trimestres"], month: ["mes", "meses"],
    week: ["semana", "semanas"], day: ["día", "días"], hour: ["hora", "horas"],
    minute: ["minuto", "minutos"], second: ["segundo", "segundos"],
  };
  class RelativeTimeFormat extends Base {
    format(value, unit) {
      const one = String(unit).replace(/s$/, ""), n = Math.abs(value);
      if (!UNITS[one]) throw new RangeError("Invalid unit: " + unit);
      if (this._o.numeric === "auto" && n <= 1) {
        const names = this._es ? { day: ["ayer", "hoy", "mañana"] } : { day: ["yesterday", "today", "tomorrow"] };
        if (names[one]) return names[one][Math.sign(value) + 1];
      }
      const word = this._es ? UNITS[one][n === 1 ? 0 : 1] : one + (n === 1 ? "" : "s");
      const past = value < 0 || Object.is(value, -0);
      return this._es ? (past ? `hace ${n} ${word}` : `dentro de ${n} ${word}`)
        : past ? `${n} ${word} ago` : `in ${n} ${word}`;
    }
    formatToParts(value, unit) { return [{ type: "literal", value: this.format(value, unit) }]; }
  }
  class ListFormat extends Base {
    format(list) {
      const items = [...list].map(String);
      const word = this._o.type === "disjunction" ? (this._es ? "o" : "or") : this._es ? "y" : "and";
      if (this._o.type === "unit" || items.length < 2) return items.join(", ");
      const comma = !this._es && items.length > 2 ? "," : "";
      return `${items.slice(0, -1).join(", ")}${comma} ${word} ${items.at(-1)}`;
    }
    formatToParts(list) { return [{ type: "literal", value: this.format(list) }]; }
  }
  class Segmenter extends Base {
    segment(input) {
      const text = String(input), by = this._o.granularity ?? "grapheme";
      const pattern = by === "word" ? /[\p{L}\p{N}_'’]+|\s+|./gsu
        : by === "sentence" ? /[^.!?]*[.!?]*\s*/g : /\P{M}(?:\p{M}|\u200d\P{M}|[\ufe0f\u{1f3fb}-\u{1f3ff}])*/gsu;
      const list = [...text.matchAll(pattern)].filter((m) => m[0]).map((m) => ({
        segment: m[0], index: m.index, input: text,
        ...(by === "word" ? { isWordLike: /[\p{L}\p{N}]/u.test(m[0]) } : {}),
      }));
      return {
        containing: (i = 0) => list.find((s) => i >= s.index && i < s.index + s.segment.length),
        [Symbol.iterator]: () => list[Symbol.iterator](),
      };
    }
  }
  class DisplayNames extends Base {
    of(code) { return String(code); }
  }
  class Locale {
    constructor(id, options = {}) {
      const [language, ...rest] = String(id).split("-");
      this.language = options.language ?? language.toLowerCase();
      this.script = options.script ?? rest.find((p) => p.length === 4);
      this.region = options.region ?? rest.find((p) => p.length === 2)?.toUpperCase();
      this.baseName = [this.language, this.script, this.region].filter(Boolean).join("-");
    }
    maximize() { return new Locale(this.baseName, { region: this.region ?? (this.language === "es" ? "ES" : "US") }); }
    minimize() { return new Locale(this.language); }
    toString() { return this.baseName; }
  }

  const Intl = { Locale, getCanonicalLocales: (l) => (l === undefined ? [] : [l].flat().map(String)),
                 supportedValuesOf: () => [] };
  for (const [name, C] of Object.entries({ NumberFormat, DateTimeFormat, Collator, PluralRules,
                                           RelativeTimeFormat, ListFormat, Segmenter, DisplayNames }))
    Intl[name] = service(C);
  g.Intl = Intl;

  // QuickJS ignores the locale in these.
  const format = (C, defaults) => function (locales, options) {
    if (Number.isNaN(this.valueOf())) return "Invalid Date";
    return new C(locales, { ...defaults, ...options }).format(this);
  };
  const date = { year: "numeric", month: "numeric", day: "numeric" };
  const time = { hour: "numeric", minute: "2-digit", second: "2-digit" };
  const asked = (o, keys) => keys.some((k) => o?.[k]);
  Number.prototype.toLocaleString = function (l, o) { return new NumberFormat(l, o).format(this.valueOf()); };
  Date.prototype.toLocaleDateString = function (l, o) {
    return format(DateTimeFormat, asked(o, ["dateStyle", "weekday", "year", "month", "day"]) ? {} : date)
      .call(this, l, o);
  };
  Date.prototype.toLocaleTimeString = function (l, o) {
    return format(DateTimeFormat, asked(o, ["timeStyle", "hour", "minute", "second"]) ? {} : time).call(this, l, o);
  };
  Date.prototype.toLocaleString = function (l, o) {
    return format(DateTimeFormat, asked(o, ["dateStyle", "timeStyle", "year", "month", "day", "hour"])
      ? {} : { ...date, ...time }).call(this, l, o);
  };
})();
