// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::paths::read_current_user_marker
// Address: 0x101c23e3c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsf6Ugp14WWaS_9delta_app5paths24read_current_user_marker(mut a0: *mut u64, mut a1: u64, mut a2: u64) // return-dupe
{
  let mut v1: *mut *mut *mut *mut *mut u64; // stack - 0x98 | x23
  let mut v2: *mut *const (); // stack - 0x90 | x21
  let mut v3: i64; // stack - 0xb0 | x1
  let mut v4: *mut *mut *mut *mut *mut u64; // stack - 0x98 | x23 | x8
  let mut v5: u8; // stack - 0x80 | w8
  let mut v6: *mut *const (); // stack - 0x78 | x8
  let mut v7: *mut *mut *mut *mut *mut u64; // stack - 0x50 | stack - 0xa8 | x19 | x8
  let mut v8: *mut *mut *mut *mut *mut u64; // stack - 0x60 | stack - 0xa8 | x19
  let mut v9: u64; // x0 | x23
  let mut v10: u64; // x0
  let mut v11: u64; // x24
  let mut v12: *mut *mut *mut *mut *mut u64; // stack - 0xa8 | x19
  let mut v13: *mut *const (); // stack - 0xa0 | x22
  let mut v14: *mut *const (); // stack - 0x90 | x21
  let mut v15: u64; // stack - 0x88
  let mut v16: u8; // stack - 0x7f | w24
  let mut v17: u64; // stack - 0x70 | x8
  let mut v18: u64; // stack - 0x68 | x9
  let mut v19: *mut *const (); // stack - 0x58 | stack - 0xa0 | x22
  let mut v20: *mut *const (); // stack - 0x48 | stack - 0xa0 | x22
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v3,a1,a2,_current_userremotesdelta_devdatabase_path_has_no_parentaccount_database_directory_has_no_parentworktreesdelta_trunkDELTA_FIRST_RUNdirectory_has_no_existing_ancestordirectory_has_no_namethe_database_directory_argument_is_set_once_at_startupmanaged_repositories_,0xc);
  __RNvNvNtCs82bWklYMk3w_3std2fs14read_to_string5inner(&mut v4,v12,v13);
  v2 = v14;
  v1 = v4;
  if v4 != 0xffffffffffffffff as *mut *mut *mut *mut *mut u64 { // branch-flip
    __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsf6Ugp14WWaS_9delta_app(v14,v15);
    __RNvXs5_Csa65VZgGohNJ_7user_idNtB5_6UserIdNtNtNtCs8Mbv00yxnRz_4core3str6traits7FromStr8from_str(&mut v5);
    if v5 != 0x1 { // branch-flip
      a0[2] = v17;
      a0[3] = v18;
      *a0 = 1;
      a0[1] = 0;
    }
    else {
      v7 = v12;
      v20 = v13;
      v4 = &mut v7 as *mut *mut *mut *mut *mut u64;
      v14 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10938a584,&mut v4);
      a0[2] = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtCshzAZL2CbgnI_4ulid6base3211DecodeErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v16,&mut v5);
      *a0 = 2;
      a0[1] = 0;
    }
    if v1 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
    }
  }
  else {
    v11 = v14 as u64 & 3;
    if 2 <= v11 { // branch-flip
      if v11 != 2 { // branch-flip
        v9 = (v14 as u64) >> 0x20;
      }
      else {
        v9 = (v14 as u64) >> 0x20;
        v9 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v9);
      }
    }
    else if v11 != 0 { // branch-flip
      v9 = (v14[0x1f] as u8) as u64;
    }
    else {
      v9 = (v14[0x10] as u8) as u64;
    }
    if v9 & 0xff != 0 { // branch-flip
      v8 = v12;
      v19 = v13;
      v7 = &mut v8 as *mut *mut *mut *mut *mut u64;
      v20 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10938a579,&mut v7);
      v10 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECsf6Ugp14WWaS_9delta_app(v2,&mut v5);
      a0[1] = 0;
      a0[2] = v10;
      *a0 = 2;
    }
    else {
      *a0 = 0;
      a0[1] = 0;
      if 2 <= v11 - 2 && v11 != 0 {
        v6 = &mut v2[-1];
        v5 = 0x3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
      }
    }
  }
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
    return;
  }
  return;
}
