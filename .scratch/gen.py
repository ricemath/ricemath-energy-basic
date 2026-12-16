"""Build the Go function sections and examples from docs/pages/functions.md."""

import re
from pathlib import Path

text = Path("docs/pages/functions.md").read_text(encoding="utf-8")
secs = {}
for blk in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
    head, _, rest = blk.partition("\n")
    d = {}
    for line in rest.split("\n"):
        m = re.match(r"\*\*(In plain words|Inputs|Result|It fails when|Method):\*\* (.*)", line)
        if m:
            d[m.group(1)] = m.group(2)
    secs[head.strip()] = d

SPEC = [
    ("hdd_mean", "HddMean", "2.0, 12.0, 15.5", "s"),
    ("cdd_mean", "CddMean", "18.0, 30.0, 22.0", "s"),
    ("hdd_met_office", "HddMetOffice", "8.0, 16.0, 15.5", "s"),
    ("cdd_met_office", "CddMetOffice", "18.0, 30.0, 22.0", "s"),
    ("hdd_single_sine", "HddSingleSine", "8.0, 16.0, 15.5", "s"),
    ("cdd_single_sine", "CddSingleSine", "18.0, 30.0, 22.0", "s"),
    ("hdd_double_sine", "HddDoubleSine", "8.0, 16.0, 9.0, 15.5", "s"),
    ("cdd_double_sine", "CddDoubleSine", "18.0, 30.0, 19.0, 22.0", "s"),
    ("hdd_hourly", "HddHourly", "[]float64{10, 12, 14, 13, 11, 9}, 15.5", "s"),
    ("cdd_hourly", "CddHourly", "[]float64{24, 26, 28, 27}, 22.0", "s"),
    (
        "degree_day_sum",
        "DegreeDaySum",
        (
            "[][2]float64{{2, 12}, {4, 10}, {6, 14}}, 15.5, "
            "energybasic.DegreeDayKindHeating, energybasic.DailyMethodMean"
        ),
        "s",
    ),
    ("hdd_monthly_erbs", "HddMonthlyErbs", "5.0, 3.0, 15.5, 31.0", "s"),
    ("cdd_monthly_erbs", "CddMonthlyErbs", "24.0, 3.0, 22.0, 31.0", "s"),
    ("balance_point", "BalancePoint", "20.0, 500.0, 250.0", "s"),
    ("degree_day_energy", "DegreeDayEnergy", "250.0, 3000.0, 0.9", "s"),
    ("ua_from_energy", "UaFromEnergy", "600000.0, 3000.0, 0.8", "s"),
    ("stack_pressure", "StackPressure", "1.29, 9.81, 5.0, 293.15, 273.15", "s"),
    ("wind_pressure", "WindPressure", "1.2, 0.6, 5.0", "s"),
    ("power_law_flow", "PowerLawFlow", "0.05, 0.65, 10.0", "s"),
    ("leakage_area", "LeakageArea", "0.05, 0.65, 4.0, 1.2, 1.0", "s"),
    ("superpose_flows", "SuperposeFlows", "0.02, 0.015, 0.65, 0.3", "s"),
    ("sherman_grimsrud_flow", "ShermanGrimsrudFlow", "0.05, 20.0, 5.0, 0.07, 0.04", "s"),
    ("enhanced_flow", "EnhancedFlow", "0.05, 0.65, 20.0, 5.0, 0.07, 0.04, 0.25", "s"),
    ("air_changes_per_hour", "AirChangesPerHour", "0.05, 300.0", "s"),
    (
        "power_law_fit",
        "NewPowerLawFit",
        "[]float64{10, 20, 30, 40, 50}, []float64{0.08, 0.12, 0.16, 0.19, 0.22}",
        "fit",
    ),
    ("rc1_time_constant", "Rc1TimeConstant", "0.01, 5e6", "s"),
    ("rc1_steady", "Rc1Steady", "0.01, 0.0, 2000.0", "s"),
    ("rc1_step", "Rc1Step", "0.01, 5e6, 3600.0, 15.0, 0.0, 2000.0", "s"),
    ("rc1_heat_for_setpoint", "Rc1HeatForSetpoint", "0.01, 5e6, 3600.0, 15.0, 0.0, 20.0", "s"),
    ("two_node_steady", "TwoNodeSteady", "net, 0.0, 1000.0, 0.0", "pair"),
    ("two_node_time_constants", "TwoNodeTimeConstants", "net", "pair"),
    ("two_node_step", "TwoNodeStep", "net, 3600.0, [2]float64{15, 15}, 0.0, 1000.0, 0.0", "pair"),
]
GOT = {
    "temps": "[]T",
    "days": "[][2]T",
    "kind": "DegreeDayKind",
    "method": "DailyMethod",
    "net": "*TwoNode[T]",
    "state": "[2]T",
}


def camel(n: str) -> str:
    """Return the camelCase form of a snake_case name."""
    p = n.split("_")
    return p[0] + "".join(x.title() for x in p[1:])


