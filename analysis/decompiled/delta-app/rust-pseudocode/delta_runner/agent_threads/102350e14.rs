// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::agent_threads::apply_model_settings
// Address: 0x102350e14; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs9gzNNEMJy83_12delta_runner13agent_threads20apply_model_settings(mut a0: u64, mut a1: *mut [u8; 16])
{
  let mut v1: [u8; 16]; // q0 | stack - 0x70
  let mut v2: [u8; 16]; // q0 | stack - 0x50
  let mut v3: *mut [u8; 16]; // x20
  let mut v4: u64; // x21
  let mut v5: [u8; 16]; // q1 | stack - 0x60
  let mut v6: [u8; 16]; // q1 | stack - 0x40
  
  v3 = &mut a1[2];
  v4 = *(*a1 as *mut u64);
  if *(*v3 as *mut i64) != 0 {
    v1._0_16_ = *v3;
    v5._0_16_ = a1[3];
    if v4 == 0xfffffffffffffffe {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9set_model(a0,v3);
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,a1[4][0]); // tail-call
      return;
    }
    v2._0_16_ = *a1;
    v6._0_16_ = a1[1];
    __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector29store_model_thinking_settings(a0,v1,v2);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9set_model(a0,v3);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,a1[4][0]);
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13set_fast_mode(a0,a1[4][0]);
  if 0xfffffffffffffffe <= v4 || v4 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),v4,1); // tail-call
  return;
}
