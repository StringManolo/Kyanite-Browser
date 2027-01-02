// Uses the app as a person would, through its own controls. A creates a room, B joins with the invitation.
(function () {
  var role = /role=(\w)/.exec(location.search); if (!role) return; role = role[1];
  function $(s) { return document.querySelector(s); }
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  async function until(f, seconds) { for (var t = 0; t < seconds * 2; t++) { try { var v = await f(); if (v) return v; } catch (e) {} await sleep(500); } return null; }
  function type(el, value) { el.value = value; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); }
  async function step(name, f) {
    var from = Date.now();
    try { var v = await f(); __kytest({ kind: 'step', name: name, ok: !!v, seconds: Math.round((Date.now() - from) / 1000) }); if (!v) throw new Error('step failed'); return v; }
    catch (e) { if (e.message !== 'step failed') __kytest({ kind: 'step', name: name, ok: false, why: String(e.stack || e).slice(0, 400) }); throw e; }
  }
  window.confirm = function () { return true; };
  window.alert = function (m) { __kytest({ kind: 'info', text: 'alert: ' + m }); };
  var level = /level=(\w+)/.exec(location.search)[1], blobs = [], url = URL.createObjectURL;
  URL.createObjectURL = function (b) { if (b && b.arrayBuffer) blobs.push(b); return url.call(URL, b); };
  var bytes = { A: 65, B: 66 }, other = role === 'A' ? 'B' : 'A';
  async function intact() {
    for (var i = 0; i < blobs.length; i++) {
      var data = new Uint8Array(await blobs[i].arrayBuffer());
      if (data.length === 65536 && data.every(function (x) { return x === bytes[other]; })) return true;
    }
    return false;
  }
  async function run() {
    await until(function () { return window.__probed; }, 600);
    await step('app boots (rooms are drawn)', function () { return until(function () { return $('#tabs') && $('#tabs').children.length; }, 240); });
    await step('new chat dialog opens', async function () { $('#newChatBtn').click(); return until(function () { return $('#newChatForm') && $('#newChatForm').closest('dialog').open; }, 10); });
    var f = '#newChatForm ';
    if (role === 'A') {
      await step('create invitation', async function () {
        type($(f + '[name=level]'), level); $(f + '[data-genpw]').click();
        var link = await until(function () { return $(f + '[data-invite]').value; }, 60);
        if (link) await fetch('/__kv', { method: 'PUT', body: link });
        return link;
      });
    } else {
      var link = await step('receive invitation', function () { return until(async function () { var r = await fetch('/__kv'); return r.status === 200 && r.text(); }, 120); });
      await step('paste invitation', function () { type($(f + '[name=room]'), link); return until(function () { return $(f + '[name=room]').value.indexOf('kchat') < 0; }, 10); });
    }
    // Pressing a button must submit its form; if it does not, say so and go on with requestSubmit().
    async function submit(name, form, button, done) {
      $(button).click();
      if (!(await until(done, 15))) {
        __kytest({ kind: 'step', name: name + ' by pressing the button', ok: false, why: 'click() did not submit the form' });
        $(form).requestSubmit();
      }
      return step(name, function () { return until(done, 30); });
    }
    await submit('open the room', '#newChatForm', f + 'button[type=submit]', function () { return !$('#newChatForm').closest('dialog').open; });
    await step('peers connect', function () { return until(function () { return $('#statusBar').textContent.indexOf('1 peer') >= 0; }, 120); });
    await sleep(3000);
    type($('#input'), 'hello from ' + role);
    await submit('send a message', '#composer', '#send', function () { return $('#chatArea').textContent.indexOf('hello from ' + role) >= 0; });
    await step('receive the other message', function () { return until(function () { return $('#chatArea').textContent.indexOf('hello from ' + (role === 'A' ? 'B' : 'A')) >= 0; }, 60); });
    var file = new File([new Uint8Array(65536).fill(bytes[role])], 'from-' + role + '.txt', { type: 'text/plain' });
    await step('send a file', function () {
      var i = $('#filePicker');
      try { var t = new DataTransfer(); t.items.add(file); i.files = t.files; }
      catch (e) { __kytest({ kind: 'info', text: 'no DataTransfer: the file list is faked' }); Object.defineProperty(i, 'files', { configurable: true, value: [file] }); }
      i.dispatchEvent(new Event('change', { bubbles: true })); return true;
    });
    await step('receive the other file', function () { return until(function () { return $('#chatArea').textContent.indexOf('from-' + (role === 'A' ? 'B' : 'A') + '.txt') >= 0; }, 90); });
    await step('the other file is intact', function () { return until(intact, 60); });
    if (level === 'balanced') await step('the route is a relay', function () { return until(function () { return $('#statusBar').textContent.indexOf('relay') >= 0; }, 30); });
    __kytest({ kind: 'flow-done' });
  }
  window.addEventListener('load', function () { setTimeout(function () { run().catch(function () { __kytest({ kind: 'flow-done' }); }); }, 1500); });
})();
