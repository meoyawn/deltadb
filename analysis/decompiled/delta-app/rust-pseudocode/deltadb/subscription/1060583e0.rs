// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::subscription::EditSubscription>::consume
// Address: 0x1060583e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs3D23YHuNlAj_7deltadb12subscriptionNtB4_16EditSubscription7consume(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: i64; // x9
  let mut v2: u64; // q0
  
  v1 = *a1;
  if *((v1 + 0x10) as *mut i64) == 0 {
    v2 = *((v1 + 0x20) as *mut u64);
    *a0 = *((v1 + 0x18) as *mut u64);
    a0[1] = v2;
    a0[2] = *((v1 + 0x28) as *mut u64);
    *((v1 + 0x18) as *mut u64) = 0;
    *((v1 + 0x20) as *mut u64) = 8;
    *((v1 + 0x28) as *mut u64) = 0;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1099426d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
