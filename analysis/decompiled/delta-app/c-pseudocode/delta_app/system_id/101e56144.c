// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::system_id::load_or_create
// Address: 0x101e56144; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsf6Ugp14WWaS_9delta_app9system_id14load_or_create(struct_39 *a0) // return-dupe
{
  unsigned long v1; // stack - 0xd0 | stack - 0xf0 | x20 | x23 | x24
  unsigned long v2; // stack - 0xe0 | x23
  unsigned long *v3; // stack - 0xd8 | x22
  long v4; // stack - 0x120 | x1
  unsigned long *v5; // stack - 0xd8 | x1 | x22 | x8
  unsigned long v6; // stack - 0xe8 | x22 | x8
  unsigned long *v7; // stack - 0x100 | x9
  unsigned long v8; // stack - 0xf0 | x24
  unsigned long v9; // stack - 0x108 | x0
  char v10; // stack - 0x61
  unsigned long v11; // stack - 0xd0 | x20 | x23 | x8
  unsigned long v12; // stack - 0x108 | x0
  void *v13; // x0 | x26
  long v14; // stack - 0xe8 | x1 | x22 | x24
  void *v15; // stack - 0x110 | x0 | x21
  unsigned long v16; // x25
  unsigned __int128 v17; // x1:x0
  unsigned long v18; // stack - 0x118 | x20
  void *v19; // stack - 0x110 | x21
  void *v20; // stack - 0xf8
  unsigned long v21; // stack - 0xe0 | x23
  unsigned long v22; // d0 | ram 0x107bba660 | stack - 0xc8 | x1
  unsigned long v23; // q0 | ram 0x107bba668 | stack - 0xc0
  char *v24; // stack - 0xb8
  unsigned long v25; // d0 | ram 0x107397610 | stack - 0xb0
  unsigned long v26; // q0 | ram 0x107397618 | stack - 0xa8
  unsigned long v27; // stack - 0xa0
  unsigned long v28; // stack - 0x98
  unsigned long v29; // d0 | ram 0x107ddde28 | stack - 0x90
  unsigned long v30; // stack - 0x88
  unsigned long **v31; // stack - 0x80 | x10
  unsigned long *v32; // stack - 0x78 | x8
  unsigned long v33; // stack - 0x70
  
  __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&v5);
  v1 = v11;
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v4,v11,v22,0x107ddfebf,9);
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v5,1);
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&v5,v18,v19);
  v3 = v5;
  v15 = v19;
  if (v5 != (unsigned long *)0xffffffffffffffff) { // branch-flip
    v1 = v11;
    v17 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(v11,v22);
    v14 = SUB168(v17,8);
    v15 = SUB168(v17,0);
    if (v14) {
      if (0 <= v14) { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = 1;
        v13 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1);
        if (v13) {
          memcpy(v13,v15,v14);
          a0->field_0x0 = v14;
          a0->field_0x8 = (unsigned long)v13;
          a0->field_0x10 = v14;
          a0->field_0x18 = 0;
          if (v3)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v3,1);
          goto label_101e56370;
        }
      }
      else {
        v16 = 0;
        v15 = v19;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v16,v14);
      goto label_101e561e8;
    }
    v15 = v19;
    if (v3)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v3,1);
  }
  else {
label_101e561e8:
    if (2 <= (v11 & 3) - 2 && v11 & 3) {
      v6 = v11 - 1;
      v8 = CONCAT71(SUB87(v8,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6);
    }
  }
  __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&v7);
  v8 = 0;
  v6 = 1;
  v22 = 0x60000020;
  v5 = &v8;
  v21 = 0;
  v11 = 0x1095f9b70;
  if (__RNvXs_NtCsghpBqRFaYSg_4uuid3fmtNtB6_4UuidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v7,&v5))
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107de0073,0x37,&v10,0x1095f9300,0x1095f9ba0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v2 = v21;
  v14 = v6;
  v1 = v8;
  v12 = __RNvNvNtCs82bWklYMk3w_3std2fs5write5inner(v18,v15,v6,v21);
  if (v12) {
    v9 = v12;
    if (dat_109a3e0f8) {
      v7 = &v9;
      v20 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      v8 = 0;
      v27 = 0x107ddfec8;
      v28 = 0x14;
      v31 = &v7;
      v30 = 0x10938a83d;
      v5 = NULL;
      v11 = 0x107ddfec8;
      v22 = dat_107bba660;
      v23 = dat_107bba668;
      v24 = "crates/delta_app/src/system_id.rs";
      v25 = dat_107397610;
      v26 = dat_107397618;
      v29 = dat_107ddde28;
      v32 = &v8;
      v33 = 0x1095f6280;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v10,&v5);
      v12 = v9;
    }
    if ((2 <= (v12 & 3) - 2) && (v12 & 3)) {
      v11 = v12 - 1;
      v5 = (unsigned long *)CONCAT71(SUB87(v5,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v11);
    }
  }
  a0->field_0x0 = v1;
  a0->field_0x8 = v14;
  a0->field_0x10 = v2;
  a0->field_0x18 = 1;
label_101e56370:
  if (!v4)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v4,1);
  return;
}
