I will inspect the merged two-node slice implementation, its fixtures, and spec checker.
The retained failure says the spec cannot find fixture rows, so I will trace that lookup first.
I will keep edits within the task file set and run the focused Rust test and project gate.
The generator wrote 3,510 rows per precision; focused replay found its args omitted state[1].
I fixed the generator serialization and regenerated both oracle tables; next I am replaying them.
The fixture rows also stored full trajectories per intermediate oracle point; I changed them to prefixes.
The scipy trajectory is now calculated once per case, and the replay checks route X plus all 3,510 rows.
I regenerated both precision tables successfully and am running the focused test now.
