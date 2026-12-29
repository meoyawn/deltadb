// Generated c pseudocode; not original source.
// Address: 0x105c63ca8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvXs4_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB5_13InodeLocationNtNtCs8Mbv00yxnRz_4core3cmp3Ord3cmp(void *a0,void *a1)
{
  long v1; // x19 | x8
  unsigned long v2; // x11
  char v3; // w9
  char v4; // w10
  int v5; // w0 | w8
  unsigned int v6; // w12 | w8
  unsigned int v7; // w0 | w12 | w8
  unsigned long v8; // x11 | x2 | x8 | x9
  unsigned long v9; // x11 | x9
  
  v3 = ((char *)a0)[8];
  v8 = 0;
  if (v3 != '\x02')
    v8 = ((unsigned long *)a0)[0xb];
  v4 = ((char *)a1)[8];
  v9 = 0;
  if (v4 != '\x02')
    v9 = ((unsigned long *)a1)[0xb];
  v7 = (v4 != '\x02') < (v3 != '\x02');
  if ((v3 != '\x02') < (v4 != '\x02'))
    v7 = 0xffffffff;
  v6 = v9 < v8;
  if (v8 < v9)
    v6 = 0xffffffff;
  if (v8 == v9)
    v6 = v7;
  if ((v4 != '\x02' && v3 != '\x02') && !(v6 & 0xff)) {
    v8 = ((unsigned long *)a0)[5];
    v9 = ((unsigned long *)a1)[5];
    v6 = v9 < v8;
    if (v8 < v9)
      v6 = 0xffffffff;
    if (v8 == v9) {
      v6 = (unsigned int)((unsigned char *)a0)[0x30] - (unsigned int)((unsigned char *)a1)[0x30];
      if (!(v6 & 0xff)) {
        v8 = 0x10;
        if (!((unsigned char *)a0)[0x30])
          v8 = 0x14;
        v5 = memcmp((void *)((long)a0 + 0x31),(void *)((long)a1 + 0x31),v8);
        v7 = 0 < v5;
        if (v5 <= -1)
          v7 = 0xffffffff;
        if (v7 & 0xff)
          return v7;
        goto label_105c63da0;
      }
    }
    if (!(v6 & 0xff)) {
label_105c63da0:
      v9 = ((unsigned long *)a0)[10];
      v2 = ((unsigned long *)a1)[10];
      v8 = v9;
      if (v2 <= v9)
        v8 = v2;
      v5 = memcmp((void *)(((long *)a0)[9] + 0x10),(void *)(((long *)a1)[9] + 0x10),v8);
      v1 = v9 - v2;
      if (v5)
        v1 = v5;
      v7 = 0 < v1;
      if (v1 <= -1)
        v7 = 0xffffffff;
      return v7;
    }
  }
  return v6;
}