def inputs(rn: str, d: dict) -> list:
    """Return the input rows (name, Go type, unit, meaning, limits) of a function."""
    s = d["Inputs"]
    out = []
    for m in re.finditer(r"`(\w+)`(?:,? (?:and )?`(\w+)`)? \(([^)]*)\)", s):
        names = [x for x in m.group(1, 2) if x]
        parts = [x.strip() for x in m.group(3).split(",")]
        unit = ""
        lim = []
        mean = []
        for x in parts:
            if x.startswith("for example in "):
                unit = x[len("for example in ") :]
            elif x.startswith("same "):
                unit = x
            elif re.search(r"than|at least|at most|finite|not |can be|must", x):
                lim.append(x)
            else:
                mean.append(x)
        for n in names:
            gt = GOT.get(n, "T")
            if rn.endswith("monthly_erbs") and n == "days":
                gt = "T"
            if rn == "power_law_fit" and n in ("dp", "q"):
                gt = "[]T"
            out.append((n, gt, unit, "; ".join(mean) or m.group(3), ", ".join(lim)))
    return out


def esc(x: str) -> str:
    """Escape the table separator."""
    return x.replace("|", "\\|")


def errors(d: dict) -> list:
    """Return the error lines of a function."""
    sents = re.split(r"(?<=\.) ", d["It fails when"])
    nov = [
        re.sub(r"^It (also )?fails when ", "", s)
        for s in sents
        if s.startswith(("It also fails when", "It fails when"))
    ]
    inv = [s for s in sents if not (s.startswith(("It also fails when", "It fails when")))]
    out = []
    if inv:
        out.append(
            "- `ErrInvalidInput` (as `*InvalidInputError`: its `Name` field names the input). "
            "Cause: " + " ".join(inv).rstrip(".") + ". Correct the input that the error names."
        )
    if nov:
        out.append(
            "- `ErrNoValue` (as `*NoValueError`). Cause: it fails when "
            + " ".join(nov).rstrip(".")
            + ". Use smaller or more moderate inputs."
        )
    return out


NET = (
    "net := &energybasic.TwoNode[float64]{CAir: 2e5, CMass: 5e6, GAirOut: 50, "
    "GAirMass: 200, GMassOut: 20}\n"
)
examples = []
out = []
for rn, gn, args, kind in SPEC:
    d = secs[rn]
    ins = inputs(rn, d)
    params = ", ".join(camel(n) + " " + t for n, t, _, _, _ in ins)
    rtype = {"s": "(T, error)", "fit": "(PowerLawFit[T], error)", "pair": "([2]T, error)"}[kind]
    out.append(f"### `{gn}`\n")
    out.append("- **In plain words:** " + d["In plain words"])
    out.append(
        f"- **Call:** `func {gn}[T Float]({params}) {rtype}`. `T` is `float64` or `float32`. "
        "With `float32` arguments the result is a `float32` too."
    )
    out.append("- **Inputs:**\n")
    out.append("  | Name | Type | Unit | Meaning | Limits |\n  |---|---|---|---|---|")
    for n, t, u, m, lim in ins:
        out.append(
            "  | `{}` | `{}` | {} | {} | {} |".format(
                camel(n), t, esc(u) or "none", esc(m), esc(lim) or "none"
            )
        )
    res = d["Result"]
    if kind == "fit":
        res = (
            "A `PowerLawFit[T]` struct. Fields: `C` (flow at a pressure difference of 1), "
            "`N` (exponent) and `RSquared` (a number from 0 to 1; 1 is a perfect fit)."
        )
    elif kind == "pair":
        res = "Type `[2]T`. " + d["Result"].replace("`[air, mass]`", "`[2]T{air, mass}`").replace(
            "`[long, short]`", "`[2]T{long, short}`"
        )
    else:
        res = "Type `T`. " + res
    out.append("- **Result:** " + res)
    out.append("- **Errors:**\n" + "\n".join("  " + x for x in errors(d)))
    body = NET if "net" in args else ""
    body += f"value, err := energybasic.{gn}({args})\n"
    body += "if err != nil {\n\tpanic(err)\n}\n"
    if kind == "s":
        body += 'fmt.Printf("%.6g\\n", value)'
    elif kind == "fit":
        body += 'fmt.Printf("c=%.6g n=%.6g r_squared=%.6g\\n", value.C, value.N, value.RSquared)'
    else:
        body += 'fmt.Printf("%.6g %.6g\\n", value[0], value[1])'
    examples.append(body)
    out.append(
        "- **Example:**\n\n  ```go\n"
        + "\n".join(("  " + ln) if ln else "" for ln in body.split("\n"))
        + f"\n  ```\n\n  ```text\n@@OUT{len(examples) - 1}@@\n  ```"
    )
    out.append("- **Method:** {}\n".format(d["Method"]))
Path(".scratch/sections.md").write_text("\n".join(out), encoding="utf-8")
Path(".scratch/examples.txt").write_text("\n=====\n".join(examples), encoding="utf-8")
