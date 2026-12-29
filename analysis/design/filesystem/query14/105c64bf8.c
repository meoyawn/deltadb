// Generated c pseudocode; not original source.
// Address: 0x105c64bf8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvXsc_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_9CycleEdgeNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(unsigned long *a0,unsigned long *a1)
{
  long v1; // x21 | x8
  unsigned long v2; // x11
  int v3; // w0 | w8
  unsigned int v4; // w0 | w8
  unsigned long v5; // x11 | x2 | x8 | x9
  unsigned long v6; // x9
  
  v5 = a0[0x18];
  v6 = a1[0x18];
  v4 = v6 < v5;
  if (v5 < v6)
    v4 = 0xffffffff;
  if (v5 == v6) {
    v5 = *a1;
    v6 = *a0;
    v4 = v6 < v5;
    if (v5 < v6)
      v4 = 0xffffffff;
    if (v5 == v6) {
      v4 = (unsigned int)*(unsigned char *)&a1[1] - (unsigned int)*(unsigned char *)&a0[1];
      if (!(v4 & 0xff)) {
        v5 = 0x10;
        if (!*(unsigned char *)&a1[1])
          v5 = 0x14;
        v3 = memcmp((void *)((long)a1 + 9),(void *)((long)a0 + 9),v5);
        v4 = 0 < v3;
        if (v3 <= -1)
          v4 = 0xffffffff;
      }
    }
    if ((!(v4 & 0xff)) && (v4 = *(unsigned int *)&a0[4] < *(unsigned int *)&a1[4], *(unsigned int *)&a1[4] < *(unsigned int *)&a0[4]))
      v4 = 0xffffffff;
  }
  if (!(v4 & 0xff)) {
    v6 = a1[0x17];
    v2 = a0[0x17];
    v5 = v6;
    if (v2 <= v6)
      v5 = v2;
    v3 = memcmp((void *)(a1[0x16] + 0x10),(void *)(a0[0x16] + 0x10),v5);
    v1 = v6 - v2;
    if (v3)
      v1 = v3;
    v4 = 0 < v1;
    if (v1 <= -1)
      v4 = 0xffffffff;
  }
  if (!(v4 & 0xff)) {
    v5 = a1[5];
    v6 = a0[5];
    v4 = v6 < v5;
    if (v5 < v6)
      v4 = 0xffffffff;
    if (v5 == v6) {
      v4 = (unsigned int)*(unsigned char *)&a1[6] - (unsigned int)*(unsigned char *)&a0[6];
      if (!(v4 & 0xff)) {
        v5 = 0x10;
        if (!*(unsigned char *)&a1[6])
          v5 = 0x14;
        v3 = memcmp((void *)((long)a1 + 0x31),(void *)((long)a0 + 0x31),v5);
        v4 = 0 < v3;
        if (v3 <= -1)
          v4 = 0xffffffff;
        if (v4 & 0xff)
          return v4;
        goto label_105c64d3c;
      }
    }
    if (!(v4 & 0xff)) {
label_105c64d3c:
      v4 = *(unsigned int *)&a0[9] < *(unsigned int *)&a1[9];
      if (*(unsigned int *)&a1[9] < *(unsigned int *)&a0[9])
        v4 = 0xffffffff;
      return v4;
    }
  }
  return v4;
}
