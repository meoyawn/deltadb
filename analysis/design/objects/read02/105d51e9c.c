// Generated c pseudocode; not original source.
// Address: 0x105d51e9c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvMs10_NtCs3D23YHuNlAj_7deltadb7historyNtB6_9MapValues3get(unsigned long *a0)
{
  char (*v1)[16]; // x25 | x26 | x8
  unsigned long v2; // x2
  unsigned long *v3; // stack - 0x68 | x0 | x19 | x21
  unsigned long v4; // d1 | stack - 0x88 | x27
  unsigned char v5; // stack - 0x80 | w28
  undefined8 v6; // d0 | stack - 0xa7 | stack - 0xd0
  unsigned long v7; // q1 | stack - 0x80 | w28
  int v8; // w0 | w8
  char v9; // w8
  unsigned long v10; // x23 | x8
  unsigned long v11; // stack - 0xc1 | x8
  unsigned long *v12; // stack - 0x68 | x0 | x19 | x21
  unsigned char v13; // stack - 0x80 | w20 | w28 | w8
  unsigned long *v14; // stack - 0x68 | x21
  unsigned long v15; // d1 | stack - 0x88 | x22 | x27
  undefined8 v16; // d0 | stack - 0xd0
  undefined7 v17; // stack - 0xc8
  char v18; // stack - 0xc1
  undefined7 v19; // stack - 0xc0
  undefined7 v20; // stack - 0x9f | stack - 0xc8
  char v21; // stack - 0x98 | stack - 0xc1
  undefined7 v22; // stack - 0x97 | stack - 0xc0
  unsigned long *v23; // stack - 0x68 | stack - 0x90 | x0 | x19 | x21
  unsigned long v24; // d1 | stack - 0x88 | x27
  unsigned long v25; // d0 | stack - 0x78
  unsigned long v26; // q0 | stack - 0x70
  unsigned long *v27; // stack - 0x68 | x21
  
  v10 = a0[8];
  v12 = a0;
  if (2 <= v10) {
    v12 = (unsigned long *)*a0;
    v10 = a0[1];
  }
  if ((v10) && (v13 = *(unsigned char *)&v12[1], v13 != 2)) {
    if (v10 - 1) {
      v15 = *v12;
      v16 = *(unsigned long *)((long)v12 + 9);
      v17 = SUB87(*(unsigned long *)((long)v12 + 0x11),0);
      v10 = v10 - 1 & 0x3ffffffffffffff;
      v19 = (undefined7)(v12[3] >> 8);
      v18 = (char)v12[3];
      v3 = v12;
      do {
        v14 = &v3[8];
        v6 = v16;
        v20 = v17;
        v22 = v19;
        v21 = v18;
        v24 = *v14;
        v25 = v3[10];
        v26 = v3[0xb];
        v4 = v24;
        v7 = v3[9];
        v23 = v12;
        *(unsigned char *)&v7 = (unsigned char)v3[9];
        v5 = v7;
        v27 = v14;
        if (v15 != v24) { // branch-flip
          v9 = v24 < v15;
          if (v15 < v24)
            v9 = '\xff';
        }
        else {
          v9 = v13 - (unsigned char)v7;
          if (!v9) {
            v2 = 0x10;
            if (!(v13 & 1))
              v2 = 0x14;
            v8 = memcmp(&v6,(void *)((long)&v7 + 1),v2);
            v9 = 0 < v8;
            if (v8 <= -1)
              v9 = '\xff';
          }
        }
        v1 = (char (*)[16])&v6;
        if (v9 <= '\0') {
          v1 = (char (*)[16])((long)&v7 + 1);
          v15 = v4;
          v13 = v5;
        }
        v17 = SUB167(*v1,8);
        v16 = SUB168(*v1,0);
        v11 = *(unsigned long *)((long)*v1 + 0xf);
        v19 = (undefined7)((unsigned long)v11 >> 8);
        v18 = (char)v11;
        if (v9 <= '\0')
          v12 = v14;
        v10 -= 1;
        v3 = v14;
      } while (v10);
      if (v13 == 2) {
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109939768); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
    }
    return v12;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109939768);
}
