import os, re, subprocess, shutil
ex = open('.scratch/examples.txt').read().split('\n=====\n')
src = 'package main\n\nimport (\n\t"fmt"\n\n\tenergybasic "ricemath.com/energy-basic"\n)\n\n'
for i, e in enumerate(ex):
    src += 'func example%d() {\n%s\n}\n\n' % (i, e)
src += 'func main() {\n'
for i in range(len(ex)):
    src += '\tfmt.Println("@@%d")\n\texample%d()\n' % (i, i)
src += '}\n'
os.makedirs('go/doccheck_tmp', exist_ok=True)
open('go/doccheck_tmp/main.go', 'w').write(src)
env = dict(os.environ, GOTOOLCHAIN='local', GOPROXY='off', GOWORK='off')
r = subprocess.run(['go', 'run', './doccheck_tmp'], cwd='go', env=env, capture_output=True, text=True)
shutil.rmtree('go/doccheck_tmp')
if r.returncode:
    print(r.stdout, r.stderr)
    raise SystemExit(1)
outs = {}
for m in re.finditer(r'@@(\d+)\n(.*?)(?=@@\d+\n|\Z)', r.stdout, re.S):
    outs[int(m.group(1))] = m.group(2).rstrip('\n')
sec = open('.scratch/sections.md').read()
sec = re.sub(r'@@OUT(\d+)@@', lambda m: '\n'.join('  ' + l for l in outs[int(m.group(1))].split('\n')), sec)
open('.scratch/sections_filled.md', 'w').write(sec)
print(r.stdout[:600])
