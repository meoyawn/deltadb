// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::resolve_global_rules_directories
// Address: 0x1023b254c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs9gzNNEMJy83_12delta_runner32resolve_global_rules_directories(mut a0: *mut i64, mut a1: i64, mut a2: i64) // return-dupe x3
{
  let mut v1: i64; // stack - 0x78 | x25
  let mut v2: i64; // stack - 0xa0 | x22 | x26
  let mut v3: i64; // stack - 0xb8 | x25 | x8
  let mut v4: i64; // stack - 0x88 | stack - 0xa0 | stack - 0xb0 | x19 | x20 | x22 | x24
  let mut v5: [i64; 2]; // stack - 0x70 | x8
  let mut v6: i64; // stack - 0x88 | stack - 0x90 | x20 | x24
  let mut v7: i64; // stack - 0x80 | x21
  let mut v8: i64; // stack - 0x80 | stack - 0x98 | x1 | x21 | x23
  let mut v9: i64; // stack - 0x78 | x22 | x25
  let mut v10: i64; // stack - 0xa0 | x26
  let mut v11: i64; // stack - 0xb0 | x19 | x26
  let mut v12: u64; // stack - 0xa8 | x1
  let mut v13: i64; // stack - 0x98 | x21 | x27
  let mut v14: i64; // stack - 0x90 | x1 | x20
  let mut v15: i64; // stack - 0x80 | stack - 0x98 | x21 | x23
  let mut v16: i64; // stack - 0x78 | stack - 0x90 | x20 | x22 | x25
  
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v2,0x1078019e0,0x10);
  if v2 != -1 { // branch-flip
    v4 = v2;
    v15 = v13;
    v16 = v14;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v3,v13,v14);
    if v3 != 0 {
      *a0 = v2;
      a0[1] = v13;
      a0[2] = v14;
      a0[3] = -1;
      return;
    }
    __RNvXs1_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecbENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v4);
    v4 = v11;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_DELTA_CONFIG_DIR_should_be_absolute_,0x23,&mut v4,0x109621890,0x109621840);
    v6 = v14;
    v8 = v13;
// label_1023b2770:
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v6,1);
    }
// label_1023b278c:
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_the_home_directory_should_be_absolute_,0x25,&mut v4,0x109621890,0x1096217e0);
    v8 = a2;
  }
  else {
    __RNvCs1aoB3gXmycE_4dirs8home_dir(&mut v3);
    __RNvCs1aoB3gXmycE_4dirs10config_dir(&mut v2);
    if v3 != -1 {
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,v11,v12,__config_deltathe_home_directory_should_be_absolute_,0xd);
      v9 = v16;
      v8 = v15;
      v6 = v4;
      __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(v5,v15,v16);
      if v5[0] == 0 {
        /* kuna: unstructured goto to label_1023b2770 */ panic!("kuna: unstructured goto to label_1023b2770");
      }
      if v6 != -1 {
        if v3 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v3,1);
        }
        v7 = v8;
        v10 = v2;
        if v2 == -1 {
          /* kuna: unstructured goto to label_1023b2708 */ panic!("kuna: unstructured goto to label_1023b2708");
        }
        /* kuna: unstructured goto to label_1023b2664 */ panic!("kuna: unstructured goto to label_1023b2664");
      }
      /* kuna: unstructured goto to label_1023b278c */ panic!("kuna: unstructured goto to label_1023b278c");
    }
    v6 = -1;
    v9 = -1;
    v10 = v2;
    if v2 == -1 {
      *a0 = -1;
      return;
    }
// label_1023b2664:
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,v13,v14,a1,a2);
    v1 = v16;
    v8 = v15;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(v5,v15,v16);
    a1 = v4;
    if v5[0] != 0 {
      if v4 != -1 {
        if v10 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v10,1);
        }
        if v6 != -1 {
          if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v8,v1,v7,v9) != 0 {
            if v4 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v4,1);
            }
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
// label_1023b2708:
        *a0 = v6;
        a0[1] = v8;
        a0[2] = v9;
        a0[3] = -1;
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_the_platform_configuration_directory_should_be_absolute_config_deltathe_home_directory_should_be_absolute_,0x37,&mut v4,0x109621890,0x1096217c8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  if a1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,a1,1);
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_the_platform_configuration_directory_should_be_absolute_config_deltathe_home_directory_should_be_absolute_,0x37,&mut v4,0x109621890,0x1096217c8);
}
