// Generated c pseudocode; not original source.
// Address: 0x105c60f24; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsj_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdE12insert_ownerB7_(void *a0,unsigned long *a1,unsigned long *a2,unsigned long a3) // return-dupe
{
  unsigned char v1; // w16
  unsigned long *v2; // x10 | x12 | x9
  unsigned long v3; // d1 | x10
  unsigned long v4; // q0 | x11
  unsigned long *v5; // x10 | x12 | x9
  long v6; // x13 | x8
  unsigned long *v7; // x22 | x8
  unsigned long v8; // q1
  
  v4 = *(unsigned long *)((long)a0 + 0x18);
  v6 = 0x10;
  if (v4 <= 1)
    v6 = 0;
  v7 = (unsigned long *)((long)a0 + 0x18 + v6);
  v2 = *(unsigned long **)(unsigned long *)((long)a0 + 0x20);
  if (v4 <= 1)
    v2 = (unsigned long *)((long)a0 + 0x20);
  v3 = *v7;
  if (v3) {
    v6 = v3 * 0x58;
    v1 = *(unsigned char *)&a1[1];
    v5 = v2; // branch-flip
    if (v1 & 1) {
      do {
        if (((*(int *)&v5[5] == *(int *)&a1[4]) && (v5[1] == *a1)) && ((*(unsigned char *)&v5[2] == v1 && (*(long *)((long)v5 + 0x19) == *(long *)((long)a1 + 0x11) && *(long *)((long)v5 + 0x11) == *(long *)((long)a1 + 9))))) {
label_105c6102c:
          if (a3 >= *v5) {
            *v5 = a3;
            v4 = a2[1];
            v3 = a2[2];
            v8 = a2[3];
            v5[6] = *a2;
            v5[7] = v4;
            v5[8] = v3;
            v5[9] = v8;
            *(char *)&v5[10] = 1;
            return;
          }
          return;
        }
        v5 = &v5[0xb];
        v6 -= 0x58;
      } while (v6);
    }
    else {
      do {
        if ((((*(int *)&v5[5] == *(int *)&a1[4]) && (v5[1] == *a1)) && (*(unsigned char *)&v5[2] == v1)) && ((*(long *)((long)v5 + 0x11) == *(long *)((long)a1 + 9) && *(long *)((long)v5 + 0x19) == *(long *)((long)a1 + 0x11)) && *(int *)((long)v5 + 0x21) == *(int *)((long)a1 + 0x19))) goto label_105c6102c;
        v5 = &v5[0xb];
        v6 -= 0x58;
      } while (v6);
    }
  }
  if (v4 <= 1)
    v4 = 1;
  if (v3 == v4) {
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs3D23YHuNlAj_7deltadb15file_tree_state18FileTreeEntryOwnerNtNtBN_5delta7DeltaIdEj1_E21reserve_one_uncheckedBN_((long)a0 + 0x18);
    v7 = &((unsigned long *)a0)[5];
    v3 = *v7;
    v2 = ((unsigned long **)a0)[4];
  }
  v2 = &v2[v3 * 0xb];
  *v2 = a3;
  v4 = a1[1];
  v3 = a1[2];
  v8 = a1[3];
  v2[1] = *a1;
  v2[2] = v4;
  v2[3] = v3;
  v2[4] = v8;
  v2[5] = a1[4];
  v4 = a2[1];
  v3 = a2[2];
  v8 = a2[3];
  v2[6] = *a2;
  v2[7] = v4;
  v2[8] = v3;
  v2[9] = v8;
  *(char *)&v2[10] = 1;
  *v7 = *v7 + 1;
  return;
}
