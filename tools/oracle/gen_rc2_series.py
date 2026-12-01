"""Generate two-node simulation reference data from independent mpmath and scipy routes."""
from __future__ import annotations
import argparse
import datetime
import hashlib
import importlib.util
import pathlib
import sys
import platform
import mpmath as mp
import numpy as np
import scipy
from scipy.signal import cont2discrete, dlsim
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent

def load(name: str):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module
F = load("formulas")

def cases():
    nets = [[4., 9., 1., .5, .25], [1e6, 1e7, 100., 500., 0.], [1e3, 1e9, 50., 1000., 5.]]
    for ni, net in enumerate(nets):
        for n in [1, 4, 16, 64, 500]:
            dt = [0.0, .1, 600.][ni]
            ts = [float(i % 13 - 4) for i in range(n)]
            qa = [float((i % 7) * 3) for i in range(n)]
            qm = [float((i % 5) - 2) for i in range(n)]
            yield net, dt, [20., -5.], ts, qa, qm

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--date', required=True)
    args = ap.parse_args()
    for suffix, dtype in [('', np.float64), ('_f32', np.float32)]:
        path = ROOT / 'tests' / 'data' / f'rc2_series{suffix}.tsv'
        rows = []
        for net, dt, state, ts, qa, qm in cases():
            with mp.workdps(60):
                cur = list(map(mp.mpf, state))
                vals = []
                for to, a, m in zip(ts, qa, qm, strict=True):
                    inp = [*net, dt, *cur, to, a, m]
                    cur = [F.two_node_step_o(v, list(map(mp.mpf, inp))) for v in ('air', 'mass')]
                    vals.append(cur[:])
            t = dtype
            curf = [t(x) for x in state]
            eps = np.finfo(dtype).eps
            for i, (to, a, m, oracle) in enumerate(zip(ts, qa, qm, vals, strict=True)):
                arg = [t(x) for x in [*net, dt, *curf, to, a, m]]
                mirror = np.array([F.two_node_step_o(v, list(map(mp.mpf, [float(x) for x in arg]))) for v in ('air','mass')], dtype=dtype)
                # Route X: scipy discrete zero-order-hold system (float64, coarse check).
                amat = np.array([[-(net[2]+net[3])/net[0], net[3]/net[0]], [net[3]/net[1], -(net[3]+net[4])/net[1]]])
                bmat = np.array([[net[2]/net[0],1/net[0],0],[net[4]/net[1],0,1/net[1]]])
                Ad, Bd, _, _, _ = cont2discrete((amat, bmat, np.eye(2), np.zeros((2,3))), dt, method='zoh')
                # Route X runs independent scipy dlsim over the full prefix.
                us = np.column_stack((np.asarray(ts[:i+1]), np.asarray(qa[:i+1]), np.asarray(qm[:i+1])))
                tout_x, yout, _ = dlsim((Ad, Bd, np.eye(2), np.zeros((2,3)), 1.0), us, x0=np.asarray(state))
                xnext = yout[-1]
                for j in range(2):
                    o = float(oracle[j]); y=float(mirror[j]); scale=abs(o)+sum(abs(float(z)) for z in arg)
                    ratio=abs(y-o)/(eps*scale) if scale else 0.0
                    k=max(16, 2**int(np.ceil(np.log2(max(1.0,4*ratio)))))
                    if abs(y-o)>k*eps*scale: raise RuntimeError('mirror bound exceeded')
                    rows.append((i, j, net, dt, state, ts[:i+1], qa[:i+1], qm[:i+1], o, scale, k, float(xnext[j])))
                curf = [dtype(float(v)) for v in mirror]
        with path.open('w') as f:
            f.write(f'# generator=gen_rc2_series.py mpmath={mp.__version__} numpy={np.__version__} scipy={scipy.__version__} python={platform.python_version()} date={args.date} precision=60\n')
            f.write('# bound: |y-o| <= k eps scale; scale=|o|+sum_step |argument|; route X scipy.signal.cont2discrete+dlsim\n')
            f.write('function\tvariant\targs\tlist\terror\to\tscale\tk\tx\n')
            for row in rows:
                i,j,net,dt,state,ts,qa,qm,o,scale,k,x=row
                args_s=';'.join(map(str,[*net,dt,*state]))
                lists='|'.join(';'.join(map(str,z)) for z in [ts,qa,qm])
                f.write(f'two_node_simulate\t{"air" if j==0 else "mass"}\t{args_s}\t{lists}\t-\t{o:.17g}\t{scale:.17g}\t{k}\t{x:.17g}\n')
if __name__ == '__main__': main()
