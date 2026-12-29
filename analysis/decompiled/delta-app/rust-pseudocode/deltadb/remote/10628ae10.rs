// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::remote::TestDeltaRemote>::remove_history_wide_connection_states
// Address: 0x10628ae10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote37remove_history_wide_connection_states(mut a0: *mut (), mut a1: u64, mut a2: u64) // return-dupe
{
  let mut v1: *mut u8; // x21
  let mut v2: i64; // tmp
  let mut v3: u64; // stack - 0x98 | x21
  let mut v4: *mut [u8; 16]; // stack - 0x90 | x20 | x23
  let mut v5: u64; // stack - 0xa0 | x1
  let mut v6: i64; // stack - 0x98 | x21
  let mut v7: *mut u8; // sp | stack - 0x60 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x80
  let mut v9: [u8; 16]; // q1 | stack - 0x70
  let mut v10: *mut [u8; 16]; // stack - 0x90 | x20 | x23
  let mut v11: *mut [u8; 16]; // x23
  let mut v12: u8; // wzr
  let mut v13: *mut [u8; 16]; // stack - 0x90 | x20 | x23
  let mut v14: i64; // stack - 0x88 | x8
  let mut v15: u64; // stack - 0x58 | x2 | x22
  let mut v16: *mut i64; // stack - 0x50 | x8
  
  v6 = 0;
  v13 = 0x1 as *mut [u8; 16];
  v14 = 0;
  v1 = (a0 as i64 + 0xf8) as *mut u8;
  v5 = a1; // branch-flip
  if *v1 != b'\0' {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(a0 as i64 + 0xf8,a1,0xffffffff);
  }
  else {
    *v1 = 0x1;
  }
  v16 = &mut v6;
  v7 = &mut v5;
  v15 = a2;
  __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapTNtNtCs3D23YHuNlAj_7deltadb7history9HistoryIdNtNtBT_5delta9ActorUuidENtNtBT_6remote30TestHistoryWideConnectionStateNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6retainNCNvMsb_B1X_NtB1X_15TestDeltaRemote37remove_history_wide_connection_states0EBT_(a0 as i64 + 0x100,&mut v7);
  if *v1 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(a0 as i64 + 0xf8,0);
    v3 = v6;
    v4 = v13;
  }
  else {
    *v1 = v12;
    v3 = v6;
    v4 = v13;
  }
  v6 = v3;
  v13 = v4;
  if v14 != 0 {
    v2 = v14 * 2;
    v10 = v4;
    loop {
      v11 = &mut v10[2];
      v8._0_16_ = *v10;
      v9._0_16_ = v10[1];
      v7 = core::ptr::null_mut__;
      __RNvMsb_NtCs3D23YHuNlAj_7deltadb6remoteNtB5_15TestDeltaRemote39broadcast_history_wide_connection_state(a0,v8,v9,&mut v7);
      v10 = v11;
      if !(v11 != &mut v4[v2]) {
        break;
      }
    }
  }
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3 << 5,1);
    return;
  }
  return;
}
