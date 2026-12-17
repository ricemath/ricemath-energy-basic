import re
H = open('capi/include/ricemath_energybasic.h').read().split('\n')
types = {}
funcs = []
for l in H:
    m = re.match(r'typedef struct (\w+) \{ (.*) \} \w+;', l)
    if m:
        types[m.group(1)] = [(f.split()[0], f.split()[1]) for f in m.group(2).split(';')
                             if f.strip() and 'char' not in f and 'uint' not in f]
        continue
    m = re.match(r'int32_t (rm_energybasic_\w+)\((.*)\);', l)
    if m and m.group(1) != 'rm_energybasic_error_kind':
        funcs.append((m.group(1)[len('rm_energybasic_'):], m.group(2)))


def ftype(n):
    return n.replace('rm_energybasic_', '')


def decl(ct):
    return {'double': 'real(c_double)', 'float': 'real(c_float)',
            'int32_t': 'integer(c_int32_t)', 'size_t': 'integer(c_size_t)'}[ct]


out = []
w = out.append
w('! Fortran binding of the ricemath-energy-basic C library (capi/include/ricemath_energybasic.h).')
w('! Every routine ends with status: 0 is success, any other value is an error code.')
w('! Use error_kind and error_kind_name to read it.')
w('module ricemath_energybasic')
w('  use, intrinsic :: iso_c_binding')
w('  implicit none')
w('  private')
w('  public :: error_kind, error_kind_name, version')
w('  integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NO_VALUE = 2')
w('  integer, parameter, public :: RM_NULL_POINTER = 3, RM_PANIC = 4, RM_UNKNOWN_ERROR = 5')
w('  integer, parameter, public :: RM_KIND_HEATING = 0, RM_KIND_COOLING = 1')
w('  integer, parameter, public :: RM_METHOD_MEAN = 0, RM_METHOD_MET_OFFICE = 1')
w('  integer, parameter, public :: RM_METHOD_SINGLE_SINE = 2')
for t, fs in types.items():
    tn = ftype(t)
    w(f'  type, bind(c), public :: {tn}')
    for ct, nm in fs:
        w(f'    {decl(ct)} :: {nm}')
    w(f'  end type {tn}')
pub = [n for n, _ in funcs]
for i in range(0, len(pub), 4):
    w('  public :: ' + ', '.join(pub[i:i + 4]))
