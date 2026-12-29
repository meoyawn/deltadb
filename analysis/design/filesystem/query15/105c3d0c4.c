// Generated c pseudocode; not original source.
// Address: 0x105c3d0c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvMs1_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_5InodeNtNtB7_7history12WorktreeFileE23has_pending_cycle_breakB7_(long *a0) // return-dupe
{
  unsigned long v1; // x19 | x8 | x9
  long *v2; // x0 | x22 | x23 | x24
  unsigned long v3; // x0 | x26 | x8
  unsigned long v4; // x20 | x26
  long *v5; // x0 | x21 | x22 | x23 | x24
  long *v6; // x0 | x21 | x22 | x23 | x24
  long v7; // x25
  
  if (*(unsigned char *)&a0[0x88] & 1)
    return 0;
  v3 = a0[0xc];
  v1 = a0[1];
  if (v3 <= 1)
    v1 = v3;
  if (!v1)
    return 0;
  v2 = (long *)*a0;
  if (v3 <= 1)
    v2 = a0;
  if (v1 != 1) { // branch-flip
    v4 = 0;
    v7 = (v1 * 0x60 - 0x60 >> 5) * -0x5555555555555555;
    v3 = 1;
    v6 = v2;
    v5 = v2;
    do {
      v5 = &((long *)v5)[0xc];
      if ((char)__RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(v6,v5) <= '\0') {
        v4 = v3;
        v6 = v5;
      }
      v3 += 1;
      v7 -= 1;
    } while (v7);
  }
  else {
    v4 = 0;
  }
  if (v1 <= v4) // branch-flip
    v3 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v4,v1,0x109931318);
  else {
    v3 = a0[0xd];
    if (v3 < v1)
      return __RNvXsL_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v2[v4 * 0xc],&v2[v3 * 0xc]) ^ 1;
  }
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v3,v1,0x1099310d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
