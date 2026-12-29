// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::patch::Patch<usize>>::old_to_new
// Address: 0x10389962c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs1_NtCs3D23YHuNlAj_7deltadb5patchINtB5_5PatchjE10old_to_newCs5yj3heXl1W2_12delta_common(void *a0,unsigned long a1)
{
  unsigned long v1; // x13
  long v2; // x8
  unsigned long v3; // x11 | x9
  unsigned long v4; // x10 | x13
  unsigned long v5; // x11 | x9
  
  v3 = ((unsigned long *)a0)[2];
  if (v3) {
    v2 = ((long *)a0)[1];
    if (v3 != 1) { // branch-flip
      v4 = 0;
      v5 = v3;
      do {
        v1 = (v5 >> 1) + v4;
        if (*(unsigned long *)(v2 + v1 * 0x20) <= a1)
          v4 = v1;
        v5 -= v5 >> 1;
      } while (1 < v5);
    }
    else {
      v4 = 0;
    }
    v5 = *(unsigned long *)(v2 + v4 * 0x20);
    if (v5 != a1) {
      if (v5 < a1)
        v4 += 1;
      if (!v4)
        return a1;
      v4 -= 1;
    }
    if (v4 < v3) {
      v2 += v4 * 0x20;
      if (a1 < *(unsigned long *)(v2 + 8))
        return *(unsigned long *)(v2 + 0x10);
      a1 = (a1 - *(unsigned long *)(v2 + 8)) + *(long *)(v2 + 0x18);
    }
  }
  return a1;
}
