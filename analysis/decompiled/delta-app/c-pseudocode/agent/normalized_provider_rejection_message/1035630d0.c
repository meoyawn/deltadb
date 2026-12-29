// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::normalized_provider_rejection_message
// Address: 0x1035630d0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdNV5Aq88hmr_5agent37normalized_provider_rejection_message(unsigned long *a0,unsigned long a1,unsigned long a2)
{
  char v1 [16]; // stack - 0x100
  long v2; // stack - 0xb8 | x8
  unsigned long v3; // stack - 0x50 | stack - 0x70 | x1 | x20
  unsigned long v4 [4]; // stack - 0x48 | stack - 0x50 | stack - 0x68 | stack - 0x70 | x1 | x2 | x20 | x21 | x8
  long v5; // x0
  long *v6; // x0
  void *v7; // x0 | x21
  unsigned long v8; // x9
  void *v9; // x22
  unsigned long v10; // x23
  char v11 [16]; // q0 | stack - 0xa8 | stack - 0xf0
  unsigned long v12; // d0 | stack - 0x98 | stack - 0xe0
  unsigned long v13; // q0 | stack - 0x90 | stack - 0xd8
  unsigned long v14; // d1 | stack - 0x88 | stack - 0xd0
  unsigned long v15; // q1 | stack - 0x80 | stack - 0xc8
  unsigned long v16; // stack - 0x78 | stack - 0xc0 | x8
  long *v17; // stack - 0xb0 | x0 | x22
  char v18 [16]; // q0 | stack - 0xa8
  unsigned long v19; // d0 | stack - 0x98
  unsigned long v20; // q0 | stack - 0x90
  unsigned long v21; // d1 | stack - 0x88
  unsigned long v22; // q1 | stack - 0x80
  unsigned long v23; // stack - 0x78 | x8
  unsigned long v24; // stack - 0x48 | stack - 0x68 | x2 | x21
  
  v4[1] = 0;
  v4[2] = 0;
  v3 = a1;
  v4[0] = a2;
  v4[3] = a1;
  v24 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtB4_5value5ValueECsdNV5Aq88hmr_5agent(&v2,&v3);
  if (v2 != -1) {
    v12 = v19;
    v13 = v20;
    v14 = v21;
    v15 = v22;
    v16 = v23;
    memcpy(&v11,&v18,0x10);
    v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1);
    if (((((!v5) || (v6 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v5), !v6)) && (v6 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f17,7,v1), !v6)) || (*v6 != -0x7ffffffffffffffd)) && ((((v5 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0bfd,5,v1), !v5 || (v6 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v5), !v6)) && (v6 = (long *)__RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(0x107eb0f1e,6,v1), !v6)) || (*v6 != -0x7ffffffffffffffd)))) {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
      goto label_1035632bc;
    }
    a1 = v6[3];
    if (0 <= (long)a1) { // branch-flip
      if (!a1) {
        v7 = (void *)0x1;
label_1035632e4:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsdNV5Aq88hmr_5agent(v1);
        *a0 = a1;
        a0[1] = (unsigned long)v7;
        a0[2] = a1;
        return;
      }
      v9 = (void *)v6[2];
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v10 = 1;
      v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a1,1);
      if (v7) {
        memcpy(v7,v9,a1);
        goto label_1035632e4;
      }
    }
    else {
      v10 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a1);
  }
  if (*v17 != 1) { // branch-flip
    if ((!*v17) && (v17[2]))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17[1],v17[2],1);
  }
  else {
    v8 = v17[1] & 3;
    if (2 <= v8 - 2 && v8) {
      v4[0] = v17[1] - 1;
      v3 = CONCAT71(SUB87(v3,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v4);
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x28,8);
label_1035632bc:
  a0[1] = a1;
  a0[2] = a2;
  *a0 = 0xffffffffffffffff;
  return;
}
