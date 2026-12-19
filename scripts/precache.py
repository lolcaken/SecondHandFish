"""Generate the app worker after wasm-pack. Every release has its own cache."""
from pathlib import Path
import hashlib
import json

scripts = Path(__file__).resolve().parent
web = scripts.parent / "web"
paths = ["index.html", "manifest.webmanifest", "wasm/shf_wasm.js", "wasm/shf_wasm_bg.wasm"]
for folder in ["assets", "css", "js"]:
    paths.extend(p.relative_to(web).as_posix() for p in sorted((web / folder).glob("*"))
                 if p.is_file() and p.suffix in {".png", ".svg", ".css", ".js", ".woff2"})
entries = {path: hashlib.sha256((web / path).read_bytes()).hexdigest() for path in paths}
body = "const files = " + json.dumps(entries, indent=2) + ";\n" + (scripts / "service-worker.js").read_text()
revision = hashlib.sha256(body.encode()).hexdigest()[:20]
(web / "sw.js").write_text(f'const revision = "{revision}";\n' + body)
print(f"Offline build {revision} includes {len(paths)} files")
