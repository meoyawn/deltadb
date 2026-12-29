// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::attachment::image_is_mentioned
// Address: 0x10508fc74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread10attachment18image_is_mentioned(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> u64 // early-return x2
{
  let mut v1: *mut i64; // stack - 0x40 | x0 | x21
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut i64; // stack - 0x40 | x0 | x21
  let mut v4: u64; // x0 | x19
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u64; // stack - 0x38 | x1
  
  if __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(a2,a3,a0,a1) & 1 != 0 {
    return 1;
  }
  v5 = __RNvCsd3o7nXBhynO_6thread28image_key_for_display_source(a2,a3);
  v6 = SUB168(v5,8);
  v3 = SUB168(v5,0);
  if v3 == core::ptr::null_mut__ {
    return 0;
  }
  v1 = v3;
  v4 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(&mut v3[2],v6,a0,a1);
  v2 = *v3;
  *v3 = v2 + -1;
  LORelease();
  if v2 != 1 {
    return v4;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v1);
  return v4;
}
