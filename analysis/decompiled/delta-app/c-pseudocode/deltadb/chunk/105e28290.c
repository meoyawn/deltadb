// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::chunk::ChunkSlice>::new
// Address: 0x105e28290; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(unsigned long *a0,unsigned char *a1,unsigned long a2)
{
  unsigned long v1; // x1 | x14 | x15
  unsigned long v2; // stack - 0x50
  unsigned long v3; // stack - 0x40
  unsigned long v4; // stack - 0x30
  char v5; // w2
  unsigned int v6; // w2
  char v7; // w3
  unsigned int v8; // w3
  char v9; // w4
  unsigned int v10; // w4
  unsigned long v11; // x5
  unsigned long v12; // d4 | x2 | x6
  long v13; // x9
  unsigned long v14; // x1 | x14
  unsigned char *v15; // x0 | x16 | x17
  unsigned char *v16; // x0 | x16 | x17
  unsigned char *v17; // x17
  unsigned char v18; // b4 | w19 | w7
  unsigned long v19; // d4
  unsigned char v20; // h4
  unsigned char v21; // s4
  unsigned char v22; // s4
  unsigned char v23; // d4
  unsigned char v24; // d4
  unsigned char v25; // d4
  unsigned char v26; // d4
  unsigned long v27; // d5 | x4
  unsigned long v28; // d5 | x3
  unsigned long v29; // stack - 0x48
  unsigned long v30; // stack - 0x38
  unsigned long v31; // stack - 0x28
  
  v2 = 0;
  v29 = 0;
  v3 = 0;
  v30 = 0;
  v4 = 0;
  v31 = 0;
  if (a2) {
    v13 = 0;
    v14 = a2;
    v15 = a1;
    do {
      v1 = v14;
      if (8 <= v14)
        v1 = 8;
      if (8 <= v14) {
        v11 = v1 & 8;
        v19 = *(unsigned long *)v15;
        v18 = v19;
        v20 = (unsigned long)v19 >> 8;
        v21 = (unsigned long)v19 >> 0x10;
        v22 = (unsigned long)v19 >> 0x18;
        v23 = (unsigned long)v19 >> 0x20;
        v24 = (unsigned long)v19 >> 0x28;
        v25 = (unsigned long)v19 >> 0x30;
        v26 = (unsigned long)v19 >> 0x38;
        v27 = CONCAT17(-(0xef < v26),CONCAT16(-(0xef < v25),CONCAT15(-(0xef < v24),CONCAT14(-(0xef < v23),CONCAT13(-(0xef < v22),CONCAT12(-(0xef < v21),CONCAT11(-(0xef < v20),-(0xef < v18)))))))) & dat_10914d908;
        v28 = CONCAT17(-(v26 == 10),CONCAT16(-(v25 == 10),CONCAT15(-(v24 == 10),CONCAT14(-(v23 == 10),CONCAT13(-(v22 == 10),CONCAT12(-(v21 == 10),CONCAT11(-(v20 == 10),-(v18 == 10)))))))) & dat_10914d908;
        v12 = CONCAT17(-('\xbf' < (char)v26),CONCAT16(-('\xbf' < (char)v25),CONCAT15(-('\xbf' < (char)v24),CONCAT14(-('\xbf' < (char)v23),CONCAT13(-('\xbf' < (char)v22),CONCAT12(-('\xbf' < (char)v21),CONCAT11(-('\xbf' < (char)v20),-('\xbf' < (char)v18)))))))) & dat_10914d908;
        v12 |= v12 >> 0x20;
        v12 |= v12 >> 0x10;
        v6 = (unsigned int)v12 | (unsigned int)(v12 >> 8);
        v5 = (char)v6;
        v28 |= v28 >> 0x20;
        v28 |= v28 >> 0x10;
        v8 = (unsigned int)v28 | (unsigned int)(v28 >> 8);
        v7 = (char)v8;
        v27 |= v27 >> 0x20;
        v27 |= v27 >> 0x10;
        v10 = (unsigned int)v27 | (unsigned int)(v27 >> 8);
        v9 = (char)v10;
        if (v1 != v11) {
          v16 = &v15[v11];
          goto label_105e2836c;
        }
      }
      else {
        v6 = 0;
        v8 = 0;
        v10 = 0;
        v11 = 0;
        v16 = v15;
label_105e2836c:
        do {
          v12 = v11 & 7;
          v11 += 1;
          v17 = &v16[1];
          v18 = *v16;
          v6 = (unsigned int)('\xbf' < (char)v18) << v12 | v6;
          v5 = (char)v6;
          v8 = (unsigned int)(v18 == 10) << v12 | v8;
          v7 = (char)v8;
          v10 = (unsigned int)(0xef < v18) << v12 | v10;
          v9 = (char)v10;
          v16 = v17;
        } while (v17 != &v15[v1]);
      }
      if (v13 == 0x10)
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0x10,0x10,0x10993d6a0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      ((char *)&v2)[v13] = v5;
      ((char *)&v3)[v13] = v7;
      ((char *)&v4)[v13] = v9;
      v13 += 1;
      v14 -= v1;
      v15 = &v15[v1];
    } while (v14);
  }
  a0[2] = 0;
  a0[3] = 0;
  a0[4] = 0;
  a0[5] = 0;
  a0[6] = 0;
  a0[7] = 0;
  *a0 = (unsigned long)a1;
  a0[1] = a2;
  return;
}
