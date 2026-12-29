// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::move_to_applications::ensure_command_succeeded
// Address: 0x1010ccab8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app20move_to_applications24ensure_command_succeeded(mut a0: *mut (), mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: i64; // stack - 0xb0 | x1
  let mut v2: i64; // stack - 0x88 | x1
  let mut v3: u64; // stack - 0xe8 | x1
  let mut v4: u64; // stack - 0xc0 | x0
  let mut v5: u64; // stack - 0x98 | x0
  let mut v6: [u8; 24]; // stack - 0xd8
  let mut v7: *mut u64; // stack - 0x70 | x8
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // stack - 0xe0 | x2
  let mut v10: u64; // stack - 0xb8 | x1
  let mut v11: u64; // stack - 0xa8 | x19
  let mut v12: u64; // stack - 0xa0 | x1
  let mut v13: u64; // stack - 0x90 | x1
  let mut v14: u64; // stack - 0x80 | x20
  let mut v15: u64; // stack - 0x78 | x1
  let mut v16: *mut *const (); // stack - 0x68
  let mut v17: *mut i32; // stack - 0x60 | x21
  let mut v18: *mut *const (); // stack - 0x58
  let mut v19: *mut u64; // stack - 0x50 | x8
  let mut v20: *mut *const (); // stack - 0x48
  let mut v21: *mut u64; // stack - 0x40 | x8
  let mut v22: *mut *const (); // stack - 0x38
  
  if *((a0 as i64 + 0x30) as *mut i32) == 0 {
    return 0;
  }
  v3 = a1;
  v9 = a2;
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v1,*((a0 as i64 + 0x20) as *mut u64),*((a0 as i64 + 0x28) as *mut u64));
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v11,v12);
  v10 = SUB168(v8,8);
  v4 = SUB168(v8,0);
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v2,*((a0 as i64 + 8) as *mut u64),*((a0 as i64 + 0x10) as *mut u64));
  v8 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v14,v15);
  v13 = SUB168(v8,8);
  v5 = SUB168(v8,0);
  v7 = &mut v3;
  v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v18 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v19 = &mut v4;
  v20 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v21 = &mut v5;
  v22 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8hsSsqM5tuH_9delta_app;
  v17 = (a0 as i64 + 0x30) as *mut i32;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109367e52,&mut v7);
  if 1 <= v2 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v2,1);
  }
  if 1 <= v1 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v1,1);
  }
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v6);
}
