// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::WorktreeList>::label_for_name
// Address: 0x10521c69c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsB_Csd3o7nXBhynO_6threadNtB5_12WorktreeList14label_for_name(char *a0,void *a1,void *a2,unsigned long a3)
{
  long v1; // x8
  void *v2; // x0
  long v3; // x22
  long v4; // x23
  long v5; // x24
  unsigned long *v6; // x24
  unsigned long v7; // q0
  
  if (((long *)a1)[2]) {
    v4 = 0;
    v3 = ((long *)a1)[1];
    v5 = ((long *)a1)[2] * 0x30;
    while ((v1 = v3 + v4, *(unsigned long *)(v1 + 0x10) != a3 || (v2 = *(void **)(v1 + 8), memcmp(v2,a2,a3)))) {
      v4 += 0x30;
      if (!(v5 - v4)) goto label_10521c758;
    }
    v3 += v4;
    if (v5 + -0x30 == v4) goto label_10521c770;
    v4 = (v5 - v4) + -0x30;
    v6 = (unsigned long *)(v3 + 0x40);
    while ((*v6 != a3 || (v2 = (void *)v6[-1], memcmp(v2,a2,a3)))) {
      v6 = &v6[6];
      v4 -= 0x30;
      if (!v4) {
label_10521c770:
        v7 = *(unsigned long *)(v3 + 0x28);
        *(unsigned long *)&a0[1] = *(unsigned long *)(v3 + 0x20);
        *(unsigned long *)&a0[9] = v7;
        *a0 = 1;
        return;
      }
    }
  }
label_10521c758:
  *a0 = 0;
  return;
}
