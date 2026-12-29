// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::process::ProcessHandle>::request_shutdown
// Address: 0x10363dd40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client7processNtB4_13ProcessHandle16request_shutdown(mut a0: *mut i64, mut a1: u64) // return-dupe
{
  let mut v1: *mut u8; // x0
  let mut v2: u8; // tmp_ldwn | w8
  let mut v3: [u8; 16]; // q0 | ram 0x107eb5115 | ram 0x107eb511b
  let mut v4: *mut i64; // stack - 0x48 | x21 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: i64; // x20
  let mut v7: *mut i64; // stack - 0x48 | x21
  let mut v8: u8; // wzr
  let mut v9: *mut u64; // stack - 0x40 | x0
  let mut v10: u64; // stack - 0x38
  
  v6 = *a0;
  if *((v6 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v6 + 0x10,a1,0xffffffff);
    v7 = *((v6 + 0x18) as *mut *mut i64);
    *((v6 + 0x18) as *mut u64) = 0;
  }
  else {
    *((v6 + 0x10) as *mut u8) = 0x1;
    v7 = *((v6 + 0x18) as *mut *mut i64);
    *((v6 + 0x18) as *mut u64) = 0;
  }
  if v7 == core::ptr::null_mut__ {
    v1 = (v6 + 0x10) as *mut u8;
    if *v1 == 0x1 {
      *v1 = v8;
      return;
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1) as *mut u64;
  if v9 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v9 = dat_107eb510b;
  v9[1] = CONCAT62(dat_107eb5115,dat_107eb5113);
  v3._6_10_ = dat_107eb511b;
  v3._0_6_ = dat_107eb5115;
  *((v9 as i64 + 10) as *mut [u8; 16]) = v3._0_16_;
  v4 = 0x1a as *mut i64;
  v10 = 0x1a;
  __RINvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_13ConnectionLog9push_textNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&mut a0[2],5,&mut v4);
  *((v7 as i64 + 0x42) as *mut u8) = 1;
  LOAcquire();
  v2 = *(&mut v7[4] as *mut u8);
  *(&mut v7[4] as *mut u8) = 0x1;
  LORelease();
  v4 = v7;
  if v2 == b'\0' {
    v5 = v7[2];
    v7[2] = 0;
    *(&mut v7[4] as *mut u8) = v8;
    if v5 != 0 {
      (**((v5 + 8) as *mut *mut *const ()))(v7[3]);
    }
  }
  LOAcquire();
  v2 = *(&mut v7[7] as *mut u8);
  *(&mut v7[7] as *mut u8) = 0x1;
  LORelease();
  if v2 != b'\0' { // branch-flip
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  else {
    v5 = v7[5];
    v7[5] = 0;
    if v5 != 0 {
      (**((v5 + 0x18) as *mut *mut *const ()))(v7[6]);
    }
    *(&mut v7[7] as *mut u8) = v8;
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  if v5 != 1 { // branch-flip
    v2 = *((v6 + 0x10) as *mut u8);
    if v2 == 0x1 {
      *((v6 + 0x10) as *mut u8) = v8;
    }
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InneruEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v4);
    v2 = *((v6 + 0x10) as *mut u8);
    if v2 == 0x1 {
      *((v6 + 0x10) as *mut u8) = v8;
    }
  }
  if v2 == 0x1 {
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v6 + 0x10,0);
  return;
}
