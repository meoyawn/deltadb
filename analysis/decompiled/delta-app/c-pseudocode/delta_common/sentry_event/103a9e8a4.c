// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::sentry_event::background_error_event
// Address: 0x103a9e8a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event22background_error_event(unsigned long *a0,void *a1,unsigned long a2)
{
  char v1; // w8 | w9
  unsigned long *v2; // x28 | x8
  unsigned long v3; // x2 | x8
  unsigned short v4; // tmp
  long v5; // x22 | x8
  unsigned long v6; // d1 | stack - 0x138
  long v7; // d1 | stack - 0x108 | x8
  int v8; // w0
  void *v9; // x0 | x21
  unsigned long *v10; // x21 | x28 | x8
  unsigned long *v11; // x24 | x8
  unsigned long *v12; // x21 | x8
  void *v13; // x22
  unsigned long v14; // x23
  unsigned long *v15; // x24
  unsigned long v16; // x20 | x25 | x26
  long v17; // x27
  long v18; // stack - 0x140 | x8 | x9
  unsigned long v19; // q1 | stack - 0x130
  unsigned long v20; // d0 | stack - 0x128
  unsigned long v21; // q0 | stack - 0x120
  unsigned long v22; // d0 | stack - 0x118
  unsigned long v23; // q0 | stack - 0x110
  long v24; // q1 | stack - 0x100 | x8
  long v25; // d1 | stack - 0xf8 | x22 | x8
  unsigned long v26; // q1 | stack - 0xf0
  unsigned long v27; // d0 | stack - 0xe8
  unsigned long v28; // q0 | stack - 0xe0
  unsigned long v29; // d0 | stack - 0xd8
  unsigned long v30; // q0 | stack - 0xd0
  unsigned long v31; // d1 | stack - 0xc8
  unsigned long v32; // q1 | stack - 0xc0
  unsigned long v33; // d1 | stack - 0xb8
  unsigned long v34; // q1 | stack - 0xb0
  unsigned long v35; // d0 | stack - 0xa8
  unsigned long v36; // q0 | stack - 0xa0
  unsigned long v37; // d0 | stack - 0x98
  unsigned long v38; // q0 | stack - 0x90
  unsigned long v39; // d1 | stack - 0x88
  unsigned long v40; // q1 | stack - 0x80
  unsigned long v41; // d0 | stack - 0x78
  unsigned long v42; // q0 | stack - 0x70
  
  __RNvNtCs5yj3heXl1W2_12delta_common12sentry_event11error_event(&v6,a1,a2,0x10829b550,0x10,"delta-background-errorapi_endpointuser_visible_errordelta-user-visible-erroranthropicopenaiOpenCode GoThis OpenCode account does not have a Go subscription.",0x16);
  v12 = *(unsigned long **)(((long *)a1)[0x21] + 0x10);
  if (v12) {
    v18 = *(long *)(((long *)a1)[0x21] + 0x18);
    while( true ) {
      v4 = ((unsigned short *)v12)[0x1e9];
      v17 = (unsigned long)v4 << 4;
      v16 = 0xffffffffffffffff;
      v10 = v12;
      v11 = &v12[0x11];
      do {
        v15 = v11;
        if (!v17) {
          v16 = v4;
          goto label_103a9e984;
        }
        v2 = &v10[2];
        v3 = v10[1];
        v5 = 0xc - v3;
        if (0xd <= v3 || !v5)
          v3 = 0xc;
        v8 = memcmp("api_endpointuser_visible_errordelta-user-visible-erroranthropicopenaiOpenCode GoThis OpenCode account does not have a Go subscription.",(void *)*v10,v3);
        if (v8)
          v5 = v8;
        v1 = 0 < v5;
        if (v5 <= -1)
          v1 = '\xff';
        v16 += 1;
        v17 -= 0x10;
        v10 = v2;
        v11 = &v15[9];
      } while (v1 == '\x01');
      if (!v1) break;
label_103a9e984:
      if (!v18) goto label_103a9ea30;
      v12 = (unsigned long *)v12[v16 + 0x7b];
      v18 -= 1;
    }
    if (v15[6] == 0x8000000000000003) {
      v16 = v15[9];
      if (0 <= (long)v16) goto label_103a9e9c8;
      v14 = 0;
      goto label_103a9e9bc;
    }
  }
  goto label_103a9ea30;
  while( true ) {
    v13 = (void *)v15[8];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = 1;
    v9 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1);
    if (v9) break;
label_103a9e9bc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,v16);
label_103a9e9c8:
    if (!v16) {
      v9 = (void *)0x1;
      if (v25 != v7) goto label_103a9ea14;
      goto label_103a9ea08;
    }
  }
  memcpy(v9,v13,v16);
  if (v25 == v7) {
label_103a9ea08:
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&v7);
  }
label_103a9ea14:
  v11 = (unsigned long *)(v24 + v25 * 0x18);
  *v11 = v16;
  v11[1] = (unsigned long)v9;
  v11[2] = v16;
  v25 += 1;
label_103a9ea30:
  a0[0x14] = v37;
  a0[0x15] = v38;
  a0[0x16] = v39;
  a0[0x17] = v40;
  a0[0x18] = v41;
  a0[0x19] = v42;
  a0[0xc] = v29;
  a0[0xd] = v30;
  a0[0xe] = v31;
  a0[0xf] = v32;
  a0[0x10] = v33;
  a0[0x11] = v34;
  a0[0x12] = v35;
  a0[0x13] = v36;
  a0[4] = v22;
  a0[5] = v23;
  a0[6] = v7;
  a0[7] = v24;
  a0[8] = v25;
  a0[9] = v26;
  a0[10] = v27;
  a0[0xb] = v28;
  *a0 = v6;
  a0[1] = v19;
  a0[2] = v20;
  a0[3] = v21;
  return;
}
