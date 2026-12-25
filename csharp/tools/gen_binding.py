"""Write the C# binding files from capi/include/ricemath_energybasic.h.

Run from the repository root: python3 -I csharp/tools/gen_binding.py
Writes csharp/src/Native.g.cs, csharp/src/EnergyBasic.g.cs, csharp/tests/Dispatch.g.cs
and csharp/tools/functions.txt (one signature line per method, used for the README).
"""

import re
from pathlib import Path

HEADER = Path("capi/include/ricemath_energybasic.h").read_text(encoding="utf-8")
MULT = {"leaks": 3, "days": 2, "months": 2}
RENAME = {"base": "baseTemp", "out": "output", "base_out": "baseTemp"}
STRUCTS = {}
for m in re.finditer(r"typedef struct (\w+) \{ (.*?) \} \w+;", HEADER):
    if m.group(1).endswith("error_detail"):
        continue
    fields = [f.strip().split() for f in m.group(2).split(";") if f.strip()]
    STRUCTS[m.group(1)] = [(t, n) for t, n in fields]


def pascal(name):
    return "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def camel(name):
    p = pascal(name)
    return p[:1].lower() + p[1:]


def struct_cs(cname, single):
    base = cname.replace("rm_energybasic_", "")
    base = base.removesuffix("_f32")
    return pascal(base) + ("F32" if single else "")


def parse_params(text):
    out = []
    for raw in text.split(","):
        raw = raw.strip()
        if raw == "void":
            continue
        m = re.fullmatch(r"(const\s+)?(\w+)\s*(\*\s*)?(\w+)(?:\[(\d+)\])?", raw)
        const, typ, star, name, arr = m.groups()
        out.append({"const": bool(const), "type": typ, "ptr": bool(star), "name": name, "arr": int(arr) if arr else 0})
    return out


def build():
    funcs = []
    for m in re.finditer(r"^(int32_t |const char \*)(rm_energybasic_\w+)\((.*)\);$", HEADER, re.MULTILINE):
        ret, cname, body = m.groups()
        name = cname[len("rm_energybasic_"):]
        funcs.append({"ret": ret, "cname": cname, "name": name, "params": parse_params(body)})
    return funcs


def model(f):
    """Classify the parameters of one function (the same for both precisions)."""
    ps = f["params"]
    name = f["name"].removesuffix("_f32")
    net = name.startswith("rc_network_")
    single = f["name"].endswith("_f32")
    elem = "float" if single else "double"
    args = []   # C call arguments in order (strings of C# expressions), built later
    pub = []    # public parameters: dict(kind, cs_type, name)
    outs = []   # scalar outputs
    rets = []   # returned arrays
    lens = {}   # span name -> expression for its length
    for i, p in enumerate(ps):
        t = p["type"]
        n = RENAME.get(p["name"], camel(p["name"]))
        if p["name"] == "detail":
            continue
        if t == "size_t":
            if p["name"] == "steps":
                pub.append({"kind": "int", "cs": "int", "name": n, "c": p["name"]})
            continue
        if p["ptr"] or p["arr"]:
            if t.startswith("rm_energybasic_"):
                sc = struct_cs(t, single)
                if p["const"]:
                    pub.append({"kind": "struct", "cs": sc, "name": n, "c": p["name"], "cs_native": sc})
                else:
                    outs.append({"kind": "struct", "cs": sc, "name": n, "c": p["name"]})
                continue
            nxt = ps[i + 1] if i + 1 < len(ps) else None
            has_len = nxt and nxt["type"] == "size_t" and (nxt["name"] == p["name"] + "_len" or nxt["name"] == "n")
            if p["const"]:
                pub.append({"kind": "span", "cs": f"ReadOnlySpan<{elem}>", "name": n, "c": p["name"],
                                "fixed": p["arr"], "has_len": bool(has_len), "lenname": nxt["name"] if has_len else None})
            elif p["arr"] and not has_len:
                outs.append({"kind": "array", "cs": elem + "[]", "name": n, "c": p["name"], "size": p["arr"]})
            elif has_len:
                pub.append({"kind": "outspan", "cs": f"Span<{elem}>", "name": n, "c": p["name"], "lenname": nxt["name"]})
            elif net and p["name"] == "out":
                outs.append({"kind": "array", "cs": elem + "[]", "name": n, "c": p["name"], "size": None})
            else:
                outs.append({"kind": "scalar", "cs": elem, "name": n, "c": p["name"]})
        elif t in ("double", "float"):
            pub.append({"kind": "scalar", "cs": elem, "name": n, "c": p["name"]})
        elif t == "int32_t" and p["name"] == "kind":
            pub.append({"kind": "enum", "cs": "DegreeDayKind", "name": n, "c": p["name"]})
        elif t == "int32_t" and p["name"] == "method":
            pub.append({"kind": "enum", "cs": "DegreeDayMethod", "name": n, "c": p["name"]})
        else:
            msg = "unhandled parameter {} of {}".format(p, f["name"])
            raise SystemExit(msg)
    # return type
    scal = [o for o in outs if o["kind"] == "scalar"]
    other = [o for o in outs if o["kind"] != "scalar"]
    rec = None
    if len(scal) > 1:
        rec = pascal(name) + "Result" + ("F32" if single else "")
        ret = rec
    elif (len(scal) == 1 and not other) or len(scal) == 1:
        ret = elem
    elif other:
        ret = other[0]["cs"]
    else:
        ret = "void"
    return {"name": name, "single": single, "elem": elem, "pub": pub, "outs": outs, "ret": ret, "rec": rec, "net": net, "scal": scal,
                "other": other, "cs_name": pascal(name)}


