"""Qualify the served studio in an isolated WebKitGTK profile on a Linux display."""
import json
import os
from pathlib import Path
import tempfile

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import GLib, Gtk, WebKit2

# Use DOM controls for the recovery journey, including focus and live announcements.
# If a newer GTK engine supports durable OPFS, verify a real commit and reopen.
CHECK = """
const wait = async predicate => {
  const start = Date.now();
  while (!predicate()) {
    if (Date.now() - start > 15000) throw Error('Timed out waiting for the lesson or recovery');
    await new Promise(ok => setTimeout(ok, 80));
  }
};
const check = (value, detail) => { if (!value) throw Error(detail); };
const broker = await import('/storage-broker.js');
let state;
try { await broker.probeStorage(); state = 'ready'; } catch (e) { state = e.code; }
if (state === 'ready') {
  const s = await import('/library-store.js');
  const lesson = (await (await fetch('/data/course.json')).json()).lessons.find(l => l.id === 'mug');
  const drawing = s.newDrawing(lesson, lesson.steps[0], '12');
  const saved = await s.saveDrawing(null, drawing, null);
  check((await s.getPage(saved.id))?.id === saved.id, 'Committed page failed to reopen');
  return JSON.stringify({ mode: 'capable', commit: true });
}
await wait(() => document.querySelector('.storage-notice [role=status]')?.textContent);
const status = document.querySelector('.storage-notice [role=status]').textContent;
const controls = [...document.querySelectorAll('button')];
check(document.querySelector('main').innerText.includes('Divide the page'), 'Lesson missing');
check(controls.find(c => c.textContent === 'Record drawing')?.disabled, 'Save is available');
const print = controls.find(c => c.textContent === 'Print exercise card' && !c.disabled);
check(print, 'Print is unavailable');
print.click();
await wait(() => document.querySelector('.learning-print-frame')?.contentDocument?.querySelector('.print-exercise h1'));
check(document.querySelector('.learning-print-frame').contentDocument.body.innerText.includes('Divide the page'), 'Printed exercise missing');
const recovery = document.querySelector('.storage-notice a');
recovery.focus();
check(recovery === document.activeElement, 'Recovery link could not be focused');
recovery.click();
await wait(() => document.querySelector('main h1')?.textContent === 'Sketchbook recovery');
check(document.querySelector('main [role=status]'), 'Recovery status missing');
return JSON.stringify({ mode: 'recovery-only', cause: state, announcement: status, recovery: true });
"""


def qualify(profile):
    manager = WebKit2.WebsiteDataManager(
        base_data_directory=str(profile / "data"), base_cache_directory=str(profile / "cache")
    )
    view = WebKit2.WebView.new_with_context(WebKit2.WebContext.new_with_website_data_manager(manager))
    window = Gtk.Window()
    window.set_default_size(450, 650)
    window.add(view)
    window.show_all()
    outcome = []
    started = False

    def complete(source, result):
        try:
            outcome.append(json.loads(source.call_async_javascript_function_finish(result).to_string()))
        except GLib.Error as error:
            print(error.message, flush=True)
        finally:
            Gtk.main_quit()

    def loaded(source, event):
        nonlocal started
        if event == WebKit2.LoadEvent.FINISHED and not started:
            started = True
            source.call_async_javascript_function(CHECK, -1, None, None, None, None, complete)

    def expired():
        print("WebKitGTK qualification timed out", flush=True)
        Gtk.main_quit()
        return False

    view.connect("print", lambda view, operation: True)
    view.connect("load-changed", loaded)
    site = os.environ.get("STUDIO_TEST_URL", "http://127.0.0.1:4173")
    view.load_uri(site + "/lesson/mug/first-draft")
    GLib.timeout_add_seconds(65, expired)
    Gtk.main()
    window.destroy()
    assert outcome, "The WebKitGTK journey failed"
    version = (WebKit2.get_major_version(), WebKit2.get_minor_version(), WebKit2.get_micro_version())
    print("WebKitGTK", ".".join(map(str, version)), json.dumps(outcome[0]))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="studio-webkit-") as profile:
        qualify(Path(profile))
