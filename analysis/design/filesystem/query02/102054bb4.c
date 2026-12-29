// Generated c pseudocode; not original source.
// Address: 0x102054bb4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvMsj_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdE11owner_entryCskBvt0J3yUNa_11acp_harness(void *a0) // early-return
{
  unsigned long v1; // x2
  unsigned long *v2; // x24 | x8
  long *v3; // x0
  long v4; // tmp
  unsigned long v5; // d0 | stack - 0x98 | x28
  char v6 [8]; // stack - 0x90
  unsigned long v7; // d0 | stack - 0x100 | stack - 0x120 | stack - 0xc7
  char v8 [8]; // stack - 0x90 | w8 | w9
  int v9; // w0 | w8
  unsigned long *v10; // stack - 0x70 | x0 | x20 | x25
  unsigned long *v11; // stack - 0x70 | x0 | x20 | x25
  char v12; // w8
  long v13; // x8
  unsigned long v14; // x9
  unsigned char v15; // stack - 0x90 | w19 | w8 | w9
  unsigned long *v16; // stack - 0x70 | x0 | x20
  unsigned long v17; // x21 | x27
  unsigned long v18; // d0 | stack - 0x98 | x11 | x12 | x22 | x28 | x9
  unsigned long v19; // x26
  unsigned long v20; // x27
  unsigned long v21; // d0 | stack - 0x100 | stack - 0x120
  undefined7 v22; // stack - 0x118 | stack - 0xf8
  char v23; // stack - 0x111 | stack - 0xf1
  undefined7 v24; // stack - 0x110 | stack - 0xf0
  unsigned long v25; // q0 | stack - 0x109 | stack - 0xe9
  unsigned long v26; // d0 | stack - 0x100 | stack - 0x120
  undefined7 v27; // stack - 0x118 | stack - 0xf8
  char v28; // stack - 0x111 | stack - 0xf1
  undefined7 v29; // stack - 0x110 | stack - 0xf0
  unsigned long v30; // q0 | stack - 0x109 | stack - 0xe9
  undefined7 v31; // stack - 0x118 | stack - 0xbf | stack - 0xf8
  char v32; // stack - 0x111 | stack - 0xb8 | stack - 0xf1
  undefined7 v33; // stack - 0x110 | stack - 0xb7 | stack - 0xf0
  unsigned long v34; // q0 | stack - 0x109 | stack - 0xb0 | stack - 0xe9 | w8
  unsigned long *v35; // stack - 0x70 | stack - 0xa8 | x0 | x20 | x25
  unsigned long v36; // stack - 0xa0 | x27
  unsigned long v37; // d0 | stack - 0x98 | x28
  unsigned long v38; // d1 | stack - 0x88
  unsigned long v39; // q1 | stack - 0x80
  unsigned long v40; // stack - 0x78 | w9 | x8
  unsigned long *v41; // stack - 0x70 | x0 | x20
  
  v13 = 0;
  v18 = ((unsigned long *)a0)[5];
  v3 = (long *)*(long *)((long)a0 + 0x20);
  if (((unsigned long *)a0)[3] <= 1) {
    v18 = ((unsigned long *)a0)[3];
    v3 = (long *)((long)a0 + 0x20);
  }
  v14 = v18 * 0x58;
  do {
    if (!(v14 - v13))
      return NULL;
    v4 = v13 + 0x50;
    v13 += 0x58;
  } while (((char *)v3)[v4] != '\x01');
  v16 = (unsigned long *)((long)v3 + v13);
  v15 = *(unsigned char *)&v16[-9];
  if (v15 == 2)
    return NULL;
  v10 = &v16[-0xb];
  v17 = *v10;
  v18 = v16[-10];
  v21 = *(unsigned long *)((long)v16 + -0x47);
  v22 = (undefined7)*(unsigned long *)((long)v16 + -0x3f);
  v25 = v16[-6];
  v24 = (undefined7)(v16[-7] >> 8);
  v23 = (char)v16[-7];
  if (v14 - v13) {
    v19 = (unsigned long)(v14 - v13) / 0x58;
    v11 = v10;
    do {
      if (*(unsigned char *)&v16[10] & 1) { // branch-flip
        v20 = *v16;
        v37 = v16[1];
        v40 = v16[5];
        v5 = v37;
        *(unsigned long *)v8 = (char[8])v16[2];
        v6 = *(unsigned long *)v8;
        v38 = v16[3];
        v39 = v16[4];
        v33 = v24;
        v34 = v25;
        v7 = v21;
        v32 = v23;
        v31 = v22;
        v35 = v11;
        v36 = v20;
        v12 = v20 < v17;
        if (v17 < v20)
          v12 = '\xff';
        if (v17 == v20) {
          v12 = v37 < v18;
          if (v18 < v37)
            v12 = '\xff';
          if (v18 == v37) {
            v8[0] = (char)v16[2];
            v12 = v15 - v8[0];
            if (v12) goto label_102054cdc;
            v1 = 0x10;
            if (!(v15 & 1))
              v1 = 0x14;
            v41 = v16;
            v9 = memcmp(&v7,&v8[1],v1);
            v12 = 0 < v9;
            if (v9 <= -1)
              v12 = '\xff';
          }
          if (!v12) {
            v12 = (unsigned int)v40 < (unsigned int)v34;
            if ((unsigned int)v34 < (unsigned int)v40)
              v12 = '\xff';
          }
        }
label_102054cdc:
        v2 = &v7;
        if (v12 <= '\0') {
          v2 = (unsigned long *)&v8[1];
          v18 = v5;
          v17 = v20;
          v15 = v8[0];
        }
        v26 = *v2;
        v27 = (undefined7)v2[1];
        v30 = *(unsigned long *)((long)v2 + 0x17);
        v29 = (undefined7)((unsigned long)*(unsigned long *)((long)v2 + 0xf) >> 8);
        v28 = (char)*(unsigned long *)((long)v2 + 0xf);
        if (v12 <= '\0')
          v11 = v16;
      }
      else {
        v26 = v21;
        v27 = v22;
        v29 = v24;
        v28 = v23;
        v30 = v25;
      }
      v21 = v26;
      v22 = v27;
      v24 = v29;
      v23 = v28;
      v25 = v30;
      v16 = &v16[0xb];
      v19 -= 1;
    } while (v19);
    v10 = NULL;
    if (v15 != 2)
      v10 = v11;
  }
  return v10;
}
