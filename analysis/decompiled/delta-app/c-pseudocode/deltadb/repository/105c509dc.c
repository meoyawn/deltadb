// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::repository::dag::MaterializedMetadata>::merge
// Address: 0x105c509dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMsc_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB5_20MaterializedMetadata5merge(long *a0,void *a1) // return-dupe x3
{
  char v1; // w8
  unsigned char v2; // w8
  unsigned int v3; // w9
  unsigned long v4; // x0 | x22
  unsigned long v5; // d0 | stack - 0x80 | x10
  long v6; // d0 | stack - 0x50 | x22
  undefined7 v7; // stack - 0x47
  long v8; // d1 | x1
  unsigned long v9; // x2 | x9
  long v10; // q0 | stack - 0x50 | x22
  long v11; // q1
  unsigned long v12; // q0 | stack - 0x78 | w9
  unsigned long v13; // d1 | stack - 0x70
  unsigned long v14; // q1 | stack - 0x68
  long v15; // d0 | stack - 0x60
  long v16; // q0 | stack - 0x58
  char v17; // stack - 0x48
  char v18; // stack - 0x40
  undefined7 v19; // stack - 0x3f
  char v20; // stack - 0x38
  undefined7 v21; // stack - 0x37
  
  if (((char *)a1)[0x38] == '\x02') goto label_105c50a04;
  v5 = ((unsigned long *)a1)[6];
  v12 = ((unsigned long *)a1)[7];
  v13 = ((unsigned long *)a1)[8];
  v14 = ((unsigned long *)a1)[9];
  v9 = a0[6];
  v2 = *(unsigned char *)&a0[7];
  if (v2 != 2) {
    v18 = (char)((unsigned long)*(unsigned long *)((long)a0 + 0x39) >> 0x38);
    v7 = (undefined7)*(unsigned long *)((long)a0 + 0x39);
    v19 = (undefined7)*(unsigned long *)((long)a0 + 0x41);
    v21 = (undefined7)((unsigned long)a0[9] >> 8);
    v20 = (char)a0[9];
    if (v9 != v5) { // branch-flip
      if (v5 <= v9) goto label_105c50a04;
    }
    else {
      v3 = (unsigned int)v2 - (unsigned int)(unsigned char)v12;
      if (v3 & 0xff) { // branch-flip
        if (!(v3 >> 7 & 1)) {
label_105c50a04:
          v4 = 0;
          v1 = ((char *)a1)[0x58];
          goto label_105c50a88;
        }
      }
      else {
        v9 = 0x10;
        if (!(v2 & 1))
          v9 = 0x14;
        v2 = 0;
        if (memcmp(&v7,(void *)((unsigned long)&v5 | 9),v9) <= -1)
          v2 = 0xff;
        if (!(bool)(v2 & 1)) goto label_105c50a04;
      }
    }
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,a1);
  if (*a0)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[1],*a0,1);
  *a0 = v6;
  a0[1] = CONCAT71(v7,v17);
  a0[2] = CONCAT71(v19,v18);
  v10 = ((long *)a1)[7];
  v8 = ((long *)a1)[8];
  v11 = ((long *)a1)[9];
  a0[6] = ((unsigned long *)a1)[6];
  a0[7] = v10;
  a0[8] = v8;
  a0[9] = v11;
  v4 = 1;
  v1 = ((char *)a1)[0x58];
label_105c50a88:
  if (v1 == '\x02')
    return v4;
  v5 = ((unsigned long *)a1)[10];
  v12 = ((unsigned long *)a1)[0xb];
  v13 = ((unsigned long *)a1)[0xc];
  v14 = ((unsigned long *)a1)[0xd];
  v9 = a0[10];
  v2 = *(unsigned char *)&a0[0xb];
  if (v2 != 2) {
    v18 = (char)((unsigned long)*(unsigned long *)((long)a0 + 0x59) >> 0x38);
    v7 = (undefined7)*(unsigned long *)((long)a0 + 0x59);
    v19 = (undefined7)*(unsigned long *)((long)a0 + 0x61);
    v21 = (undefined7)((unsigned long)a0[0xd] >> 8);
    v20 = (char)a0[0xd];
    if (v9 != v5) { // branch-flip
      if (v5 <= v9)
        return v4;
    }
    else {
      v3 = (unsigned int)v2 - (unsigned int)(unsigned char)v12;
      if (v3 & 0xff) { // branch-flip
        if (!(v3 >> 7 & 1))
          return v4;
      }
      else {
        v9 = 0x10;
        if (!(v2 & 1))
          v9 = 0x14;
        v2 = 0;
        if (memcmp(&v7,(void *)((unsigned long)&v5 | 9),v9) <= -1)
          v2 = 0xff;
        if (!(bool)(v2 & 1))
          return v4;
      }
    }
  }
  if (*(long *)((long)a1 + 0x18) != -1) { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v6,(long *)((long)a1 + 0x18));
    v15 = CONCAT71(v7,v17);
    v16 = CONCAT71(v19,v18);
    v8 = a0[3];
    v10 = v6;
  }
  else {
    v8 = a0[3];
    v10 = -1;
  }
  if ((v8 != -1) && (v8))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[4],v8,1);
  a0[3] = v10;
  a0[4] = v15;
  a0[5] = v16;
  v10 = ((long *)a1)[0xb];
  v8 = ((long *)a1)[0xc];
  v11 = ((long *)a1)[0xd];
  a0[10] = ((unsigned long *)a1)[10];
  a0[0xb] = v10;
  a0[0xc] = v8;
  a0[0xd] = v11;
  return 1;
}