def sig(mo):
    return "{} {}({})".format(mo["ret"], mo["cs_name"], ", ".join("{} {}".format(p["cs"], p["name"]) for p in mo["pub"]))


def native_decl(f, mo):
    parts = []
    for p in f["params"]:
        t = p["type"]
        if p["name"] == "detail":
            parts.append("NativeDetail* detail")
        elif t == "size_t":
            parts.append("nuint " + camel(p["name"]))
        elif t == "int32_t":
            parts.append("int " + camel(p["name"]))
        elif t.startswith("rm_energybasic_"):
            parts.append("{}* {}".format(struct_cs(t, f["name"].endswith("_f32")), RENAME.get(p["name"], camel(p["name"]))))
        elif p["ptr"] or p["arr"]:
            parts.append("{}* {}".format(t, RENAME.get(p["name"], camel(p["name"]))))
        else:
            parts.append("{} {}".format(t, RENAME.get(p["name"], camel(p["name"]))))
    return "internal static unsafe partial int {}({});".format(pascal(f["name"]), ", ".join(parts))


def wrapper(f, mo):
    ps = f["params"]
    L = []
    elem = mo["elem"]
    pubmap = {p["c"]: p for p in mo["pub"]}
    outmap = {o["c"]: o for o in mo["outs"]}
    name = mo["name"]
    # n for rc networks
    if mo["net"]:
        L.append("int n = capacitance.Length;")
    for p in mo["pub"]:
        if p["kind"] == "span" and p["fixed"]:
            L.append('if (%s.Length < %d) throw new ArgumentException("%s needs %d values", nameof(%s));' % (p["name"], p["fixed"], p["name"], p["fixed"], p["name"]))
        elif p["kind"] == "span" and mo["net"] and not p["has_len"] and p["c"] != "capacitance":
            need = "n * n" if p["c"] == "g" else "n"
            L.append('if ({}.Length < {}) throw new ArgumentException("{} needs {} values", nameof({}));'.format(p["name"], need, p["name"], need, p["name"]))
        elif p["kind"] == "span" and p["has_len"] and MULT.get(p["c"], 1) > 1:
            k = MULT[p["c"]]
            L.append('if (%s.Length %% %d != 0) throw new ArgumentException("%s holds groups of %d values", nameof(%s));' % (p["name"], k, p["name"], k, p["name"]))
        elif p["kind"] == "outspan" and name == "two_node_simulate":
            L.append('if ({}.Length % 2 != 0) throw new ArgumentException("output holds pairs", nameof({}));'.format(p["name"], p["name"]))
    if f["name"].startswith("variable_base_fit") or True:
        for p in ps:
            if p["name"] == "steps":
                L.append("ArgumentOutOfRangeException.ThrowIfNegative(steps);")
    L.append("NativeDetail detail = default;")
    if any(p["kind"] in ("span", "outspan") for p in mo["pub"]) or any(o["kind"] == "array" for o in mo["outs"]):
        L.append(f"{elem} dummy = 0;")
    for o in mo["outs"]:
        if o["kind"] == "scalar":
            L.append("{} {} = default;".format(elem, "r_" + o["c"]))
        elif o["kind"] == "struct":
            L.append("{} {} = default;".format(o["cs"], "r_" + o["c"]))
        elif o["kind"] == "array":
            size = o["size"] or "n"
            L.append("var r_{} = new {}[{}];".format(o["c"], elem, size))
    for p in mo["pub"]:
        if p["kind"] == "struct":
            L.append("{} s_{} = {};".format(p["cs"], p["c"], p["name"]))
    L.append("int status;")
    for p in mo["pub"]:
        if p["kind"] in ("span", "outspan"):
            L.append("fixed ({}* p_{} = {})".format(elem, p["c"], p["name"]))
    for o in mo["outs"]:
        if o["kind"] == "array":
            L.append("fixed ({}* p_{} = r_{})".format(elem, o["c"], o["c"]))
    # call arguments
    call = []
    for i, p in enumerate(ps):
        t = p["type"]
        c = p["name"]
        if c == "detail":
            call.append("&detail")
        elif t == "size_t":
            if c == "n" and mo["net"]:
                call.append("(nuint)n")
            elif c == "steps":
                call.append("(nuint)steps")
            elif c.endswith("_len") and c[:-4] in pubmap:
                q = pubmap[c[:-4]]
                k = MULT.get(c[:-4], 1)
                if q["kind"] == "outspan" and name == "two_node_simulate":
                    k = 2
                call.append("(nuint)(%s.Length / %d)" % (q["name"], k) if k > 1 else "(nuint){}.Length".format(q["name"]))
            elif c == "n":
                q = next(x for x in mo["pub"] if x["kind"] == "span")
                prev = ps[i - 1]["name"]
                q = pubmap[prev]
                k = MULT.get(prev, 1)
                call.append("(nuint)(%s.Length / %d)" % (q["name"], k) if k > 1 else "(nuint){}.Length".format(q["name"]))
            else:
                msg = "length {} of {}".format(c, f["name"])
                raise SystemExit(msg)
        elif c in pubmap and pubmap[c]["kind"] in ("span", "outspan"):
            call.append(f"(p_{c} == null ? &dummy : p_{c})")
        elif c in pubmap and pubmap[c]["kind"] == "struct":
            call.append("&s_" + c)
        elif c in pubmap and pubmap[c]["kind"] == "enum":
            call.append("(int)" + pubmap[c]["name"])
        elif c in pubmap:
            call.append(pubmap[c]["name"])
        elif c in outmap and outmap[c]["kind"] == "array":
            call.append(f"(p_{c} == null ? &dummy : p_{c})")
        elif c in outmap:
            call.append("&r_" + c)
        else:
            msg = "argument {} of {}".format(c, f["name"])
            raise SystemExit(msg)
    L.append("    status = Native.{}({});".format(pascal(f["name"]), ", ".join(call)))
    L.append("if (status != 0) throw EnergyBasicException.FromStatus(status, in detail);")
    scal = mo["scal"]
    if mo["rec"]:
        L.append("return new {}({});".format(mo["rec"], ", ".join("r_" + o["c"] for o in scal)))
    elif len(scal) == 1:
        L.append("return r_" + scal[0]["c"] + ";")
    elif mo["other"]:
        L.append("return r_" + mo["other"][0]["c"] + ";")
    return L


