# Language coverage

Each language folder of this library should have each function of the C header. This page lists
the functions that a language cannot have, each with its technical reason. A function that is
only not written yet is not on this page: it is in `tools/language_gaps/LANGUAGE.txt`, and other tasks
write it. The tool `tools/check_language_functions.py` checks both lists in the gate.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
=======
| ada | iso13790_5r1c_demand_cn | the name is F64_Iso13790.Model.Demand_Cn |
| ada | iso13790_5r1c_step_cn | the name is F64_Iso13790.Model.Step_Cn |
| ada | iso13790_5r1c_step_exact | the name is F64_Iso13790.Model.Step_Exact |
| ada | iso13790_gain_split | the name is F64_Iso13790.Model.Gain_Split |
| ada | iso13790_gain_split_propagate | the name is F64_Iso13790.Model.Gain_Split (measured overload; optional correlation matrix) |
| ada | iso13790_gain_split_u | the name is F64_Iso13790.Model.Gain_Split (measured overload; optional correlation matrix) |
| ada | rc1_heat_for_setpoint | the name is F64_Rc.One.Heat_For_Setpoint |
| ada | rc1_heat_for_setpoint_propagate | the name is F64_Rc.One.Heat_For_Setpoint (measured overload; optional correlation matrix) |
| ada | rc1_heat_for_setpoint_u | the name is F64_Rc.One.Heat_For_Setpoint (measured overload; optional correlation matrix) |
| ada | rc1_steady | the name is F64_Rc.One.Steady |
| ada | rc1_steady_propagate | the name is F64_Rc.One.Steady (measured overload; optional correlation matrix) |
| ada | rc1_steady_u | the name is F64_Rc.One.Steady (measured overload; optional correlation matrix) |
| ada | rc1_step | the name is F64_Rc.One.Step |
| ada | rc1_step_propagate | the name is F64_Rc.One.Step (measured overload; optional correlation matrix) |
| ada | rc1_step_u | the name is F64_Rc.One.Step (measured overload; optional correlation matrix) |
| ada | rc1_time_constant | the name is F64_Rc.One.Time_Constant |
| ada | rc1_time_constant_propagate | the name is F64_Rc.One.Time_Constant (measured overload; optional correlation matrix) |
| ada | rc1_time_constant_u | the name is F64_Rc.One.Time_Constant (measured overload; optional correlation matrix) |
| ada | rc_network_steady | the name is F64_Rc_Network.Net.Steady |
| ada | rc_network_step_cn | the name is F64_Rc_Network.Net.Step_Cn |
| ada | rc_network_step_exact | the name is F64_Rc_Network.Net.Step_Exact |
| ada | rc_network_time_constants | the name is F64_Rc_Network.Net.Time_Constants |
| ada | two_node_steady | the name is F64_Rc.Two.Steady |
| ada | two_node_step | the name is F64_Rc.Two.Step |
| ada | two_node_time_constants | the name is F64_Rc.Two.Time_Constants |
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
>>>>>>> 182ef24dfe219088d92d78ca59f7709224d6bb9b
