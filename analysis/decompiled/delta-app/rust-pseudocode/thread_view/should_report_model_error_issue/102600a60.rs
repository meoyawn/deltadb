// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::should_report_model_error_issue
// Address: 0x102600a60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view31should_report_model_error_issue(mut a0: *mut u64) -> u32 // return-dupe x10
{
  let mut v1: i64; // x9
  let mut v2: *mut u64; // x0 | x10 | x19
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: u64; // x10 | x11 | x8
  let mut v5: *mut i64; // x10
  let mut v6: u64; // x10 | x11 | x8
  let mut v7: i64; // stack - 0x38 | x1
  let mut v8: u64; // stack - 0x30
  
  __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(&mut v3,a0);
  if v3 != -1 {
    if (v3 != 0 || v7 != -1) && v7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7,1);
      return 0;
    }
    return 0;
  }
  if __RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError29is_transient_provider_failure(a0) & 1 != 0 {
    return 0;
  }
  v4 = *a0;
  v1 = 0;
  if 0x19 <= v4 {
    v1 = v4 - 0x19;
  }
  if 0x1a <= v4 { // branch-flip
    if ((v1 - 3) as u64) <= 3 {
      return 0;
    }
    if v1 == 2 {
      return 1;
    }
    v2 = a0[1] as *mut u64;
    v6 = *(a0[1] as *mut u64);
  }
  else {
    v2 = a0;
    v6 = v4;
    if (v4 <= 0xe && (*(&mut a0[0xd] as *mut i16) == 0x1c3)) {
      return 0;
    }
  }
  if (((v6 <= 0xe && (v2[5] != 0xffffffffffffffff)) && (v2[7] == 0x1d)) && (v5 = v2[6] as *mut i64, ((*v5 == 0x6e67696c6173696d && v5[1] == 0x6c6f705f746e656d) && v5[2] == 0x6c6f69765f796369) && *((v5 as i64 + 0x15) as *mut i64) == 0x6e6f6974616c6f69)) {
    return 0;
  }
  if 3 <= v1 {
    return 0;
  }
  v6 = v4;
  if v1 != 0 {
    if v1 != 1 {
      return 1;
    }
    v6 = *(a0[1] as *mut u64);
  }
  if v6 == 5 {
    return 0;
  }
  if 0x1a <= v4 {
    return 1;
  }
  v6 = v4 - 0xf;
  if v4 <= 0xe {
    v6 = 2;
  }
  if 1 << (v6 & 0x3f) & 0x6b2 == 0 {
    if 1 << (v6 & 0x3f) & 0x149 == 0 {
      return 0x3fb3 >> ((v4 as i32 - (v4 != 0) as u32 & 0x1f) as u64) & 1;
    }
    return 0;
  }
  return 1;
}
