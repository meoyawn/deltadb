// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::eval_run::absolute_path
// Address: 0x1005c60c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run13absolute_path(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x50 | stack - 0x58 | x8
  let mut v2: i64; // stack - 0x58 | x8
  let mut v3: *mut (); // x0
  let mut v4: u64; // x0 | x23
  let mut v5: i64; // x22
  let mut v6: u64; // stack - 0x50
  let mut v7: u64; // stack - 0x48 | x8
  
  if __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11is_absolute(a1,a2) & 1 == 0 {
    __RNvNtCs82bWklYMk3w_3std3env11current_dir(&mut v2);
    if v2 == -1 {
      v4 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs8hsSsqM5tuH_9delta_app(v6,0x107764a6f,0x25);
      *(*a0 as *mut u64) = 0xffffffffffffffff;
      *(&mut (*a0)[8] as *mut u64) = v4;
      return;
    }
    v1._8_8_ = v6;
    v1._0_8_ = v2;
    *a0 = v1._0_16_;
    *(a0[1] as *mut u64) = v7;
    v5 = *(*a0 as *mut i64);
    if v5 == -1 {
      return;
    }
    v4 = *(&mut (*a0)[8] as *mut u64);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(a0,v4,*(a0[1] as *mut u64),a1,a2);
    if v5 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v5,1);
    return;
  }
  if a2 == 0 {
    *(*a0 as *mut u64) = 0;
    *(&mut (*a0)[8] as *mut u64) = 1;
    *(a0[1] as *mut u64) = 0;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
  if v3 != core::ptr::null_mut__ {
    *(*a0 as *mut u64) = a2;
    *(&mut (*a0)[8] as *mut *mut ()) = v3;
    memcpy(v3,a1,a2);
    *(a0[1] as *mut u64) = a2;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a2); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
