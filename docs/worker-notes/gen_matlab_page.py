"""Worker helper: rebuilds docs/matlab.md from functions.md and runs each example in Octave."""
import re, subprocess, sys
sys.path.insert(0, "tools")
import check_pages as cp

old = subprocess.check_output(["git", "show", "HEAD:docs/matlab.md"], text=True)
fn = open("docs/pages/functions.md", encoding="utf-8").read()
ex_src = open("matlab/examples/example.m", encoding="utf-8").read()
ex_out = re.search(r"<!-- expected output of matlab/examples/example.m -->\n```text\n(.*?)```", old, re.S).group(1)
table = [l for l in old.split("\n") if l.startswith("| `rm_energybasic_")]
sel = "`kind` is 0 for heating" + old.split("`kind` is 0 for heating", 1)[1].split("\n\nOne output,")[0]


def sect(title):
    m = re.search(r"^## %s\n(.*?)(?=^## |\Z)" % title, old, re.S | re.M)
    return m.group(1).strip()


bits, lint = sect("Bits"), sect("Lint and tests")
EX = {
    "hdd_mean": "5, 15, 18", "cdd_mean": "15, 25, 18", "hdd_met_office": "5, 20, 15.5",
    "cdd_met_office": "15, 30, 18", "hdd_single_sine": "5, 20, 15.5", "cdd_single_sine": "15, 30, 18",
    "hdd_double_sine": "5, 20, 7, 15.5", "cdd_double_sine": "15, 30, 16, 18",
    "hdd_hourly": "[10 12 15 20], 18", "cdd_hourly": "[20 24 28 22], 18",
    "degree_day_sum": "[5 15 8 18], 18, 0, 1", "hdd_monthly_erbs": "8, 3, 15.5, 31",
    "cdd_monthly_erbs": "22, 3, 18, 31", "balance_point": "20, 500, 250",
    "degree_day_energy": "250, 3000, 0.9", "ua_from_energy": "20000, 800, 0.9",
    "stack_pressure": "1.2, 9.81, 5, 293.15, 273.15", "wind_pressure": "1.2, 0.6, 5",
    "power_law_flow": "0.05, 0.65, 4", "leakage_area": "0.05, 0.65, 4, 1.2, 1",
    "superpose_flows": "0.03, 0.04, 0.65, 0.5", "sherman_grimsrud_flow": "0.05, 10, 3, 0.0001, 0.0002",
    "enhanced_flow": "0.05, 0.65, 10, 3, 0.0001, 0.0002, 0.5", "air_changes_per_hour": "0.05, 300",
    "power_law_fit": "[4 16 64], [4 8 16]", "rc1_time_constant": "0.1, 1000", "rc1_steady": "0.1, 0, 200",
    "rc1_step": "0.1, 1000, 60, 20, 0, 200", "rc1_heat_for_setpoint": "0.1, 1000, 60, 20, 0, 21",
    "two_node_steady": "NET, 0, 200, 0", "two_node_time_constants": "NET",
    "two_node_step": "NET, 600, [20 18], 0, 200, 0",
}
NET = "[1e6 5e6 50 100 20]"
TYPE = {
    "temps": "real vector", "days": "real vector, 2 elements per day", "dp": "real vector, at least 2 elements",
    "q": "real vector, same length as dp", "net": "real vector, 5 elements", "state": "real vector, 2 elements",
    "kind": "integer-valued scalar", "method": "integer-valued scalar",
}
OVR = {
    "net": ("`[c_air c_mass g_air_out g_air_mass g_mass_out]`: the two-node model",
            "c_air and c_mass greater than 0; the three conductances at least 0; each node has a path to the outside",
            "J/K for the capacities, W/K for the conductances"),
    "state": ("start temperatures `[air mass]`", "finite", "unit of t_out"),
    "kind": ("0 for heating, 1 for cooling", "0 or 1", "none"),
    "method": ("0 for mean, 1 for Met Office, 2 for single sine", "0, 1 or 2", "none"),
    "days": ("flat list of `[t_min t_max]` pairs, one pair for each day",
             "at least one pair; t_max not below t_min; finite", "temperature unit"),
}
RES = {
    "power_law_fit": "real column vector `[c; n; r_squared]` (3 elements). The fit is made in log space. `c` has the unit of `q`, `n` has no unit, `r_squared` is between 0 and 1.",
    "two_node_steady": "real column vector `[air; mass]` (2 elements), temperatures in the unit of `t_out`.",
    "two_node_time_constants": "real column vector `[long; short]` (2 elements), times in seconds when you use J/K and W/K.",
    "two_node_step": "real column vector `[air; mass]` (2 elements), temperatures at the end of the step, in the unit of `t_out`.",
}


def args_of(name):
    for l in table:
        m = re.search(r"`ricemath\.energybasic\.%s\(([^)]*)\)`" % name, l)
        if m:
            return [a.strip() for a in m.group(1).split(",") if a.strip()]
    raise KeyError(name)


