import re
t=open('fortran/src/ricemath_energybasic.f90').read()
body=t[t.index('contains'):]
hdr=open('capi/include/ricemath_energybasic_uncertain.h').read()
names=re.findall(r'rm_energybasic_(\w+?)_propagate\(',hdr)
print(len(names))
for n in names:
    m=re.search(r'  (subroutine|function) %s\(.*?end \1 %s\n'%(n,n),body,re.S)
    if not m: print('MISSING',n); continue
    decl=re.findall(r'^\s+(\S.*?) :: (\w+)',m.group(0),re.M)
    print(n,[(a.replace('real(c_double)','d').replace('intent','i'),b) for a,b in decl if b!='status'])
