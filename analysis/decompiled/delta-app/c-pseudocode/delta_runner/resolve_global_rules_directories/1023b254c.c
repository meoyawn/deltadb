// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::resolve_global_rules_directories
// Address: 0x1023b254c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs9gzNNEMJy83_12delta_runner32resolve_global_rules_directories(long *a0,long a1,long a2) // return-dupe x3
{
  long v1; // stack - 0x78 | x25
  long v2; // stack - 0xa0 | x22 | x26
  long v3; // stack - 0xb8 | x25 | x8
  long v4; // stack - 0x88 | stack - 0xa0 | stack - 0xb0 | x19 | x20 | x22 | x24
  long v5 [2]; // stack - 0x70 | x8
  long v6; // stack - 0x88 | stack - 0x90 | x20 | x24
  long v7; // stack - 0x80 | x21
  long v8; // stack - 0x80 | stack - 0x98 | x1 | x21 | x23
  long v9; // stack - 0x78 | x22 | x25
  long v10; // stack - 0xa0 | x26
  long v11; // stack - 0xb0 | x19 | x26
  unsigned long v12; // stack - 0xa8 | x1
  long v13; // stack - 0x98 | x21 | x27
  long v14; // stack - 0x90 | x1 | x20
  long v15; // stack - 0x80 | stack - 0x98 | x21 | x23
  long v16; // stack - 0x78 | stack - 0x90 | x20 | x22 | x25
  
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&v2,0x1078019e0,0x10);
  if (v2 != -1) { // branch-flip
    v4 = v2;
    v15 = v13;
    v16 = v14;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v3,v13,v14);
    if (v3) {
      *a0 = v2;
      a0[1] = v13;
      a0[2] = v14;
      a0[3] = -1;
      return;
    }
    __RNvXs1_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecbENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&v4);
    v4 = v11;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("DELTA_CONFIG_DIR should be absolute",0x23,&v4,0x109621890,0x109621840);
    v6 = v14;
    v8 = v13;
label_1023b2770:
    if (v6)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
label_1023b278c:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("the home directory should be absolute",0x25,&v4,0x109621890,0x1096217e0);
    v8 = a2;
  }
  else {
    __RNvCs1aoB3gXmycE_4dirs8home_dir(&v3);
    __RNvCs1aoB3gXmycE_4dirs10config_dir(&v2);
    if (v3 != -1) {
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v4,v11,v12,".config/deltathe home directory should be absolute",0xd);
      v9 = v16;
      v8 = v15;
      v6 = v4;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(v5,v15,v16);
      if (!v5[0]) goto label_1023b2770;
      if (v6 != -1) {
        if (v3)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v3,1);
        v7 = v8;
        v10 = v2;
        if (v2 == -1) goto label_1023b2708;
        goto label_1023b2664;
      }
      goto label_1023b278c;
    }
    v6 = -1;
    v9 = -1;
    v10 = v2;
    if (v2 == -1) {
      *a0 = -1;
      return;
    }
label_1023b2664:
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v4,v13,v14,a1,a2);
    v1 = v16;
    v8 = v15;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(v5,v15,v16);
    a1 = v4;
    if (v5[0]) {
      if (v4 != -1) {
        if (v10)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v10,1);
        if (v6 != -1) {
          if (__RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v8,v1,v7,v9)) {
            if (v4)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v4,1);
            v4 = -1;
          }
          *a0 = v6;
          a0[1] = v7;
          a0[2] = v9;
          a0[3] = v4;
          a0[4] = v8;
          a0[5] = v1;
          return;
        }
        v6 = v4;
        v9 = v1;
label_1023b2708:
        *a0 = v6;
        a0[1] = v8;
        a0[2] = v9;
        a0[3] = -1;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("the platform configuration directory should be absolute.config/deltathe home directory should be absolute",0x37,&v4,0x109621890,0x1096217c8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  if (a1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,a1,1);
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("the platform configuration directory should be absolute.config/deltathe home directory should be absolute",0x37,&v4,0x109621890,0x1096217c8);
}
