// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::resolve_config_directory
// Address: 0x1023b23a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs9gzNNEMJy83_12delta_runner24resolve_config_directory(mut a0: *mut i64, mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // stack - 0x78 | stack - 0x80 | x20 | x22
  let mut v2: i64; // stack - 0x50 | x8
  let mut v3: i64; // stack - 0x48 | stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | stack - 0x80 | x19 | x21 | x22 | x8
  let mut v4: i64; // stack - 0x60 | stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x21 | x23
  let mut v5: i64; // stack - 0x68 | stack - 0x70 | stack - 0x78 | x19 | x21 | x22
  let mut v6: i64; // stack - 0x78 | x20 | x21
  let mut v7: i64; // stack - 0x70 | x21 | x22
  let mut v8: i64; // stack - 0x60 | stack - 0x78 | x19 | x20 | x23
  let mut v9: i64; // stack - 0x58 | stack - 0x70 | x1 | x21
  let mut v10: i64; // stack - 0x48 | x19
  
  __RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix6getenv(&mut v1,0x1078019e0,0x10);
  if v1 != -1 { // branch-flip
    v3 = v1;
    v8 = v6;
    v9 = v7;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v2,v6,v7);
    if v2 != 0 {
      *a0 = v1;
      a0[1] = v6;
      a0[2] = v7;
      return;
    }
    __RNvXs1_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecbENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs9gzNNEMJy83_12delta_runner(&mut v3);
    v3 = v10;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_DELTA_CONFIG_DIR_should_be_absolute_,0x23,&mut v3,0x109621890,0x109621810);
    v1 = v6;
    v5 = v7;
  }
  else {
    __RNvCs1aoB3gXmycE_4dirs10config_dir(&mut v3);
    v5 = v3;
    if v3 == -1 {
      *a0 = -1;
      return;
    }
    v4 = v8;
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v1,v8,v9,a1,a2);
    if v5 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v5,1);
    }
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath3new(&mut v3,v6,v7);
    v5 = v6;
    if v3 != 0 {
      v4 = v6;
      if v1 == -1 {
        /* kuna: unstructured goto to label_1023b2544 */ panic!("kuna: unstructured goto to label_1023b2544");
      }
      *a0 = v1;
      a0[1] = v6;
      a0[2] = v7;
      return;
    }
  }
  v4 = v8;
  if v1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1);
  }
  loop {
    v3 = v4;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_the_platform_configuration_directory_should_be_absolute_config_deltathe_home_directory_should_be_absolute_,0x37,&mut v3,0x109621890,0x109621828);
    v4 = v5;
// label_1023b2544:
    v5 = v4;
  }
}
