// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::paths::write_current_user_marker
// Address: 0x101c243d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app5paths25write_current_user_marker(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64
{
  let mut v1: *mut *const (); // stack - 0x70 | x23
  let mut v2: u64; // stack - 0xf0 | x2
  let mut v3: *mut u8; // sp | stack - 0xb0 | x8
  let mut v4: *mut *mut i64; // stack - 0x74 | stack - 0x78 | x1 | x8
  let mut v5: i64; // stack - 0xc8 | x1
  let mut v6: *mut u64; // stack - 0x60 | stack - 0xe0 | x0 | x1 | x21
  let mut v7: i64; // stack - 0x90 | x1
  let mut v8: *mut *mut u64; // stack - 0x50 | stack - 0xd8 | x19 | x8
  let mut v9: *mut u64; // stack - 0x60 | stack - 0xe0 | x0 | x21
  let mut v10: i64; // x0 | x19 | x20 | x23
  let mut v11: u64; // x0 | x20
  let mut v12: u64; // stack - 0xe8 | x3
  let mut v13: *mut *mut u64; // stack - 0xd8 | x19
  let mut v14: *mut *const (); // stack - 0xd0 | x22
  let mut v15: u64; // stack - 0xc0 | x19
  let mut v16: u64; // stack - 0xb8 | x3
  let mut v17: *mut *const (); // stack - 0xa8
  let mut v18: *mut *mut *mut u64; // stack - 0xa0 | x8
  let mut v19: *mut *const (); // stack - 0x98
  let mut v20: u64; // stack - 0x88 | x24
  let mut v21: u64; // stack - 0x80 | x3
  let mut v22: *mut *const (); // stack - 0x70 | x23
  let mut v23: u64; // stack - 0x68 | x3
  let mut v24: u64; // stack - 0x58 | stack - 0xd8 | x1 | x20
  let mut v25: *mut *const (); // stack - 0x48 | stack - 0xd0 | x22
  
  v3 = CONCAT53(v3._3_5_,0x101ff) as *mut u8;
  v2 = a2;
  v12 = a3;
  v10 = __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&mut v3,a0,a1);
  if v10 != 0 { // branch-flip
    v4 = &mut v6;
    v22 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v6 = a0;
    v13 = a1 as *mut *mut u64;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x10938a59b,&mut v4);
    v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&mut v3);
  }
  else {
    v4 = CONCAT44(v4._4_4_,__RNvNtCs82bWklYMk3w_3std7process2id()) as *mut *mut i64;
    v3 = 0x1095e7068 as *mut u64;
    v17 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCsf6Ugp14WWaS_9delta_app;
    v18 = &mut v4;
    v19 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x109381cdb,&mut v3);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,a0,a1,v15,v16);
    if v5 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v5,1);
    }
    v17 = __RNvXs4_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v3 = &mut v2;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x10935a902,&mut v3);
    v10 = __RNvNvNtCs82bWklYMk3w_3std2fs5write5inner(v13,v14,v20,v21);
    if v7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
    }
    if v10 != 0 { // branch-flip
      v8 = v13;
      v25 = v14;
      v4 = &mut v8 as *mut *mut i64;
      v22 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x10938a5cb,&mut v4);
      v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&mut v3);
    }
    else {
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v4,a0,a1,_current_userremotesdelta_devdatabase_path_has_no_parentaccount_database_directory_has_no_parentworktreesdelta_trunkDELTA_FIRST_RUNdirectory_has_no_existing_ancestordirectory_has_no_namethe_database_directory_argument_is_set_once_at_startupmanaged_repositories_,0xc);
      v1 = v22;
      v10 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs6rename(v13,v14,v22,v23);
      if v10 != 0 { // branch-flip
        v8 = &mut v9;
        v25 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v9 = a0;
        v24 = a1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v3,0x10938a5a7,&mut v8);
        v11 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v10,&mut v3);
      }
      else {
        v11 = 0;
      }
      if v4 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v4,1);
      }
    }
    if v6 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v6,1);
    }
  }
  return v11;
}
