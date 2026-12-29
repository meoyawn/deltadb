// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::git::new_async_git_command
// Address: 0x105e5676c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb3git21new_async_git_command(mut a0: *mut u64)
{
  let mut v1: u64; // d0 | d1 | ram 0x106fed4d0 | stack - 0x110
  let mut v2: u64; // q0 | q1 | ram 0x106fed4d8 | stack - 0x108
  let mut v3: u64; // stack - 0xb8
  let mut v4: *mut u16; // q0 | stack - 0x118 | x0
  let mut v5: u64; // d1 | stack - 0x100
  let mut v6: u64; // d0 | q1 | ram 0x106fe71c0 | stack - 0xf8
  let mut v7: u64; // d0 | q0 | ram 0x106fe71c8 | stack - 0xf0
  let mut v8: u64; // q0 | stack - 0xe8
  let mut v9: u64; // d0 | stack - 0xe0
  let mut v10: u64; // q0 | stack - 0xd8
  let mut v11: u64; // d1 | stack - 0xd0
  let mut v12: u64; // q1 | stack - 0xc8
  let mut v13: u32; // s0 | stack - 0xc0
  let mut v14: u32; // stack - 0xbc
  let mut v15: u64; // stack - 0xb0
  let mut v16: u64; // stack - 0x90
  let mut v17: u64; // stack - 0x58
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(3,1) as *mut u16;
  v1 = dat_106fed4d0;
  if v4 != core::ptr::null_mut__ {
    *(&mut v4[1] as *mut u8) = 0x74;
    *v4 = 0x6967;
    v2 = dat_106fed4d8;
    v5 = 8;
    v10 = 0;
    v12 = 0;
    v6 = dat_106fe71c0;
    v7 = dat_106fe71c8;
    v14 = CONCAT31(v14._1_3_,0xff);
    v13 = 0xffff0000;
    v3 = 1;
    v15 = 0;
    v16 = 0;
    v17 = 0;
    __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB6_3VecNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringEINtB4_10SpecExtendBT_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB22_7flatten7FlattenINtNtB26_6option8IntoIterARej2_EENCINvMs_NtNtCsNn12BVW0uK_4util7command6darwinNtB3P_7Command4argsB2L_B3A_E0EE11spec_extendCs3D23YHuNlAj_7deltadb(&mut v2,&mut v3);
    a0[8] = v9;
    a0[9] = v10;
    a0[10] = v11;
    a0[0xb] = v12;
    a0[0xc] = CONCAT44(v14,v13);
    *a0 = 3;
    a0[1] = v4 as u64;
    a0[2] = v1;
    a0[3] = v2;
    a0[4] = v5;
    a0[5] = v6;
    a0[6] = v7;
    a0[7] = v8;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
