// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::actor_cache::ActorCache>::user_profiles
// Address: 0x105194c30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache13user_profiles(long *a0)
{
  void *v1; // pc
  long v2; // x8
  long v3; // x10
  
  v2 = *a0;
  if (0x7fffffffffffffff <= *(unsigned long *)(v2 + 0x10)) // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1098ac650);
  else {
    *(unsigned long *)(v2 + 0x10) = *(unsigned long *)(v2 + 0x10) + 1;
    v3 = **(long **)(v2 + 0x78);
    **(long **)(v2 + 0x78) = v3 + 1;
    if (v3 != -1) {
      *(long *)(v2 + 0x10) = *(long *)(v2 + 0x10) + -1;
      return *(unsigned long *)(v2 + 0x78);
    }
  }
  v1 = (void *)SoftwareBreakpoint(1,0x105194c8c); // jump-as-call
  return (*v1)();
}
