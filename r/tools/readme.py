"""Make the user page r/README.md and the man pages of the R package."""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / "tools"))

import check_pages

SOURCE = "https://github.com/ricemath/ricemath-energy-basic/tree/main/r"
ISSUES = "https://github.com/ricemath/ricemath-energy-basic/issues"
ONE_UNIT = "All temperatures are in one temperature unit."
FLOWS = "Use one consistent set of units."
NETWORK = (
    "`net` is a named list or vector with `c_air` and `c_mass` (heat capacities) and "
    "`g_air_out`, `g_air_mass` and `g_mass_out` (heat flow per degree)."
)

FIVE = (
    "`building` is a named list or vector with `h_ve`, `h_is`, `h_w`, `h_ms`, `h_em` (W/K) and "
    "`c_m` (J/K). `input` has `t_sup`, `t_ext` (temperatures), `phi_air`, `phi_surface` and "
    "`phi_mass` (W)."
)
NODES = (
    "`capacitance` (J/K), `g_out` (W/K) and `heat` (W) have one value for each node; `g` (W/K) is "
    "a symmetric square matrix with a zero diagonal."
)
STATE = "A list with `mass_end`, `mass_mean`, `surface` and `air` (temperatures)."

# name: (what it does, inputs and units, result) for the functions that functions.md leaves out.
EXTRA = {
    "hdd_single_triangle": (("Counts the heating degree days of one day when the temperature "
        "goes up and down in straight lines."), f"`t_min`, `t_max` and `base`. {ONE_UNIT}",
        "Degree days."),
    "cdd_single_triangle": (("Counts the cooling degree days of one day when the temperature "
        "goes up and down in straight lines."), f"`t_min`, `t_max` and `base`. {ONE_UNIT}",
        "Degree days."),
    "hdd_double_triangle": (("Like `hdd_single_triangle`, but the second half of the day ends "
        "at the lowest temperature of the next day."),
        f"`t_min`, `t_max`, `t_min_next` and `base`. {ONE_UNIT}", "Degree days."),
    "cdd_double_triangle": (("Like `cdd_single_triangle`, but the second half of the day ends "
        "at the lowest temperature of the next day."),
        f"`t_min`, `t_max`, `t_min_next` and `base`. {ONE_UNIT}", "Degree days."),
    "cdd_single_sine_horizontal": (("Counts cooling degree days, and treats temperatures above "
        "`upper` as equal to `upper`."), f"`t_min`, `t_max`, `base` and `upper`. {ONE_UNIT}",
        "Degree days."),
    "cdd_single_sine_vertical": (("Counts cooling degree days, and counts nothing while the "
        "temperature is above `upper`."), f"`t_min`, `t_max`, `base` and `upper`. {ONE_UNIT}",
        "Degree days."),
    "cdd_double_sine_horizontal": (("Like `cdd_single_sine_horizontal`, with the lowest "
        "temperature of the next day too."),
        f"`t_min`, `t_max`, `t_min_next`, `base` and `upper`. {ONE_UNIT}", "Degree days."),
    "cdd_double_sine_vertical": (("Like `cdd_single_sine_vertical`, with the lowest "
        "temperature of the next day too."),
        f"`t_min`, `t_max`, `t_min_next`, `base` and `upper`. {ONE_UNIT}", "Degree days."),
    "degree_day_sum": ("Adds the degree days of many days.", ("`days` (matrix with columns "
        f"lowest and highest temperature), `base`, `kind` and `method`. {ONE_UNIT}"),
        "Degree days."),
    "hdd_monthly_hitchin": (("Estimates the heating degree days of a month from its mean "
        "temperature, by the Hitchin formula."), (f"`t_mean`, `base`, `k` (spread factor of the "
        f"formula, per degree) and `days` (days in the month). {ONE_UNIT}"), "Degree days."),
    "cdd_monthly_hitchin": (("Estimates the cooling degree days of a month from its mean "
        "temperature, by the Hitchin formula."), (f"`t_mean`, `base`, `k` (spread factor of the "
        f"formula, per degree) and `days` (days in the month). {ONE_UNIT}"), "Degree days."),
    "degree_days_hitchin_months": ("Adds the Hitchin degree days of many months.", ("`months` "
        f"(matrix with columns mean temperature and days), `base`, `k` and `kind`. {ONE_UNIT}"),
        "Degree days."),
    "degree_days_from_bins": ("Counts degree days from hours in temperature bins.",
        f"`bin_temps`, `hours` (hours in each bin), `base` and `kind`. {ONE_UNIT}",
        "Degree days."),
    "bin_energy": ("Gives the heating energy from hours in temperature bins.",
        ("`bin_temps`, `hours`, `ua` (heat loss coefficient), `balance` (balance point) and "
        f"`efficiency`. {FLOWS}"), "Energy."),
    "temperature_bins": ("Adds each temperature to its bin.", ("`temps`, `lowest` (lower edge "
        "of the first bin), `width` (width of a bin) and `hours` (the counts so far, one for "
        f"each bin). {ONE_UNIT}"), "The new counts."),
    "degree_day_regression": (("Fits a straight line of energy against degree days at one base "
        "temperature."), f"`t_mean`, `energy`, `base` and `kind`. {FLOWS}",
        "A list with `intercept`, `slope` and `r_squared`."),
    "variable_base_fit": ("Tries several base temperatures and keeps the best line.",
        f"`t_mean`, `energy`, `kind`, `base_lo`, `base_hi` and `steps` (a count). {FLOWS}",
        "A list with `base`, `intercept`, `slope` and `r_squared`."),
    "rc1_heat_for_setpoints": (("Gives the heat for each time step that reaches each wanted "
        "temperature."), f"`r`, `c`, `dt`, `t0`, `t_out` and `t_set` (one value per step). {FLOWS}",
        "One heat input for each step."),
    "rc1_simulate": ("Gives the node temperature after each time step.",
        f"`r`, `c`, `dt`, `t0`, `t_out` and `q` (one value per step). {FLOWS}",
        "One temperature for each step."),
    "two_node_simulate": ("Gives the air and mass temperatures after each time step.",
        f"{NETWORK} `dt`, `state` (air, mass), `t_out`, `q_air` and `q_mass`. {FLOWS}",
        "A matrix with the columns `air` and `mass`."),
    "neutral_level": ("Finds the height where the stack effect moves no air.", ("`leaks` (matrix "
        "with columns height, coefficient and exponent), `rho_out` (outside air density), `g`, "
        "`t_in` and `t_out` (absolute temperatures)."), "A height."),
    "stack_flows": ("Gives the air flow through each leak from the stack effect.", ("`leaks` "
        "(matrix with columns height, coefficient and exponent), `rho_out`, `g`, `t_in` and "
        "`t_out` (absolute temperatures)."), "A list with `flows` and `inflow`."),
    "ach_from_decay": ("Gives the air change rate from the fall of a tracer gas.", ("`c0` and "
        "`c1` (first and last concentration), `c_out` (outside concentration) and `dt` (time "
        "between them)."), "Air changes for each time unit."),
    "ach_from_decay_series": ("Gives the air change rate from many tracer gas readings.",
        "`times`, `conc` (concentrations) and `c_out`.", "Air changes for each time unit."),
    "ach_from_constant_injection": (("Gives the air change rate when tracer gas goes in at a "
        "constant rate."), ("`rate` (gas volume for each time unit), `conc` and `c_out` (volume "
        "fractions) and `volume` of the room."), "Air changes for each time unit."),
    "wind_speed_power_law": ("Changes a wind speed to another height, by a power law.",
        "`speed_ref`, `z_ref` (its height), `z` and `alpha` (exponent).", "Wind speed."),
    "wind_speed_log_law": ("Changes a wind speed to another height, by a logarithm law.",
        "`speed_ref`, `z_ref`, `z` and `z0` (roughness length).", "Wind speed."),
    "iso13790_5r1c_step_cn": (("Moves the 5R1C building model of ISO 13790 forward by one "
        "Crank-Nicolson step."), (f"`building`, `dt`, `mass`, `input`. {FIVE} `dt` is the step in "
        "seconds, `mass` is the mass node temperature at the start."), STATE),
    "iso13790_5r1c_step_exact": (("Moves the 5R1C building model forward by one step, with the "
        "exact solution of the mass node equation."), (f"`building`, `dt`, `mass`, `input`. {FIVE} "
        "`dt` is the step in seconds, `mass` is the mass node temperature at the start."), STATE),
    "iso13790_5r1c_demand_cn": (("Gives the heat flow that holds the air at `set_air` over one "
        "Crank-Nicolson step of the 5R1C model."), (f"`building`, `dt`, `mass`, `input`, "
        f"`set_air`. {FIVE} `set_air` is the air temperature to hold."), "Heat flow in watts."),
    "iso13790_gain_split": (("Splits internal and solar gains into the air, surface and mass "
         "shares."),
        ("`phi_int`, `phi_sol` (heat flows, W), `air_fraction` (0 to 1), `a_m`, `a_t` (areas, m2), "
        "`h_w` (W/K) and `h_surface` (W/(m2 K))."),
        "A named vector with `air`, `surface` and `mass` (W)."),
    "rc_network_steady": ("Gives the steady node temperatures of an N-node network.",
        f"`capacitance`, `g_out`, `g`, `t_out` and `heat`. {NODES}",
        "A vector with one temperature for each node."),
    "rc_network_time_constants": ("Gives the time constants of an N-node network.",
        f"`capacitance`, `g_out` and `g`. {NODES}", "A vector with the time constants in seconds."),
    "rc_network_step_exact": ("Moves an N-node network forward by one step, exactly.",
        f"`capacitance`, `g_out`, `g`, `dt` (seconds), `state`, `t_out` and `heat`. {NODES}",
        "A vector with the node temperatures after the step."),
    "rc_network_step_cn": ("Moves an N-node network forward by one Crank-Nicolson step.",
        f"`capacitance`, `g_out`, `g`, `dt` (seconds), `state`, `t_out` and `heat`. {NODES}",
        "A vector with the node temperatures after the step."),
    "wind_speed_site": ("Changes a weather station wind speed to the wind speed at a building.",
        ("`speed_met`, `z_met`, `alpha_met`, `delta_met` (station height, exponent and boundary "
        "layer height), `z`, `alpha` and `delta` (the same for the building)."), "Wind speed."),
    "wind_pressure_at_height": ("Gives the wind pressure at a height.", ("`rho` (air density), "
        f"`cp` (pressure coefficient), `speed_ref`, `z_ref`, `z` and `alpha`. {FLOWS}"),
        "Pressure difference."),
}


