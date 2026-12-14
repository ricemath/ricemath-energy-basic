Plan: batch API for balance_point, degree_day_energy, ua_from_energy, air_changes_per_hour (pure arithmetic).
Left out: rc1_step, rc1_simulate (exp), sine methods (trig), fit and ach_from_decay_series (loops, early stop), power_law_flow (pow).
Write tests/batch.rs, src/batch.rs, src/batch/kernel.rs, export in lib.rs, then run tools/gate.sh.
