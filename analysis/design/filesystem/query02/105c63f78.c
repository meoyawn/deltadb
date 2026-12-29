// Generated c pseudocode; not original source.
// Address: 0x105c63f78; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvXs7_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_7InodeIdINtNtCs2EvyNBZUBuT_17delta_collections5btree10SeekTargetINtNtCs8Mbv00yxnRz_4core6option6OptionBK_EE3cmp(unsigned long *a0,unsigned long *a1) // early-return
{
  int v1; // w0 | w8
  unsigned int v2; // w0 | w10 | w8
  unsigned long v3; // x10 | x2
  unsigned long v4; // x11
  
  if (*(unsigned char *)&a1[1] == 2)
    return 1;
  v3 = *a0;
  v4 = *a1;
  v2 = v4 < v3;
  if (v3 < v4)
    v2 = 0xffffffff;
  if (v3 == v4) {
    v2 = (unsigned int)*(unsigned char *)&a0[1] - (unsigned int)*(unsigned char *)&a1[1];
    if (!v2) {
      v3 = 0x10;
      if (!*(unsigned char *)&a0[1])
        v3 = 0x14;
      v1 = memcmp((void *)((long)a0 + 9),(void *)((long)a1 + 9),v3);
      v2 = 0 < v1;
      if (v1 <= -1)
        v2 = 0xffffffff;
    }
  }
  if (!(v2 & 0xff)) {
    v2 = *(unsigned int *)&a1[4] < *(unsigned int *)&a0[4];
    if (*(unsigned int *)&a0[4] < *(unsigned int *)&a1[4])
      v2 = 0xffffffff;
    return v2;
  }
  return v2;
}