def entries(root: Path) -> dict[str, list[str]]:
    """Map each function of functions.md to its plain lines (without `Method`)."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name, _, rest = block.partition("\n")
        body = re.split(r"^##? |^---", rest, flags=re.MULTILINE)[0]
        found[name.strip()] = [
            x.strip() for x in body.split("\n")
            if x.startswith("**")
            and not x.startswith(("**Method", "**More detail", "**How it fits"))
        ]
    return found


def description(root: Path, name: str) -> list[str]:
    """Return the plain lines of one function of the header."""
    found = entries(root)
    if name in found:
        return found[name]
    does, inputs, result = EXTRA[name]
    return [f"**In plain words:** {does}", f"**Inputs:** {inputs}", f"**Result:** {result}"]


def rd_text(line: str) -> str:
    """Return one Markdown line as Rd text."""
    line = line.replace("\\", "\\\\").replace("%", "\\%").replace("{", "\\{").replace("}", "\\}")
    return re.sub(r"`([^`]*)`", r"\\code{\1}", line.replace("**", ""))


def rd(root: Path, name: str, usage: str, inputs: list) -> str:
    """Return the man page of one function and its single precision form."""
    lines = [rd_text(x) for x in description(root, name)]
    arguments = "".join(f"\\item{{{p.name}}}{{See Details.}}\n" for p in inputs)
    return (
        "% Generated by python3 -I r/tools/gen_r.py. Do not edit by hand.\n"
        f"\\name{{{name}}}\n\\alias{{{name}}}\n"
        + (f"\\alias{{{name}_f32}}\n" if f"{name}_f32(" in usage else "")
        + f"\\title{{{name}}}\n"
        f"\\description{{\n{lines[0]}\n}}\n\\usage{{\n{usage}\n}}\n"
        f"\\arguments{{\n{arguments}}}\n\\details{{\n" + "\n\n".join(lines[1:]) + "\n}\n"
    )


def page(root: Path) -> str:
    """Return the text of r/README.md."""
    text = (root / "capi/include/ricemath_energybasic.h").read_text(encoding="utf-8")
    header = dict.fromkeys(
        n.removesuffix("_f32")
        for n in re.findall(r"^int32_t rm_energybasic_(\w+)\(.*rm_energybasic_error_detail",
                            text, re.MULTILINE)
        # The forms of this language come with its own task.
        if not n.endswith(("_ratio", "_i64"))
    )
    listed = [n for n in entries(root) if n in header]
    names = listed + [n for n in header if n not in listed]
    sections = "".join(
        f"### {n}\n\n" + "\n\n".join(description(root, n)) + "\n\n" for n in names
    )
    skipped = [n for n in check_pages.public_functions(root) if n not in header]
    note = f"Not in this language: {', '.join(skipped)}\n\n" if skipped else ""
    example = (root / "r/examples/example.R").read_text(encoding="utf-8")
    output = root / "r/examples/example.out"
    printed = output.read_text(encoding="utf-8") if output.is_file() else ""
    return f"""# ricemath-energy-basic for R

