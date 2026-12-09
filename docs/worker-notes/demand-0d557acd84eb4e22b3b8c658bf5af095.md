Plan: add python/pyo3 (cdylib, pyo3 =0.30.1 abi3), exception classes mirroring ctypes classes, 3 pytest files, gate step, workspace exclude.
Finding: python/pyrmathenergybasic/_errors.py does not exist; the classes live in _native.py. Parity test reads _native.py with ast.
