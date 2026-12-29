// Generated c pseudocode; not original source.
// Address: 0x105ddb53c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(long *a0,unsigned long *a1,unsigned long a2,unsigned long a3) // return-dupe
{
  long v1; // x9
  unsigned long *v2; // x9
  bool v3; // cy | tmpcy
  unsigned long v4; // q0 | x8
  unsigned long v5; // q1 | x10
  unsigned long v6; // x11
  long v7; // x20
  unsigned long v8; // d1 | x12
  
  if (a2 & 1) { // branch-flip
    if (*(char *)&a1[5] != '\x01')
      return 1;
    v4 = *a1;
  }
  else {
    if (!a3)
      return 0;
    v4 = *a1;
    if (CARRY8(v4,a3))
      return 1;
  }
  v7 = a0[2];
  if ((((v7) && (v1 = a0[1] + v7 * 0x40, *(char *)(v1 + -0x18) == *(char *)&a1[5])) && (*(unsigned long *)(v1 + -0x38) == a1[1])) && (*(char *)(v1 + -0x30) == *(char *)&a1[2])) {
    if (*(char *)(v1 + -0x30)) { // branch-flip
      if (*(long *)(v1 + -0x27) != *(long *)((long)a1 + 0x19) || *(long *)(v1 + -0x2f) != *(long *)((long)a1 + 0x11)) goto label_105ddb634;
    }
    else if ((*(long *)(v1 + -0x2f) != *(long *)((long)a1 + 0x11) || *(long *)(v1 + -0x27) != *(long *)((long)a1 + 0x19)) || *(int *)(v1 + -0x1f) != *(int *)((long)a1 + 0x21)) goto label_105ddb634;
    if ((!(*(unsigned int *)(v1 + -0x10) & 1)) && (v5 = *(unsigned long *)(v1 + -8), v8 = *(unsigned long *)(v1 + -0x40) + v5, *(unsigned long *)(v1 + -0x40) <= v8 && v8 == v4)) {
      if (a2 & 1) // branch-flip
        v6 = 1;
      else {
        v3 = CARRY8(v5,a3);
        v5 += a3;
        if (v3)
          return 1;
        v6 = 0;
      }
      *(unsigned long *)(v1 + -0x10) = v6;
      *(unsigned long *)(v1 + -8) = v5;
      return 0;
    }
  }
label_105ddb634:
  if (v7 == *a0)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_();
  v2 = (unsigned long *)(a0[1] + v7 * 0x40);
  v4 = a1[1];
  v8 = a1[2];
  v5 = a1[3];
  *v2 = *a1;
  v2[1] = v4;
  v2[2] = v8;
  v2[3] = v5;
  v4 = a1[5];
  v2[4] = a1[4];
  v2[5] = v4;
  v2[6] = a2;
  v2[7] = a3;
  a0[2] = v7 + 1;
  return 0;
}