{check_pages.LANGUAGES}

This package does the small sums that a building energy study needs, from R. It gives degree
days, degree-day energy, air infiltration, a blower-door fit and simple thermal models.

## Install

You need R 4.1 or later, a C compiler, git and Rust (cargo). These steps are for Linux.

```sh
git clone https://github.com/ricemath/ricemath-energy-basic.git
cd ricemath-energy-basic
cargo build --release -p ricemath-energy-basic-capi
export RICEMATH_ENERGY_BASIC_INCLUDE="$PWD/capi/include"
export RICEMATH_ENERGY_BASIC_STATICLIB="$PWD/target/release/libricemath_energy_basic_capi.a"
R CMD INSTALL r
```

## Example

```r
{example}```

The output is:

<!-- expected output of r/examples/example.R -->
```text
{printed}```

## Uncertain inputs

Plain calls do not change. A call with numbers gives numbers, as in the example above. This part is
for the case where you know how far an input can be wrong.

An uncertain input is an object of the S3 class `"uncertain"`. The package looks for the
functions `nominal(x)` and `std_dev(x)` in your session, and for `correlation(x, y)` if you
define it. The package adds no new dependency. Pass the object in the same place and in the same
argument order as a number. Two results that come from one input are linked, so their difference
has the combined deviation and not that of independent values.

