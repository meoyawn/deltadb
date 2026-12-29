// Generated c pseudocode; not original source.
// Address: 0x105c64308; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
bool __RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(long *a0,long *a1)
{
  long v1; // x8
  long v2; // x9
  unsigned long v3; // x2
  unsigned char v4; // w8
  unsigned char v5; // w9
  
  v4 = *(unsigned char *)&a0[1];
  v5 = *(unsigned char *)&a1[1];
  if ((v4 != 2) == (v5 != 2)) {
    if (v4 == 2 || v5 == 2)
      return 1;
    if ((((a0[0xb] == a1[0xb]) && (*(int *)&a0[4] == *(int *)&a1[4])) && (*a0 == *a1)) && (v4 == v5)) {
      if (v4 & 1) { // branch-flip
        if (*(long *)((long)a0 + 0x11) != *(long *)((long)a1 + 0x11) || *(long *)((long)a0 + 9) != *(long *)((long)a1 + 9))
          return 0;
      }
      else if ((*(long *)((long)a0 + 9) != *(long *)((long)a1 + 9) || *(long *)((long)a0 + 0x11) != *(long *)((long)a1 + 0x11)) || *(int *)((long)a0 + 0x19) != *(int *)((long)a1 + 0x19))
        return 0;
      v1 = a0[9];
      v3 = a0[10];
      v2 = a1[9];
      if ((((v1 == v2) && (v3 == a1[10])) || ((v3 == a1[10] && (!memcmp((void *)(v1 + 0x10),(void *)(v2 + 0x10),v3))))) && ((a0[5] == a1[5] && (*(char *)&a0[6] == *(char *)&a1[6])))) {
        if (!*(char *)&a0[6])
          return (*(long *)((long)a0 + 0x31) == *(long *)((long)a1 + 0x31) && *(long *)((long)a0 + 0x39) == *(long *)((long)a1 + 0x39)) && *(int *)((long)a0 + 0x41) == *(int *)((long)a1 + 0x41);
        return *(long *)((long)a0 + 0x31) == *(long *)((long)a1 + 0x31) && *(long *)((long)a0 + 0x39) == *(long *)((long)a1 + 0x39);
      }
    }
  }
  return 0;
}
