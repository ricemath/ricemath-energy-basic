Plan: generate csharp/src binding (LibraryImport) from the C header, no callbacks in header.
Tests: console program in csharp/tests, replay of fixture_results --x24 stream like Java ReplayTest.
Then gate steps, README page, page-list edits.
- 2026-12-23T13:40:23Z launcher: no commit for 75 s; 200 s elapsed. Files changed so far: README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-b2df7f32da5e49e89b51f1de7fccd9a0.md, go/README.md, java/README.md, python/README.md.
generator csharp/tools/gen_binding.py writes src/Native.g.cs, src/EnergyBasic.g.cs, tests/Dispatch.g.cs; README sections reuse java/README function text
binding builds (0 warnings); next: tests, gate step, README
tests build; running replay
- 2026-12-23T13:44:36Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: README.md, csharp/.editorconfig, csharp/Directory.Build.props, csharp/README.md, csharp/nuget.config, csharp/src/EnergyBasic.cs, csharp/src/EnergyBasic.g.cs, csharp/src/EnergyBasicException.cs, csharp/src/Loader.cs, csharp/src/Native.cs, csharp/src/Native.g.cs, csharp/src/RiceMath.EnergyBasic.csproj.
