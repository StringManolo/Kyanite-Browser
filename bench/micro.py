"""Small local pages, each stressing one thing, so a slow load points at a cause."""
import pathlib
import sys

CSS = {
    "plain": "",
    "box-shadow": "box-shadow:0 2px 12px #0008",
    "border-radius": "border-radius:14px;border:2px solid #333",
    "gradient": "background:linear-gradient(45deg,#f00,#00f)",
    "opacity": "opacity:.5",
    "transform": "transform:rotate(7deg) scale(.9)",
    "filter-blur": "filter:blur(2px)",
    "text-shadow": "text-shadow:1px 1px 3px #000",
    "position-sticky": "position:sticky;top:0",
}
LAYOUT = {"block": "display:block", "inline-block": "display:inline-block",
          "flex": "display:flex;flex-wrap:wrap", "grid": "display:grid;grid-template-columns:repeat(8,1fr)"}
JS = {
    "js-loop": "let s=0;for(let i=0;i<3e6;i++)s=(s+i*i)%1000003;",
    "js-calls": "const f=n=>n<2?n:f(n-1)+f(n-2);f(24);",
    "js-array-sort": "const a=Array.from({length:1e5},(_,i)=>(i*7919)%100003);a.map(x=>x*2).filter(x=>x%3).sort((a,b)=>a-b);",
    "js-strings": "let s='';for(let i=0;i<1e5;i++)s+=i.toString(36);s.split('a').join('b').toUpperCase();",
    "js-regex": "const t='abc123 def456 '.repeat(2e4);for(let i=0;i<5;i++)t.match(/[a-z]+(\\d+)/g);",
    "js-json": "const o=Array.from({length:2e4},(_,i)=>({id:i,name:'n'+i,tags:[1,2,3]}));JSON.parse(JSON.stringify(o));",
    "dom-create": "for(let i=0;i<5000;i++){const d=document.createElement('div');d.textContent=i;document.body.appendChild(d)}",
    "dom-query": "document.body.innerHTML='<p class=a><span>x</span></p>'.repeat(2000);for(let i=0;i<100;i++)document.querySelectorAll('.a > span').length;",
    "dom-style-reflow": "document.body.innerHTML='<div>x</div>'.repeat(500);const d=document.querySelectorAll('div');for(let i=0;i<100;i++){d[i].style.width=(i+50)+'px';d[i].offsetHeight}",
}
HEAD = "<!doctype html><meta charset=utf-8><title>{}</title>"


def pages():
    items = "".join(f"<div class=i>item {i} lorem ipsum</div>" for i in range(1500))
    for name, css in CSS.items():
        yield f"css-{name}", f"{HEAD.format(name)}<style>.i{{width:150px;padding:4px;margin:4px;{css}}}</style>{items}"
    for name, css in LAYOUT.items():
        yield f"layout-{name}", f"{HEAD.format(name)}<style>#w{{{css}}}.i{{padding:4px}}</style><div id=w>{items}</div>"
    rows = "<tr>" + "<td>cell</td>" * 8 + "</tr>"
    yield "layout-table", f"{HEAD.format('table')}<table>{rows * 300}</table>"
    rules = "".join(f"div:nth-child({i}) > span ~ b.c{i}, .x{i} .y:not(.z) {{color:red}}" for i in range(2000))
    yield "css-selectors", f"{HEAD.format('selectors')}<style>{rules}</style>{items}"
    for name, code in JS.items():
        # console.log reaches the log of every engine, so the times compare.
        yield name, (f"{HEAD.format(name)}<body><script>const t0=performance.now();{code}"
                     f"console.log('BENCH {name} '+(performance.now()-t0).toFixed(1))</script>")


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, html in pages():
        (out / f"{name}.html").write_text(html, encoding="utf-8")
