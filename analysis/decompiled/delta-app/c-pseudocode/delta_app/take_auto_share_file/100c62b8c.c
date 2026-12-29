// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::take_auto_share_file
// Address: 0x100c62b8c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app20take_auto_share_file(unsigned long *a0)
{
  unsigned long v1; // q0 | stack - 0x100 | stack - 0xe0 | x21 | x8
  void *v2; // stack - 0xb0 | x20
  unsigned long *v3; // stack - 0xa8 | x21
  void *v4; // stack - 0xa0 | x23
  unsigned long *v5; // stack - 0xb8 | x8
  unsigned long v6; // d0 | stack - 0x108 | stack - 0xe8 | x0 | x20
  unsigned long v7; // q0 | stack - 0x100 | stack - 0xe0 | stack - 0xf0 | x21 | x8
  unsigned long v8; // stack - 0xc8
  char v9; // stack - 0x41
  void *v10; // stack - 0xb0 | x20 | x8
  unsigned long v11; // stack - 0xe8
  void *v12; // stack - 0xb0 | stack - 0xe0 | x8
  unsigned long v13; // d0 | q0 | stack - 0x100 | stack - 0x108 | stack - 0xe0 | stack - 0xe8 | stack - 0xf0 | x0 | x20 | x21 | x8
  unsigned long v14; // q0 | stack - 0x100 | stack - 0xe0 | x21 | x8
  unsigned long v15; // stack - 0xf8 | x22
  unsigned long *v16; // stack - 0xd8 | x9
  void *v17; // stack - 0xd0
  void *v18; // stack - 0xc0
  unsigned long *v19; // stack - 0xa8 | x21 | x8
  void *v20; // stack - 0xa0 | x23
  char *v21; // stack - 0x98
  unsigned long v22; // d0 | ram 0x107397500 | stack - 0x90
  unsigned long v23; // q0 | ram 0x107397508 | stack - 0x88
  unsigned long v24; // stack - 0x80
  unsigned long v25; // stack - 0x78
  unsigned long v26; // d0 | ram 0x10780c1f0 | ram 0x10780c1f8 | stack - 0x70
  unsigned long v27; // stack - 0x68
  unsigned long *v28; // stack - 0x60 | x10
  unsigned long *v29; // stack - 0x58 | x8
  unsigned long v30; // stack - 0x50
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(&v5,0x107809754,0xf);
  v2 = v10;
  if ((unsigned long)v5 & 1) { // branch-flip
    if (v10 != (void *)0xffffffffffffffff && v10)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v10,1);
    *a0 = 0xffffffffffffffff;
  }
  else {
    v4 = v20;
    v3 = v19;
    v11 = 0x107809754;
    v12 = (void *)0xf;
    v13 = __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix8unsetenv(0x107809754,0xf);
    if (v13) {
      v6 = v13;
      v5 = &v11;
      v10 = __RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtCs82bWklYMk3w_3std3ffi6os_str5OsStrNtB6_5Debug3fmtCs8hsSsqM5tuH_9delta_app;
      v19 = &v6;
      v20 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109358a27,&v5,0x109531900); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if (v4) // branch-flip
      __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v6,v3,v4);
    else {
      v6 = 0xffffffffffffffff;
      v14 = 0x109561b60;
    }
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1);
    v1 = v14;
    v13 = v6;
    if (v6 != 0xffffffffffffffff) {
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v5,v14,v15);
      if (v5) {
        a0[2] = v15;
        *a0 = v13;
        a0[1] = v1;
        return;
      }
      v11 = 0xffffffffffffffff;
      v12 = v10;
      if (v13)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v13,1);
      if (dat_109a3e0f8) {
        v8 = 0x109551598;
        v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
        v6 = 0;
        v24 = 0x107806481;
        v25 = 9;
        v28 = &v8;
        v27 = 0x109362abd;
        v5 = NULL;
        v10 = (void *)0x107806481;
        v19 = (unsigned long *)dat_106fe7010;
        v20 = (void *)dat_106fe7018;
        v21 = "crates/delta/src/delta.rs";
        v22 = dat_107397500;
        v23 = dat_107397508;
        v26 = dat_10780c1f0;
        v29 = &v6;
        v30 = 0x10953c088;
        __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v9,&v5);
      }
      *a0 = 0xffffffffffffffff;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v12);
      return;
    }
    v7 = v14;
    v13 = v14;
    if (dat_109a3e0f8) {
      v11 = 0x109551598;
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
      v16 = &v7;
      v17 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
      v8 = 0;
      v24 = 0x107806481;
      v25 = 9;
      v28 = &v11;
      v27 = 0x109362ad5;
      v5 = NULL;
      v10 = (void *)0x107806481;
      v19 = (unsigned long *)dat_106fe7010;
      v20 = (void *)dat_106fe7018;
      v21 = "crates/delta/src/delta.rs";
      v22 = dat_107397500;
      v23 = dat_107397508;
      v26 = dat_10780c1f8;
      v29 = &v8;
      v30 = 0x10953c088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&v9,&v5);
      v13 = v7;
    }
    *a0 = 0xffffffffffffffff;
    if ((2 <= (v13 & 3) - 2) && (v13 & 3)) {
      v10 = (void *)(v13 - 1);
      v5 = (unsigned long *)CONCAT71(SUB87(v5,1),3);
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v10);
      return;
    }
  }
  return;
}
