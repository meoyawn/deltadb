// Generated c pseudocode; not original source.
// Address: 0x100998128; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMss_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_8FragmentNtNtB7_5delta7DeltaIdE6deleteCs8hsSsqM5tuH_9delta_app(void *a0,unsigned long *a1) // return-dupe x2
{
  unsigned long v1; // x23
  unsigned char v2; // w28
  unsigned long v3; // x8
  unsigned long *v4; // stack - 0x68 | stack - 0x70 | x10 | x25 | x26 | x8 | x9
  int v5; // w0 | w8
  unsigned int v6; // w8
  unsigned long v7; // x2 | x8
  char v8; // w8 | w9
  unsigned long v9; // q0 | x2 | x23 | x24 | x27 | x9
  long *v10; // x10 | x20 | x26
  long *v11; // x10 | x20 | x21 | x26
  unsigned long v12; // d1 | x24 | x8
  unsigned long v13; // q1 | x22 | x23 | x25
  unsigned long *v14; // stack - 0x68 | x20 | x25 | x26
  unsigned long v15; // x26
  
  v10 = &((long *)a0)[8];
  v12 = *(unsigned long *)((long)a0 + 0x60);
  v14 = &((unsigned long *)a0)[9];
  v9 = *v14;
  v11 = (long *)*v10;
  if (v12 <= 1) {
    v9 = v12;
    v11 = v10;
  }
  if (v9) { // branch-flip
    v15 = *a1;
    if (v9 != 1) { // branch-flip
      v13 = 0;
      v2 = *(unsigned char *)&a1[1];
      do {
        v1 = (v9 >> 1) + v13;
        v4 = (unsigned long *)&v11[v1 * 4];
        v7 = *v4;
        v6 = v15 < v7;
        if (v7 < v15)
          v6 = 0xffffffff;
        if (v7 == v15) {
          v6 = (unsigned int)*(unsigned char *)&v4[1] - (unsigned int)v2;
          if (!v6) {
            v7 = 0x10;
            if (!*(unsigned char *)&v4[1])
              v7 = 0x14;
            v5 = memcmp((void *)((long)v4 + 9),(void *)((long)a1 + 9),v7);
            v6 = 0 < v5;
            if (v5 <= -1)
              v6 = 0xffffffff;
          }
        }
        if ((v6 & 0xff) != 1)
          v13 = v1;
        v9 -= v9 >> 1;
      } while (2 <= v9);
    }
    else {
      v13 = 0;
    }
    v4 = (unsigned long *)&v11[v13 * 4];
    v9 = *v4;
    v8 = v15 < v9;
    if (v9 < v15)
      v8 = '\xff';
    if (v9 != v15) { // branch-flip
      if (!v8)
        return;
    }
    else {
      v8 = *(char *)&v4[1] - *(char *)&a1[1];
      if (!v8) {
        v9 = 0x10;
        if (!*(char *)&v4[1])
          v9 = 0x14;
        v5 = memcmp((void *)((long)v4 + 9),(void *)((long)a1 + 9),v9);
        v8 = 0 < v5;
        if (v5 <= -1)
          v8 = '\xff';
      }
      if (!v8)
        return;
    }
    if (v8 == '\xff')
      v13 += 1;
  }
  else {
    v13 = 0;
  }
  v4 = v14;
  if (v12 <= 1) {
    v12 = 1;
    v4 = (unsigned long *)((long)a0 + 0x60);
  }
  v9 = *v4;
  if (v9 != v12) // branch-flip
    v3 = v9 - v13;
  else {
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdj1_E21reserve_one_uncheckedCs8hsSsqM5tuH_9delta_app(v10);
    v11 = *v10;
    v9 = *v14;
    v3 = v9 - v13;
    v4 = v14;
  }
  if (v13 > v9)
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x10778de4a,0x14,0x10953a960); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v14 = (unsigned long *)((long)v11 + v13 * 0x20);
  if (v3)
    memmove(&v14[4],v14,v3 << 5);
  *v4 = v9 + 1;
  v9 = a1[1];
  v12 = a1[2];
  v13 = a1[3];
  *v14 = *a1;
  v14[1] = v9;
  v14[2] = v12;
  v14[3] = v13;
  return;
}
