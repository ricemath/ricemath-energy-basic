"""Check java/pom.xml: well formed, Central fields present, version equal to Cargo.toml."""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()  # noqa: S314 - repository file, not untrusted
with Path("Cargo.toml").open(encoding="utf-8") as handle:
    found = re.search(r'^version = "([^"]*)"', handle.read(), re.MULTILINE)
if found is None:
    sys.exit("check_pom: Cargo.toml has no version")
version = found.group(1)
errors = []
if root.findtext("m:version", namespaces=NS) != version:
    errors.append("pom version differs from Cargo.toml")
errors.extend(
    "pom lacks " + field
    for field in ("groupId", "artifactId", "name", "description", "url")
    if not root.findtext("m:" + field, namespaces=NS)
)
errors.extend(
    "pom lacks " + field
    for field in ("licenses", "developers", "scm")
    if root.find("m:" + field, NS) is None
)
names = [n.text or "" for n in root.findall("m:licenses/m:license/m:name", NS)]
if sorted(names) != ["Apache-2.0", "MIT"]:
    errors.append("pom licences must be MIT and Apache-2.0")
if root.find("m:dependencies", NS) is not None:
    errors.append("pom has a dependency")
if errors:
    sys.exit("check_pom: " + "; ".join(errors))
print("pom ok", version)
