// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::eval_run::base_data_directory
// Address: 0x1005c6dc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run19base_data_directory(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: i64; // d0 | stack - 0x38 | stack - 0x50 | x9
  let mut v2: i64; // stack - 0x38 | x1 | x9
  let mut v3: u64; // x0
  let mut v4: i64; // q0 | stack - 0x30 | stack - 0x48 | x8
  let mut v5: i64; // stack - 0x28 | stack - 0x40 | x10 | x8
  let mut v6: i64; // stack - 0x30 | x20 | x8
  let mut v7: i64; // stack - 0x28 | x1 | x10
  
  if *((a1 as i64 + 0x18) as *mut i64) != -1 {
    __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run13absolute_path(&mut v2,*((a1 as i64 + 0x20) as *mut u64),*((a1 as i64 + 0x28) as *mut u64));
    if v2 == -1 {
      *a0 = -1;
      a0[1] = v6;
      return;
    }
    v1 = v2;
    v4 = v6;
    v5 = v7;
    /* kuna: unstructured goto to label_1005c6e80 */ panic!("kuna: unstructured goto to label_1005c6e80");
  }
  if *((a1 as i64 + 0x48) as *mut u8) & 1 != 0 { // branch-flip
    v3 = 0;
// label_1005c6e58:
    __RNvNtCsf6Ugp14WWaS_9delta_app5paths22channel_data_directory(&mut v2,v3);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&mut v1,v6,v7);
  }
  else {
    if *((a1 as i64 + 0x49) as *mut u8) & 1 != 0 {
      v3 = 1;
      /* kuna: unstructured goto to label_1005c6e58 */ panic!("kuna: unstructured goto to label_1005c6e58");
    }
    if *((a1 as i64 + 0x4a) as *mut u8) & 1 != 0 {
      v3 = 2;
      /* kuna: unstructured goto to label_1005c6e58 */ panic!("kuna: unstructured goto to label_1005c6e58");
    }
    __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&mut v2);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&mut v1,v6,v7);
  }
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
  }
// label_1005c6e80:
  *a0 = v1;
  a0[1] = v4;
  a0[2] = v5;
  return;
}
