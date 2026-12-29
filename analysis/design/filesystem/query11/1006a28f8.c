// Generated c pseudocode; not original source.
// Address: 0x1006a28f8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long * __RNvMsj_NtCs3D23YHuNlAj_7deltadb15file_tree_stateINtB5_13FileTreeEntryNtNtB7_5delta7DeltaIdE11owner_entryCs8hsSsqM5tuH_9delta_app(void *a0) // early-return
{
  long v1; // x8
  unsigned long v2; // x2
  unsigned long *v3; // x24 | x8
  long *v4; // x0
  unsigned long v5; // d0 | stack - 0x98 | x28
  char v6 [8]; // stack - 0x90
  unsigned long v7; // d0 | stack - 0x100 | stack - 0x120 | stack - 0xc7
  char v8 [8]; // stack - 0x90 | w8 | w9
  int v9; // w0 | w8
  unsigned long *v10; // stack - 0x70 | x0 | x20 | x25
  unsigned long *v11; // stack - 0x70 | x0 | x20 | x25
  char v12; // w8
  long v13; // x8
  unsigned long v14; // x10
  unsigned char v15; // stack - 0x90 | w19 | w8 | w9
  unsigned long *v16; // stack - 0x70 | x20
  unsigned long v17; // d0 | stack - 0x98 | x21 | x28
  unsigned long v18; // x22 | x27
  unsigned long v19; // x10 | x11 | x26
  unsigned long v20; // x27
  unsigned long v21; // d0 | stack - 0x111
  unsigned long v22; // d0 | stack - 0x100 | stack - 0x120
  undefined7 v23; // stack - 0x118 | stack - 0xf8
  char v24; // stack - 0x111 | stack - 0xf1
  undefined7 v25; // stack - 0x110 | stack - 0xf0
  unsigned long v26; // q0 | stack - 0x109 | stack - 0xe9
  unsigned long v27; // d0 | stack - 0x100 | stack - 0x120
  undefined7 v28; // stack - 0x118 | stack - 0xf8
  char v29; // stack - 0x111 | stack - 0xf1
  undefined7 v30; // stack - 0x110 | stack - 0xf0
  unsigned long v31; // q0 | stack - 0x109 | stack - 0xe9
  undefined7 v32; // stack - 0x118 | stack - 0xbf | stack - 0xf8
  char v33; // stack - 0x111 | stack - 0xb8 | stack - 0xf1
  undefined7 v34; // stack - 0x110 | stack - 0xb7 | stack - 0xf0
  unsigned long v35; // q0 | stack - 0x109 | stack - 0xb0 | stack - 0xe9 | w8
  unsigned long *v36; // stack - 0x70 | stack - 0xa8 | x0 | x20 | x25
  unsigned long v37; // stack - 0xa0 | x27
  unsigned long v38; // d0 | stack - 0x98 | x28
  unsigned long v39; // d1 | stack - 0x88
  unsigned long v40; // q1 | stack - 0x80
  unsigned long v41; // stack - 0x78 | w9 | x8
  unsigned long *v42; // stack - 0x70 | x20
  
  v19 = ((unsigned long *)a0)[5];
  v4 = (long *)*(long *)((long)a0 + 0x20);
  if (((unsigned long *)a0)[3] <= 1) {
    v19 = ((unsigned long *)a0)[3];
    v4 = (long *)((long)a0 + 0x20);
  }
  v14 = v19 * 0x58;
  v1 = 0;
  do {
    v13 = v1;
    if (!(v14 - v13))
      return NULL;
    v1 = v13 + 0x58;
  } while (((char *)v4)[v13 + 0x50] != '\x01');
  v16 = (unsigned long *)((long)v4 + v1);
  v15 = *(unsigned char *)&v16[-9];
  if (v15 == 2)
    return NULL;
  v10 = &v16[-0xb];
  if (v14 - v1) {
    v17 = v16[-10];
    v18 = *v10;
    v22 = *(unsigned long *)((long)v4 + v13 + 0x11);
    v23 = (undefined7)*(unsigned long *)((long)v4 + v13 + 0x19);
    v21 = *(unsigned long *)((long)v4 + v13 + 0x20);
    v26 = *(unsigned long *)((long)v4 + v13 + 0x28);
    v25 = (undefined7)((unsigned long)v21 >> 8);
    v24 = (char)v21;
    v19 = (unsigned long)(v14 - v1) / 0x58;
    v11 = v10;
    do {
      if (*(unsigned char *)&v16[10] & 1) { // branch-flip
        v20 = *v16;
        v38 = v16[1];
        v41 = v16[5];
        v5 = v38;
        *(unsigned long *)v8 = (char[8])v16[2];
        v6 = *(unsigned long *)v8;
        v39 = v16[3];
        v40 = v16[4];
        v34 = v25;
        v35 = v26;
        v7 = v22;
        v33 = v24;
        v32 = v23;
        v36 = v11;
        v37 = v20;
        v12 = v20 < v18;
        if (v18 < v20)
          v12 = '\xff';
        if (v18 == v20) {
          v12 = v38 < v17;
          if (v17 < v38)
            v12 = '\xff';
          if (v17 == v38) {
            v8[0] = (char)v16[2];
            v12 = v15 - v8[0];
            if (v12) goto label_1006a2a24;
            v2 = 0x10;
            if (!(v15 & 1))
              v2 = 0x14;
            v42 = v16;
            v9 = memcmp(&v7,&v8[1],v2);
            v12 = 0 < v9;
            if (v9 <= -1)
              v12 = '\xff';
          }
          if (!v12) {
            v12 = (unsigned int)v41 < (unsigned int)v35;
            if ((unsigned int)v35 < (unsigned int)v41)
              v12 = '\xff';
          }
        }
label_1006a2a24:
        v3 = &v7;
        if (v12 <= '\0') {
          v3 = (unsigned long *)&v8[1];
          v17 = v5;
          v18 = v20;
          v15 = v8[0];
        }
        v27 = *v3;
        v28 = (undefined7)v3[1];
        v31 = *(unsigned long *)((long)v3 + 0x17);
        v30 = (undefined7)((unsigned long)*(unsigned long *)((long)v3 + 0xf) >> 8);
        v29 = (char)*(unsigned long *)((long)v3 + 0xf);
        if (v12 <= '\0')
          v11 = v16;
      }
      else {
        v27 = v22;
        v28 = v23;
        v30 = v25;
        v29 = v24;
        v31 = v26;
      }
      v22 = v27;
      v23 = v28;
      v25 = v30;
      v24 = v29;
      v26 = v31;
      v16 = &v16[0xb];
      v19 -= 1;
    } while (v19);
    v10 = NULL;
    if (v15 != 2)
      v10 = v11;
  }
  return v10;
}
