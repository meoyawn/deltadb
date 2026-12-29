// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::harness::AcpAgentId>::new::<&str>
// Address: 0x10208b8fc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs0_NtCsd3o7nXBhynO_6thread7harnessNtB6_10AcpAgentId3newReECskBvt0J3yUNa_11acp_harness(mut a0: *mut (), mut a1: u64) -> [u8; 16]
{
  let mut v1: *mut u64; // x0 | x21 | x22 | x8
  let mut v2: *mut u64; // x0 | x22
  let mut v3: [u8; 16]; // x19 | x1:x0
  let mut v4: i64; // x1 | x21
  
  v3._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1);
  v4 = SUB168(v3._0_16_,8);
  v2 = SUB168(v3._0_16_,0);
  v1 = v2;
  if v4 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v2) as *mut u64;
  }
  if v1 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v1 = 1;
  v1[1] = 1;
  memcpy(&mut v1[2],a0,a1);
  v3._8_8_ = a1;
  v3._0_8_ = v1 as u64;
  return v3._0_16_;
}
