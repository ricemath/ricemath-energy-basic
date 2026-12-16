"""Fill the @@OUTn@@ markers of sections.md with the output of the Go examples."""

import os
import re
import shutil
import subprocess
from pathlib import Path

ex = Path(".scratch/examples.txt").read_text().split("\n=====\n")
src = 'package main\n\nimport (\n\t"fmt"\n\n\tenergybasic "ricemath.com/energy-basic"\n)\n\n'
for i, e in enumerate(ex):
    src += f"func example{i}() {{\n{e}\n}}\n\n"
src += "func main() {\n"
for i in range(len(ex)):
    src += f'\tfmt.Println("@@{i}")\n\texample{i}()\n'
src += "}\n"
Path("go/doccheck_tmp").mkdir(parents=True, exist_ok=True)
Path("go/doccheck_tmp/main.go").write_text(src)
env = dict(os.environ, GOTOOLCHAIN="local", GOPROXY="off", GOWORK="off")
r = subprocess.run(
    [shutil.which("go") or "go", "run", "./doccheck_tmp"],
    cwd="go",
    env=env,
    capture_output=True,
    text=True,
    check=False,
)
shutil.rmtree("go/doccheck_tmp")
if r.returncode:
    print(r.stdout, r.stderr)
    raise SystemExit(1)
outs = {}
for m in re.finditer(r"@@(\d+)\n(.*?)(?=@@\d+\n|\Z)", r.stdout, re.DOTALL):
    outs[int(m.group(1))] = m.group(2).rstrip("\n")
sec = Path(".scratch/sections.md").read_text()
sec = re.sub(
    r"@@OUT(\d+)@@",
    lambda m: "\n".join("  " + ln for ln in outs[int(m.group(1))].split("\n")),
    sec,
)
Path(".scratch/sections_filled.md").write_text(sec)
print(r.stdout[:600])