w('  interface')
w('    function c_error_kind_name(code) bind(c, name="rm_energybasic_error_kind_name") result(p)')
w('      import :: c_int32_t, c_ptr')
w('      integer(c_int32_t), value :: code')
w('      type(c_ptr) :: p')
w('    end function c_error_kind_name')
w('    function c_error_kind(code) bind(c, name="rm_energybasic_error_kind") result(k)')
w('      import :: c_int32_t')
w('      integer(c_int32_t), value :: code')
w('      integer(c_int32_t) :: k')
w('    end function c_error_kind')
w('    function c_version() bind(c, name="rm_energybasic_version") result(p)')
w('      import :: c_ptr')
w('      type(c_ptr) :: p')
w('    end function c_version')
w('    function c_strlen(p) bind(c, name="strlen") result(n)')
w('      import :: c_ptr, c_size_t')
w('      type(c_ptr), value :: p')
w('      integer(c_size_t) :: n')
w('    end function c_strlen')
wr = []
for name, ps in funcs:
    plist = [p.strip() for p in ps.split(', ')]
    cargs = []; cdecl = []; wargs = []; wdecl = []; call = []
    i = 0
    while i < len(plist):
        p = plist[i]
        m = re.match(r'(const )?(\w+) \*(\w+)$', p)
        mm = re.match(r'(const )?(\w+) (\w+)\[(\d+)\]$', p)
        if 'error_detail' in p:
            cargs.append('detail'); cdecl.append('type(c_ptr), value :: detail'); call.append('c_null_ptr'); i += 1
            continue
        if mm:
            const, ct, nm, sz = mm.groups()
            it = 'in' if const else 'out'
            cargs.append(nm); cdecl.append(f'{decl(ct)}, intent({it}) :: {nm}({sz})')
            wargs.append(nm); wdecl.append(f'{decl(ct)}, intent({it}) :: {nm}({sz})'); call.append(nm); i += 1
            continue
        if m:
            const, ct, nm = m.groups()
            nxt = plist[i + 1] if i + 1 < len(plist) else ''
            it = 'in' if const else 'out'
            if ct.startswith('rm_energybasic_'):
                tn = ftype(ct)
                cargs.append(nm); cdecl.append(f'type({tn}), intent({it}) :: {nm}')
                wargs.append(nm); wdecl.append(f'type({tn}), intent({it}) :: {nm}'); call.append(nm); i += 1
                continue
            if nxt == 'size_t n' and nm in ('temps', 'days', 'months'):
                cargs += [nm, 'n']
                cdecl += [f'{decl(ct)}, intent({it}) :: {nm}(*)', 'integer(c_size_t), value :: n']
                wargs.append(nm); wdecl.append(f'{decl(ct)}, intent({it}) :: {nm}(:)')
                div = ' / 2' if nm == 'days' else ''
                call += [nm, f'int(size({nm}){div}, c_size_t)']; i += 2
                continue
            if name == 'degree_days_hitchin_months' and nm == 'out':
                cargs.append(nm); cdecl.append(f'{decl(ct)}, intent(out) :: {nm}(*)')
                wargs.append(nm); wdecl.append(f'{decl(ct)}, intent(out) :: {nm}(:)'); call.append(nm); i += 1
                continue
            if nxt == f'size_t {nm}_len':
                cargs += [nm, nm + '_len']
                cdecl += [f'{decl(ct)}, intent({it}) :: {nm}(*)', f'integer(c_size_t), value :: {nm}_len']
                wargs.append(nm); wdecl.append(f'{decl(ct)}, intent({it}) :: {nm}(:)')
                call += [nm, f'int(size({nm}), c_size_t)']; i += 2
                continue
            if const:
                cargs.append(nm); cdecl.append(f'{decl(ct)}, intent(in) :: {nm}(*)')
                wargs.append(nm); wdecl.append(f'{decl(ct)}, intent(in) :: {nm}(:)'); call.append(nm); i += 1
                continue
            cargs.append(nm); cdecl.append(f'{decl(ct)}, intent(out) :: {nm}')
            wargs.append(nm); wdecl.append(f'{decl(ct)}, intent(out) :: {nm}'); call.append(nm); i += 1
            continue
        ct, nm = p.split()
        cargs.append(nm); cdecl.append(f'{decl(ct)}, value :: {nm}')
        if ct == 'size_t':
            wargs.append(nm); wdecl.append(f'integer, intent(in) :: {nm}'); call.append(f'int({nm}, c_size_t)')
        elif ct == 'int32_t':
            wargs.append(nm); wdecl.append(f'integer, intent(in) :: {nm}'); call.append(f'int({nm}, c_int32_t)')
        else:
            wargs.append(nm); wdecl.append(f'{decl(ct)}, intent(in) :: {nm}'); call.append(nm)
        i += 1
    w(f'    function c_{name}(' + ', &\n        '.join(cargs) + ') &')
    w(f'        bind(c, name="rm_energybasic_{name}") result(status)')
    txt = ' '.join(cdecl)
    imps = {'c_int32_t', 'c_ptr'}
    for k in ['c_double', 'c_float', 'c_size_t']:
        if k in txt:
            imps.add(k)
    tset = {re.search(r'type\((\w+)\)', d).group(1) for d in cdecl if d.startswith('type(') and 'c_ptr' not in d}
    w('      import :: ' + ', '.join(sorted(imps | tset)))
    for d in cdecl:
        w('      ' + d)
    w('      integer(c_int32_t) :: status')
    w(f'    end function c_{name}')
    wr.append((name, wargs, wdecl, call))
w('  end interface')
w('contains')
for name, wargs, wdecl, call in wr:
    w(f'  subroutine {name}(' + ', &\n      '.join(wargs + ['status']) + ')')
    for d in wdecl:
        w('    ' + d)
    w('    integer, intent(out) :: status')
    w(f'    status = int(c_{name}( &')
    for j, a in enumerate(call):
        w('        ' + a + (', &' if j < len(call) - 1 else ' &'))
    w('        ))')
    w(f'  end subroutine {name}')
w('  integer function error_kind(code)')
w('    integer, intent(in) :: code')
w('    error_kind = int(c_error_kind(int(code, c_int32_t)))')
w('  end function error_kind')
w('  function error_kind_name(code) result(text)')
w('    integer, intent(in) :: code')
w('    character(len=:), allocatable :: text')
w('    text = c_text(c_error_kind_name(int(code, c_int32_t)))')
w('  end function error_kind_name')
w('  function version() result(text)')
w('    character(len=:), allocatable :: text')
w('    text = c_text(c_version())')
w('  end function version')
w('  function c_text(p) result(text)')
w('    type(c_ptr), intent(in) :: p')
w('    character(len=:), allocatable :: text')
w('    character(kind=c_char), pointer :: chars(:)')
w('    integer :: i, n')
w('    if (.not. c_associated(p)) then')
w('      text = ""')
w('      return')
w('    end if')
w('    n = int(c_strlen(p))')
w('    call c_f_pointer(p, chars, [n])')
w('    allocate (character(len=n) :: text)')
w('    do i = 1, n')
w('      text(i:i) = chars(i)')
w('    end do')
w('  end function c_text')
w('end module ricemath_energybasic')
open('fortran/src/ricemath_energybasic.f90', 'w').write('\n'.join(out) + '\n')
print(len(funcs), 'functions')
