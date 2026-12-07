I will inspect the existing Perl documentation and tests and preserve the task's file scope.
I will run the focused Perl checks, then the declared tools/gate.sh gate.
The retained finding reports concurrent golangci-lint; I will verify whether it recurs without changing gate controls.
I will keep implementation files unchanged unless a reproducible failure needs a scoped correction.
The existing implementation is present. The focused docs test correctly reports missing native build artifacts; the full gate will build them before prove. The temporary dist test passes.
