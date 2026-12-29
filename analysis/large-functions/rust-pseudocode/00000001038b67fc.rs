// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1038b67fc
// Symbol: __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator11append_next
// Demangled: <delta_common::thread_scenario::rendering::Populator>::append_next

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtNtCs5yj3heXl1W2_12delta_common15thread_scenario9renderingNtB2_9Populator11append_next(mut a0: *mut (), mut a1: u64) -> [u8; 16]
{
  let mut v1: u64; // x1 | x21
  let mut v2: u16; // tmp
  let mut v3: [u8; 16]; // x1 | x21
  let mut v4: i64; // x8
  let mut v5: i64; // x8 | x9
  
  v1 = *((a0 as i64 + 0x68) as *mut u64);
  if v1 < *((*((a0 as i64 + 0x60) as *mut i64) + 0x10) as *mut u64) {
    (*dat_1099fcff8)();
    v5 = *((v4 + 8) as *mut i64);
    *((a0 as i64 + 0x68) as *mut u64) = v1 + 1;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread3len(a1);
    v5 = *((v5 + v1 * 0x40) as *mut i64);
    if 0 <= v5 {
      v5 = 6;
    }
    v2 = *((v5 * 2 + 0x108268250) as *mut u16);
    return (*((v2 as u64 * 4 + 0x1038b6954) as *mut *const ()))(); // jump-as-call
  }
  v3._8_8_ = 0;
  v3._0_8_ = v1;
  return v3._0_16_ << 0x40;
}