def param_row(name, text):
    if name in OVR:
        mean, lim, unit = OVR[name]
    else:
        m = re.search(r"`%s`(?:,? (?:and )?`\w+`)* \(((?:[^()]|\([^()]*\))*)\)" % name, text)
        par = m.group(1) if m else "see the plain words"
        parts = [p.strip() for p in par.split(", ")]
        mean = parts[0]
        rest = [p for p in parts[1:] if not p.startswith("for example")]
        lim = ", ".join(rest) or "finite"
        eg = re.search(r"for example (?:in )?([^,;)]+)", par)
        if eg:
            unit = eg.group(1)
        elif "plain number" in par or name in ("n", "efficiency", "cp", "b", "shelter"):
            unit = "none"
        elif "temperature" in par or name.startswith("t_") or name == "base":
            unit = "temperature unit, one unit for all temperatures"
        else:
            unit = "any consistent unit"
    typ = TYPE.get(name, "real numeric scalar or array (double or single)")
    return "| `%s` | %s | %s | %s | %s |" % (name, typ, unit, mean, lim)


secs = {}
for blk in re.split(r"^### ", fn, flags=re.M)[1:]:
    head, _, rest = blk.partition("\n")
    head = head.strip()
    if head not in EX:
        continue
    f = {}
    for key in ("In plain words", "Inputs", "Result", "It fails when", "Method"):
        f[key] = re.search(r"^\*\*%s:\*\* (.*)$" % key, rest, re.M).group(1).strip()
    secs[head] = f
order = [h for h in re.findall(r"^### (\w+)", fn, re.M) if h in secs]
assert set(order) == set(EX), set(EX) ^ set(order)


def run_octave(src):
    return subprocess.run(["octave", "--no-gui", "--no-window-system", "--norc", "--quiet", "--eval",
                           "addpath('matlab/src','matlab/generated','target/matlab'); " + src],
                          capture_output=True, text=True)


def example_code(h):
    pre = "net = %s;\n" % NET if "NET" in EX[h] else ""
    return pre + "result = ricemath.energybasic.%s(%s);\nfprintf('%%s\\n', mat2str(result, 12));\n" % (
        h, EX[h].replace("NET", "net"))


outs = {}
for h in order:
    r = run_octave(example_code(h).replace("\n", " "))
    assert r.returncode == 0, (h, r.stderr)
    outs[h] = r.stdout
catch_src = "try\n    ricemath.energybasic.hdd_mean(10, 5, 18);\ncatch err\n    fprintf('%s\\n', err.identifier);\nend\n"
r = run_octave(catch_src.replace("\n", "; "))
assert r.returncode == 0, r.stderr
catch_out = r.stdout

head = open("docs/worker-notes/matlab_page_head.md", encoding="utf-8").read()
tail = open("docs/worker-notes/matlab_page_tail.md", encoding="utf-8").read()
P = [head.replace("@LANGUAGES@", cp.LANGUAGES)
     .replace("@PLAIN@", re.search(r"## In plain words\n\n(.*?)\n\n## Words to know", fn, re.S).group(1))
     .replace("@EXSRC@", ex_src).replace("@EXOUT@", ex_out)
     .replace("@CATCHSRC@", catch_src).replace("@CATCHOUT@", catch_out).replace("@SEL@", sel)]
rows = []
for l in table:
    cells = [c.strip() for c in l.strip().strip("|").split("|")]
    nm = re.search(r"energybasic\.(\w+)\(", cells[1]).group(1)
    link = "[%s](#%s)" % (nm, nm) if nm in secs else "table only"
    rows.append("| %s | %s | %s | %s |" % (link, cells[0], cells[1], cells[2]))
P.append("\n".join(rows) + "\n")
P.append('Calls marked "table only" are in the gateway. The Rust crate root does not export them. They follow the same rules for types, shapes and errors.\n')
for h in order:
    f = secs[h]
    a = args_of(h)
    inputs = "\n".join(param_row(n, f["Inputs"]) for n in a)
    res = RES.get(h, "real scalar or array with the broadcast shape of the inputs. " + f["Result"])
    P.append("""### `%s`

- **In plain words:** %s
- **Call:** `result = ricemath.energybasic.%s(%s)`. If any input is `single`, every input becomes single and the result is single. Otherwise the result is `double`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
%s

- **Result:** %s
- **Errors:** %s With one output, the call throws `ricemath:energybasic:<kind>`. The kind is `invalid_input` for a bad input and `no_value` when no result exists. With two outputs, `[result, err] = ...` gives an empty result and an error struct. Correct the input so that it meets the limits in the table. A wrong type or a shape that cannot broadcast throws `ricemath:energybasic:invalid_input` in every case.
- **Example:**

```matlab
%s```

```text
%s```

- **Method:** %s
""" % (h, f["In plain words"], h, ", ".join(a), inputs, res, f["It fails when"], example_code(h), outs[h], f["Method"]))
P.append(tail.replace("@BITS@", bits)
         .replace("@LINT@", lint.replace("`test_docs.m` compares the example source and captured output with this page,",
                  "`test_docs.m` compares the example source and captured output with this page, runs every function example of this page and compares its output with the block after it,"))
         .replace("@FOOTER@", cp.FOOTER))
open("docs/matlab.md", "w", encoding="utf-8").write("\n".join(P))
