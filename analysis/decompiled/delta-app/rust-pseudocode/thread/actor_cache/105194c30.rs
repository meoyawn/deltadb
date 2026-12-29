// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::actor_cache::ActorCache>::user_profiles
// Address: 0x105194c30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache13user_profiles(mut a0: *mut i64) -> u64
{
  let mut v1: *mut *const (); // pc
  let mut v2: i64; // x8
  let mut v3: i64; // x10
  
  v2 = *a0;
  if 0x7fffffffffffffff <= *((v2 + 0x10) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098ac650);
  }
  else {
    *((v2 + 0x10) as *mut u64) = *((v2 + 0x10) as *mut u64) + 1;
    v3 = **((v2 + 0x78) as *mut *mut i64);
    **((v2 + 0x78) as *mut *mut i64) = v3 + 1;
    if v3 != -1 {
      *((v2 + 0x10) as *mut i64) = *((v2 + 0x10) as *mut i64) + -1;
      return *((v2 + 0x78) as *mut u64);
    }
  }
  v1 = SoftwareBreakpoint(1,0x105194c8c) as *mut *const (); // jump-as-call
  return (*v1)();
}
