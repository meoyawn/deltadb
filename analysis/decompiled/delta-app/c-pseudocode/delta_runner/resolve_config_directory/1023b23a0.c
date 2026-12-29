// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::resolve_config_directory
// Address: 0x1023b23a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs9gzNNEMJy83_12delta_runner24resolve_config_directory(long *a0,unsigned long a1,unsigned long a2)
{
  long v1; // stack - 0x78 | stack - 0x80 | x20 | x22
  long v2; // stack - 0x50 | x8
  long v3; // stack - 0x48 | stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | stack - 0x80 | x19 | x21 | x22 | x8
  long v4; // stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x21 | x23
  long v5; // stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x21 | x22
  long v6; // stack - 0x78 | x20 | x21
  long v7; // stack - 0x70 | x21 | x22
  long v8; // stack - 0x60 | stack - 0x78 | x19 | x20 | x23
  long v9; // stack - 0x58 | stack - 0x70 | x1 | x21
  long v10; // stack - 0x48 | x19
  
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&v1,0x1078019e0,0x10);
  if (v1 != -1) { // branch-flip
    v3 = v1;
    v8 = v6;
    v9 = v7;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v2,v6,v7);
    if (v2) {
      *a0 = v1;
      a0[1] = v6;
      a0[2] = v7;
      return;
    }
    __RNvXs1_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecbENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&v3);
    v3 = v10;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("DELTA_CONFIG_DIR should be absolute",0x23,&v3,0x109621890,0x109621810);
    v1 = v6;
    v5 = v7;
  }
  else {
    __RNvCs1aoB3gXmycE_4dirs10config_dir(&v3);
    v5 = v3;
    if (v3 == -1) {
      *a0 = -1;
      return;
    }
    v4 = v8;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&v1,v8,v9,a1,a2);
    if (v5)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v5,1);
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&v3,v6,v7);
    v5 = v6;
    if (v3) {
      v4 = v6;
      if (v1 == -1) goto label_1023b2544;
      *a0 = v1;
      a0[1] = v6;
      a0[2] = v7;
      return;
    }
  }
  v4 = v8;
  if (v1)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  while( true ) {
    v3 = v4;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("the platform configuration directory should be absolute.config/deltathe home directory should be absolute",0x37,&v3,0x109621890,0x109621828);
    v4 = v5;
label_1023b2544:
    v5 = v4;
  }
}
