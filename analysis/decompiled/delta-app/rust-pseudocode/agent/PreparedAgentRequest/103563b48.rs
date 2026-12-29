// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::PreparedAgentRequest>::with_thread_id
// Address: 0x103563b48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_CsdNV5Aq88hmr_5agentNtB5_20PreparedAgentRequest14with_thread_id(mut a0: *mut (), mut a1: *mut (), mut a2: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x50
  let mut v2: i64; // x1
  let mut v3: u64; // stack - 0x40 | x8
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a2);
  v2 = *((a1 as i64 + 0x68) as *mut i64);
  if v2 != -1 && v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x70) as *mut u64),v2,1);
  }
  *((a1 as i64 + 0x68) as *mut i64) = v1._0_8_;
  *((a1 as i64 + 0x70) as *mut u64) = v1._8_8_;
  *((a1 as i64 + 0x78) as *mut u64) = v3;
  if *((a1 as i64 + 0x220) as *mut i64) == 2 {
    memcpy(a0,a1,0x348);
    if *(*a2 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a2 as i64 + 8) as *mut u64),*(*a2 as *mut i64),1); // tail-call
      return;
    }
    return;
  }
  v1._0_16_ = *a2;
  v3 = *(a2[1] as *mut u64);
  v2 = *((a1 as i64 + 0x288) as *mut i64);
  if (v2 != -1 && (v2 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a1 as i64 + 0x290) as *mut u64),v2,1);
  }
  *((a1 as i64 + 0x288) as *mut u64) = v1._0_8_;
  *((a1 as i64 + 0x290) as *mut u64) = v1._8_8_;
  *((a1 as i64 + 0x298) as *mut u64) = v3;
  memcpy(a0,a1,0x348); // tail-call
  return;
}
