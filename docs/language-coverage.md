# Language coverage

Each language folder of this library should have each function of the C header. This page lists
the functions that a language cannot have, each with its technical reason. A function that is
only not written yet is not on this page: it is in `tools/language_gaps/LANGUAGE.txt`, and other tasks
write it. The tool `tools/check_language_functions.py` checks both lists in the gate.

| language | function | reason |
| --- | --- | --- |
| csharp | heating_energy_from_degree_days | It gives a record of several results; the single functions that it joins are in this language (csharp/README.md, Functions not in C#). |
| csharp | heating_energy_year | It gives a record of several results; the single functions that it joins are in this language (csharp/README.md, Functions not in C#). |
| excel | iso13790_5r1c_demand_cn | the name is five_r1c_demand_cn |
| excel | iso13790_5r1c_step_cn | the name is five_r1c_step_cn |
| excel | iso13790_5r1c_step_exact | the name is five_r1c_step_exact |
| go | heating_energy_from_degree_days | It gives a record of several results; the single functions that it joins are in this language (go/capi_coverage_test.go, capiExceptions). |
| go | heating_energy_year | It gives a record of several results; the single functions that it joins are in this language (go/capi_coverage_test.go, capiExceptions). |
| go | iso13790_5r1c_demand_cn | the name is Iso13790FiveRoneCDemandCn |
| go | iso13790_5r1c_step_cn | the name is Iso13790FiveRoneCStepCn |
| go | iso13790_5r1c_step_exact | the name is Iso13790FiveRoneCStepExact |
