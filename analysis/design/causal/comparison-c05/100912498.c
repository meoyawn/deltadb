// Generated c pseudocode; not original source.
// Address: 0x100912498; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned int __RNvXs7_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtB5_8SliceOrd7compareCs8hsSsqM5tuH_9delta_app(void *a0,unsigned long a1,void *a2,unsigned long a3)
{
  int v1; // w0 | w8
  unsigned int v2; // w0 | w8
  unsigned long v3; // x2 | x8
  unsigned long v4; // x9
  unsigned long v5; // x1 | x19 | x20 | x23 | x3
  
  v5 = a3;
  if (a1 <= a3)
    v5 = a1;
  if (v5) {
    a2 = &((char *)a2)[9];
    a0 = &((char *)a0)[9];
    do {
      v3 = *(unsigned long *)((long)a0 + -9);
      v4 = *(unsigned long *)((long)a2 + -9);
      v2 = v4 < v3;
      if (v3 < v4)
        v2 = 0xffffffff;
      if (v3 == v4) {
        v2 = (unsigned int)((unsigned char *)a0)[-1] - (unsigned int)((unsigned char *)a2)[-1];
        if (!(v2 & 0xff)) {
          v3 = 0x10;
          if (!((unsigned char *)a0)[-1])
            v3 = 0x14;
          v1 = memcmp(a0,a2,v3);
          v2 = 0 < v1;
          if (v1 <= -1)
            v2 = 0xffffffff;
        }
      }
      if (v2 & 0xff)
        return v2;
      a2 = &((char *)a2)[0x20];
      a0 = &((char *)a0)[0x20];
      v5 -= 1;
    } while (v5);
  }
  v2 = a3 < a1;
  if (a1 < a3)
    v2 = 0xffffffff;
  return v2;
}
