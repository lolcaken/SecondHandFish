"""Build the iPhone files served by Pages, from the same Wasm as the demo."""
import base64
import json
from pathlib import Path
import zipfile
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
web = root / "web"
out = web / "iphone"
subprocess.run([sys.executable, str(root / "scripts/offline.py")], cwd=root, check=True)
html = (root / "target/SecondHandFish.html").read_text(encoding="utf-8")

# Use wasm-bindgen's synchronous initializer inside a classic blob worker.
# WebView can load this from a string, without a base URL or a server.
glue = (web / "wasm/shf_wasm.js").read_text().split("async function __wbg_init(")[0]
glue = glue.replace("export class Position", "class Position")
glue = glue[:glue.index("async function __wbg_load")] + glue[glue.index("function __wbg_get_imports"):]
glue = glue.replace("__wbg_init.__wbindgen_wasm_module", "initSync.__wbindgen_wasm_module")
worker = (web / "js/worker.js").read_text().split("\n", 1)[1]
binary = base64.b64encode((web / "wasm/shf_wasm_bg.wasm").read_bytes()).decode()
worker = glue + "\n" + worker.replace(
    "const ready = init();",
    'const ready = initSync({module:Uint8Array.from(atob("' + binary + '"),c=>c.charCodeAt(0))});',
)
start = html.index("const workerURL = ")
end = html.index("\n", start)
html = (html[:start] + "const workerURL = URL.createObjectURL(new Blob([" +
        json.dumps(worker) + "],{type:'text/javascript'}));" + html[end:])
html = html.replace('    type: "module",', '    type: "classic",')
html = html[:html.index('$("sharelink").onclick')] + html[html.index("function challengeGame(size)"):]
html = html.replace('      <button id="sharelink" data-i="share">Copy position link</button>', '')
html = html.replace('Position lets you copy a link with the moves and rules for a\n        friend.',
                    'Position lets you save or load moves as text.')
html = html.replace('<meta charset="utf-8" />', '''<meta charset="utf-8" />
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; connect-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; worker-src blob:; child-src blob:; style-src 'unsafe-inline'; img-src data:; font-src data:; base-uri 'none'; form-action 'none'" />''')
assert all(x not in html for x in ["import.meta", "fetch(", "https://lolcaken", "serviceWorker"])
assert binary in html
(out / "SecondHandFish.html").write_text(html, encoding="utf-8")


def literal(text):
    # Keep the lines short enough for Scriptable's editor.
    return '[\n' + ',\n'.join('    ' + json.dumps(text[i:i+500])
                              for i in range(0, len(text), 500)) + '\n  ].join("")'


icon = (web / "assets/icon-512.png").read_bytes()
launcher = (root / "scripts/launcher.js").read_text(encoding="utf-8")
launcher = launcher.replace("ICON_BYTES", literal(base64.b64encode(icon).decode()))
launcher = launcher.replace("GAME_HTML", literal(html))
package = dict(name="SecondHandFish", script=launcher, icon=dict(glyph="fish", color="teal"),
               always_run_in_app=False, share_sheet_inputs=[])
item = out / "SecondHandFish.scriptable"
item.write_text(json.dumps(package, ensure_ascii=False, indent=2), encoding="utf-8")
with zipfile.ZipFile(out / "SecondHandFish-Home.zip", "w", zipfile.ZIP_DEFLATED) as archive:
    archive.write(item, item.name)
    archive.writestr("SecondHandFish-Icon.png", icon)
    archive.writestr("Start here.txt", """Open SecondHandFish.scriptable in Scriptable on your iPhone and add it to your scripts.
Run it, then add a small Scriptable widget and set its Script to SecondHandFish.
If Files does not offer Scriptable, open https://lolcaken.github.io/SecondHandFish/iphone/ in Safari
and use Copy setup code. Both options work offline after setup.
The Source directory contains GPL-3.0 code and the font license. Run sh scripts/web.sh to rebuild.
""")
    archive.writestr("Backup/SecondHandFish.html", html)
    archive.write(root / "LICENSE", "Source/LICENSE")
    archive.write(web / "assets/Inter-LICENSE.txt", "Source/Inter-LICENSE.txt")
    archive.writestr("Source/repository.zip", subprocess.check_output(
        ["git", "archive", "--format=zip", "HEAD"], cwd=root))
