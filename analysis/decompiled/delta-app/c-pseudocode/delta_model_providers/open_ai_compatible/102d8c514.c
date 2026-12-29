// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_model_providers::open_ai_compatible::derive_opaque_session_id
// Address: 0x102d8c514; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCshdRJxU4jLHg_21delta_model_providers18open_ai_compatible24derive_opaque_session_id(unsigned long *a0,void *a1,unsigned long a2,void *a3,unsigned long a4)
{
  unsigned int v1; // w8
  void *v2; // x21 | x25
  char v3 [16]; // q1 | stack - 0x140 | stack - 0x1c0 | stack - 0x98
  char v4 [16]; // q0 | stack - 0x130 | stack - 0x1d0
  unsigned long v5 [8]; // d0 | d1 | d2 | q0 | q1 | stack - 0x118 | stack - 0x150 | stack - 0x158 | stack - 0x160 | stack - 0x168 | stack - 0x170 | stack - 0x178 | stack - 0x180 | stack - 0x188
  char v6 [16]; // q0 | ram 0x107e5f148 | stack - 0x1b0
  char v7 [16]; // d0 | q0 | ram 0x107dc8e10 | stack - 0x118 | stack - 0x120 | stack - 0x188 | stack - 0x190 | x22 | x8
  char v8 [16]; // q1 | stack - 0x140 | stack - 0x1b0 | stack - 0x1c0
  char v9 [16]; // d0 | q0 | stack - 0x90 | stack - 0xa0 | stack - 0xa8 | stack - 0xb0 | x0
  char v10; // stack - 0xc1 | w8
  char *v11; // stack - 0xc0 | x24
  char v12; // stack - 0x61
  long v13; // stack - 0xa8 | x0
  char *v14; // x1 | x20
  unsigned long v15; // x2
  unsigned long v16; // stack - 0x78 | stack - 0xe0 | x21 | x22 | x23 | x8
  long v17; // stack - 0x120 | x22
  unsigned long v18; // x1 | x22 | x23 | x24 | x25
  char v19 [16]; // q1 | ram 0x107e5f158 | stack - 0x1a0
  unsigned long v20; // d0 | stack - 0x120 | stack - 0x190 | x2 | x8
  char v21; // stack - 0x148 | stack - 0xd8 | w22
  undefined7 v22; // stack - 0x147
  char v23 [16]; // q0 | stack - 0x130 | stack - 0x1a0 | stack - 0x1d0
  unsigned long v24; // d1 | stack - 0x110 | stack - 0x180
  unsigned long v25; // q1 | stack - 0x108 | stack - 0x178
  unsigned long v26; // d0 | stack - 0x100 | stack - 0x170
  unsigned long v27; // q0 | stack - 0x168 | stack - 0xf8
  unsigned long v28; // d1 | stack - 0x160 | stack - 0xf0
  unsigned long v29; // q1 | stack - 0x158 | stack - 0xe8
  unsigned long v30; // d2 | stack - 0x150 | stack - 0x78 | stack - 0xe0 | x21
  unsigned long v31; // q2 | stack - 0xd8
  void *v32; // stack - 0xb8
  char v33 [16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0 | x8
  char v34 [16]; // q0 | stack - 0x90 | stack - 0xa0 | stack - 0xb0
  unsigned long v35; // stack - 0x80
  unsigned long v36; // stack - 0x78 | stack - 0xe0 | x21
  
  v21 = 0;
  v5[6] = 0;
  v5[7] = 0;
  v5[4] = 0;
  v5[5] = 0;
  v5[2] = 0;
  v5[3] = 0;
  v5[0] = 0;
  v5[1] = 0;
  memcpy(&v6,&dat_107e5f148,0x10);
  memcpy(&v19,&dat_107e5f158,0x10);
  v20 = 0;
  if (0x40 <= a2) { // branch-flip
    v18 = a2 & 0x3f;
    v20 = a2 >> 6;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a1);
    memcpy(v5,(void *)((long)a1 + (a2 & 0x7fffffffffffffc0)),v18);
    v21 = (char)v18;
    if (v18 == 0x3f) goto label_102d8c634;
label_102d8c5a0:
    ((char *)v5)[v18] = 0;
    v1 = (int)v18 + 1;
    v21 = (char)v1;
    v18 = v1 & 0xffUL;
    v15 = 0x40 - v18;
    v16 = a4 - v15;
    if (v15 <= a4) {
      v2 = &((char *)a3)[v15];
      memcpy((void *)((long)v5 + v18),a3,v15);
      v20 += 1;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
      a3 = v2;
      a4 = v16;
      goto label_102d8c67c;
    }
label_102d8c664:
    memcpy((void *)((long)v5 + v18),a3,a4);
    v18 += a4;
  }
  else {
    memcpy(v5,a1,a2);
    v21 = (char)a2;
    v18 = a2;
    if (a2 != 0x3f) goto label_102d8c5a0;
label_102d8c634:
    v5[7] &= 0xffffffffffffff;
    v20 += 1;
    __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,v5,1);
    v21 = 0;
    if (a4 <= 0x3f) {
      v18 = 0;
      goto label_102d8c664;
    }
label_102d8c67c:
    v18 = a4 & 0x3f;
    if (a4 >> 6) {
      v20 += a4 >> 6;
      __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v6,a3);
    }
    memcpy(v5,(void *)((long)a3 + (a4 & 0x7fffffffffffffc0)),v18);
  }
  v21 = v18;
  *(unsigned long *)&v7[8] = v5[0];
  *(unsigned long *)v7 = v20;
  v24 = v5[1];
  v25 = v5[2];
  v26 = v5[3];
  v27 = v5[4];
  v28 = v5[5];
  v29 = v5[6];
  v30 = v5[7];
  memcpy(&v8,&v6,0x10);
  memcpy(&v23,&v19,0x10);
  v14 = &v7[8];
  v18 &= 0xff;
  v16 = v20 << 9 | v18 << 3;
  v16 = (v16 & 0xff00ff00ff00ff00) >> 8 | (v16 & 0xff00ff00ff00ff) << 8;
  v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
  v16 = v16 >> 0x20 | v16 << 0x20;
  v14[v18] = 0x80;
  v31 = CONCAT71(v22,v21);
  if (v21 != '?') {
    bzero(&v7[v18 + 9],v18 ^ 0x3f);
    if (7 < (v18 ^ 0x38)) {
      v30 = v16;
      goto label_102d8c758;
    }
  }
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  *(unsigned __int128 *)v9 = ZEXT816(0);
  v35 = 0;
  v14 = v9;
  memcpy(&v33,&v9,0x10);
  memcpy(&v34,&v9,0x10);
  v36 = v16;
