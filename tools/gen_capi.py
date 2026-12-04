"""Generate the C99 interface from the deliberately restricted Rust export shapes."""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = Path("capi/include/ricemath_energybasic.h")
KINDS = {
    "real": "{r} {a}", "code": "int32_t {a}", "len": "size_t {a}",
    "slice": "const {r} *{a}", "pairs": "const {r} *{a}", "triples": "const {r} *{a}",
    "pair_in": "const {r} {a}[2]",
