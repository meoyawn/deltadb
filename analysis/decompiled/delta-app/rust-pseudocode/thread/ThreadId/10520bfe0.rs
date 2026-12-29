// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::ThreadId>::from_replica
// Address: 0x10520bfe0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_Csd3o7nXBhynO_6threadNtB5_8ThreadId12from_replica(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: i64; // x9
  let mut v2: u64; // q0
  let mut v3: u64; // d1
  let mut v4: u64; // q1
  let mut v5: u64; // d2
  let mut v6: u64; // q2
  
  v1 = *((a1 as i64 + 0x980) as *mut i64);
  if *((v1 + 0x10) as *mut u64) <= 0x7ffffffffffffffe {
    v5 = *((v1 + 0x460) as *mut u64);
    v6 = *((v1 + 0x468) as *mut u64);
    v2 = *((v1 + 0xb0) as *mut u64);
    v3 = *((v1 + 0xb8) as *mut u64);
    v4 = *((v1 + 0xc0) as *mut u64);
    *a0 = *((v1 + 0xa8) as *mut u64);
    a0[1] = v2;
    a0[2] = v3;
    a0[3] = v4;
    a0[4] = v5;
    a0[5] = v6;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098aac98); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