label_102d8c758:
  __RNvNtCshyX9XVAqnoo_4sha26sha25611compress256(v8,v14,1);
  memcpy(&v4,&v23,0x10);
  memcpy(&v3,&v8,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,1);
  if (v13) {
    v17 = 0;
    *(unsigned __int128 *)v23 = NEON_rev32(v4,1);
    *(unsigned __int128 *)v8 = NEON_rev32(*(unsigned __int128 *)v3,1);
    *(unsigned long *)&v9[8] = v13;
    *(unsigned long *)v9 = 0x40;
    *(unsigned long *)&v3[8] = 0;
    *(unsigned long *)v3 = *(unsigned long *)&v33[8];
    *(unsigned __int128 *)v33 = *(unsigned __int128 *)v3 << 0x40;
    memcpy(&v7,&dat_107dc8e10,0x10);
    while( true ) {
      v10 = v8[v17];
      v17 += 1;
      *(unsigned long *)v7 = v17;
      v32 = __RNvXse_NtNtCs8Mbv00yxnRz_4core3fmt3numhNtB7_8LowerHex3fmt;
      v11 = &v10;
      if (__RNvNtCs8Mbv00yxnRz_4core3fmt5write(v9,0x109670ec8,0x107dbc870,&v11)) break;
      if (v17 == 0x20) {
        *a0 = *(unsigned long *)v9;
        a0[1] = *(unsigned long *)&v9[8];
        a0[2] = *(unsigned long *)v33;
        return;
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("writing to a String cannot failmodelsmodel discovery response did not contain a model listcontext_windowmax_output_tokenscapabilitiesdefault_levelsupported_reasoning_levelsdefault_reasoning_level/thinking/default",0x1f,&v12,0x109670ca0,0x109670ef8);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x40); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