def main():
    funcs = [f for f in build() if f["ret"] == "int32_t " and f["name"] != "error_kind"]
    native, wrappers, records, sigs, dispatch = [], [], [], [], []
    seen_records = set()
    for f in funcs:
        mo = model(f)
        native.append(native_decl(f, mo))
        if mo["rec"]:
            fields = ", ".join("{} {}".format(mo["elem"], pascal(o["c"].removesuffix("_out"))) for o in mo["scal"])
            records.append("public readonly record struct {}({});".format(mo["rec"], fields))
        w = wrapper(f, mo)
        body = "\n".join("        " + x for x in w)
        wrappers.append(f"    public static unsafe {sig(mo)}\n    {{\n{body}\n    }}\n")
        sigs.append("{}\t{}".format(f["name"], sig(mo)))
        # dispatcher
        d = []
        conv = []
        outlocals = []
        for i, p in enumerate(mo["pub"]):
            a = "a[%d]" % i
            if p["kind"] == "scalar":
                conv.append(("F(%s)" if mo["single"] else "D(%s)") % a)
            elif p["kind"] == "enum":
                conv.append("({})I({})".format(p["cs"], a))
            elif p["kind"] == "int":
                conv.append(f"I({a})")
            elif p["kind"] == "span":
                conv.append(("Fa(%s)" if mo["single"] else "Da(%s)") % a)
            elif p["kind"] == "outspan":
                d.append("var o%d = %s(%s);" % (i, "Fa" if mo["single"] else "Da", a))
                conv.append("o%d" % i)
                outlocals.append("o%d" % i)
            elif p["kind"] == "struct":
                fields = STRUCTS["rm_energybasic_" + p["cs"].removesuffix("F32").lower() if False else None] if False else None
                cname = next(k for k in STRUCTS if struct_cs(k, mo["single"]) == p["cs"])
                n = len(STRUCTS[cname])
                vals = ", ".join(("(float)v%d[%d]" if mo["single"] else "v%d[%d]") % (i, j) for j in range(n))
                d.append("var v%d = Da(%s);" % (i, a))
                conv.append("new {}({})".format(p["cs"], vals))
        call = "RiceMath.EnergyBasic.EnergyBasic.{}({})".format(mo["cs_name"], ", ".join(conv))
        if mo["ret"] == "void":
            d.append(call + ";")
        else:
            d.append(f"Flatten({call}, o);")
        for lo in outlocals:
            d.append(f"Flatten({lo}, o);")
        key = ("f32:" if mo["single"] else "f64:") + mo["name"]
        dispatch.append('            case "{}":\n                {{\n{}\n                    break;\n                }}'.format(key, "\n".join("                    " + x for x in d)))
    # record structs of the C header
    for cname, fields in STRUCTS.items():
        single = cname.endswith("_f32")
        cs = struct_cs(cname, single)
        elem = "float" if single else "double"
        names = ", ".join(f"{elem} {pascal(n)}" for t, n in fields)
        records.append(f"[StructLayout(LayoutKind.Sequential)]\npublic readonly record struct {cs}({names});")
    Path("csharp/src/Native.g.cs").write_text(
        "// Generated by csharp/tools/gen_binding.py from capi/include/ricemath_energybasic.h. Do not edit by hand.\n"
        "using System.Runtime.InteropServices;\n\nnamespace RiceMath.EnergyBasic;\n\n"
        "internal static unsafe partial class Native\n{\n"
        + "\n".join('    [LibraryImport(Loader.LibraryName, EntryPoint = "rm_energybasic_{}")]\n    {}\n'.format(f["name"], native_decl(f, model(f))) for f in funcs)
        + "}\n", encoding="utf-8")
    Path("csharp/src/EnergyBasic.g.cs").write_text(
        "// Generated by csharp/tools/gen_binding.py from capi/include/ricemath_energybasic.h. Do not edit by hand.\n"
        "using System.Runtime.InteropServices;\n\nnamespace RiceMath.EnergyBasic;\n\n"
        + "\n\n".join(records) + "\n\npublic static partial class EnergyBasic\n{\n" + "\n".join(wrappers) + "}\n", encoding="utf-8")
    Path("csharp/tests/Dispatch.g.cs").write_text(
        "// Generated by csharp/tools/gen_binding.py from capi/include/ricemath_energybasic.h. Do not edit by hand.\n"
        "using RiceMath.EnergyBasic;\n\nnamespace EnergyBasic.Tests;\n\n"
        "internal static partial class Dispatch\n{\n"
        "    internal static void Call(string key, object[] a, List<double> o)\n    {\n        switch (key)\n        {\n"
        + "\n".join(dispatch) + '\n            default:\n                throw new InvalidOperationException("no method for " + key);\n        }\n    }\n}\n', encoding="utf-8")
    Path("csharp/tools/functions.txt").write_text("\n".join(sigs) + "\n", encoding="utf-8")


main()
