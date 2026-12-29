// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::input_accounting::hash_bytes
// Address: 0x10356f13c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsdNV5Aq88hmr_5agent16input_accounting10hash_bytes(char (*a0)[16],void *a1,unsigned long a2)
{
  char v1 [16]; // q0 | stack - 0x100 | stack - 0xf8
  char v2 [16]; // q1 | stack - 0xe8 | stack - 0xf0
  char v3 [16]; // d0 | q0 | ram 0x107eb1388 | stack - 0x170
  unsigned long v4; // q0 | stack - 0x148
  unsigned long v5; // q0 | stack - 0x148 | stack - 0xd8
  unsigned long v6; // d0 | stack - 0x100 | stack - 0x170
  char v7 [16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  unsigned long *v8; // x1 | x20
  unsigned long v9; // stack - 0x58 | stack - 0xa0 | x21 | x8
  unsigned long v10; // x1 | x21 | x22
  char v11 [16]; // d1 | q1 | ram 0x107eb1398 | stack - 0x160
  unsigned long v12; // d0 | stack - 0x150 | stack - 0xe0 | x2 | x8
  unsigned long v13; // d1 | stack - 0x140
  unsigned long v14; // q1 | stack - 0x138
  unsigned long v15; // d0 | stack - 0x130
  unsigned long v16; // q0 | stack - 0x128
  unsigned long v17; // d1 | stack - 0x120
  unsigned long v18; // q1 | stack - 0x118
  unsigned long v19; // d2 | stack - 0x110
  char v20; // stack - 0x108 | stack - 0x98 | w22
  undefined7 v21; // stack - 0x107
  unsigned long v22; // q0 | stack - 0x168 | stack - 0xf8
  unsigned long v23; // d1 | stack - 0x160 | stack - 0xf0
  unsigned long v24; // q1 | stack - 0x158 | stack - 0xe8
  unsigned long v25; // d0 | stack - 0x150 | stack - 0xe0 | x8
  unsigned long v26; // d1 | stack - 0x140 | stack - 0xd0
  unsigned long v27; // q1 | stack - 0x138 | stack - 0xc8
  unsigned long v28; // d0 | stack - 0x130 | stack - 0xc0
  unsigned long v29; // q0 | stack - 0x128 | stack - 0xb8
  unsigned long v30; // d1 | stack - 0x120 | stack - 0xb0
  unsigned long v31; // q1 | stack - 0x118 | stack - 0xa8
  unsigned long v32; // d2 | stack - 0x110 | stack - 0x58 | stack - 0xa0 | x21
  unsigned long v33; // q2 | stack - 0x98
  char v34 [16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  char v35 [16]; // q0 | stack - 0x70 | stack - 0x80 | stack - 0x90
  unsigned long v36; // stack - 0x60
  unsigned long v37; // stack - 0x58 | stack - 0xa0 | x21
  
  v20 = 0;
  v18 = 0;
  v19 = 0;
  v16 = 0;
  v17 = 0;
  v14 = 0;
  v15 = 0;
  v4 = 0;
  v13 = 0;
  memcpy(&v3,&dat_107eb1388,0x10);
  memcpy(&v11,&dat_107eb1398,0x10);
  v12 = 0;
  if (0x40 <= a2) { // branch-flip
    v10 = a2 & 0x3f;
    v12 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v3,a1);
    memcpy(&v4,(void *)((long)a1 + (a2 & 0x7fffffffffffffc0)),v10);
  }
  else {
    memcpy(&v4,a1,a2);
    v10 = a2;
  }
  v20 = v10;
  v25 = v12;
  v5 = v4;
  v26 = v13;
  v27 = v14;
  v28 = v15;
  v29 = v16;
  v30 = v17;
  v31 = v18;
  v32 = v19;
  v6 = *(unsigned long *)v3;
  v22 = *(unsigned long *)&v3[8];
  v23 = *(unsigned long *)v11;
  v24 = *(unsigned long *)&v11[8];
  v8 = &v5;
  v10 &= 0xff;
  v9 = v12 << 9 | v10 << 3;
  v9 = (v9 & 0xff00ff00ff00ff00) >> 8 | (v9 & 0xff00ff00ff00ff) << 8;
  v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
  v9 = v9 >> 0x20 | v9 << 0x20;
  ((char *)v8)[v10] = 0x80;
  v33 = CONCAT71(v21,v20);
  if (v20 != '?') {
    bzero((void *)((long)&v5 + v10 + 1),v10 ^ 0x3f);
    if (7 < (v10 ^ 0x38)) {
      v32 = v9;
      goto label_10356f284;
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&v6,v8,1);
  *(unsigned __int128 *)v7 = ZEXT816(0);
  v36 = 0;
  v8 = (unsigned long *)v7;
  memcpy(&v34,&v7,0x10);
  memcpy(&v35,&v7,0x10);
  v37 = v9;
label_10356f284:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(&v6,v8,1);
  *(unsigned long *)&v1[8] = v22;
  *(unsigned long *)v1 = v6;
  *(unsigned long *)&v2[8] = v24;
  *(unsigned long *)v2 = v23;
  *(unsigned __int128 *)v1 = NEON_rev32(*(unsigned __int128 *)v1,1);
  *(unsigned __int128 *)v2 = NEON_rev32(*(unsigned __int128 *)v2,1);
  *a0 = *(unsigned __int128 *)v1;
  a0[1] = *(unsigned __int128 *)v2;
  return;
}
