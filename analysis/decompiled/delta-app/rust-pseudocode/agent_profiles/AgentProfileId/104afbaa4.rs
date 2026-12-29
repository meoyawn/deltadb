// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::AgentProfileId>::worker
// Address: 0x104afbaa4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCshTRkAf01xzq_14agent_profilesNtB2_14AgentProfileId6worker()
{
  let mut v1: *mut u64; // x0 | x20
  let mut v2: *mut u64; // x0 | x20
  let mut v3: i64; // x1 | x19
  let mut v4: [u8; 16]; // x1:x0
  
  v4 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
  v3 = SUB168(v4,8);
  v2 = SUB168(v4,0);
  v1 = v2;
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,v2) as *mut u64;
  }
  if v1 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v3); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v1 = 1;
  v1[1] = 1;
  *(&mut v1[2] as *mut u32) = 0x6b726f77;
  *((v1 as i64 + 0x14) as *mut u16) = 0x7265;
  return;
}