Plain and uncertain calls side by side:

```r
plain <- hdd_met_office(5, 20, 15.5)          # a number
measured <- hdd_met_office(outside, 20, 15.5) # an uncertain value, with outside = 5 plus or \
minus 0.5
std_dev(measured)                             # the deviation of the result
nominal(measured) == plain                    # TRUE
```

- A deviation of 0 adds no deviation to the result. A temperature deviation is a \
difference in degrees.
- When an input is within two standard deviations of a limit or of a switch in a formula, the call
  gives the result and a warning of class `near_limit`. The result is valid.
- When the deviation is not available at a formula seam, the call stops with an error of class
  `energybasic_unavailable`.
- An input outside its range raises `energybasic_error`, and the error names the input.
- Give one uncertain value per input. A list of uncertain values is not \
accepted: call once for each.

## Read an error

A function stops with an R error when the library rejects an input. Your R session goes on.
Catch the error with `tryCatch(..., energybasic_error = function(e) e)`. The error has these parts:

- `kind`: `invalid_input` (correct the input) or `no_value` (there is no finite result).
- `field`: the name of the input, for example `t_max`. It can be `NA`.
- `reason`: a short text.
- `status`: the number of the C library.

R itself also stops you, with a plain error, when an input is not a number.

## Inputs and results

- Functions other than `heating_energy_year` and `heating_energy_from_degree_days` also have a single precision form. Its name ends in `_f32`.
- `kind` is `"heating"` or `"cooling"`. `method` is `"mean"`, `"met_office"` or `"single_sine"`.
- Some lists have a fixed shape. `days` and `months` are matrices with 2 columns, and `leaks`
  is a matrix with 3 columns.
- {NETWORK}
- Results of the 5R1C step functions are named lists; the network functions give a vector.
- `energybasic_version()` gives the version of the C library.

## Functions

{sections}{note}## Release notes

- 0.1.1 (not on CRAN): the first R package. It uses version 0.1.1 of the library.

## Help

Ask a question or report a problem on the [issues page]({ISSUES}).
The [source folder]({SOURCE}) holds the code of this package.

{check_pages.FOOTER}
"""
