// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::should_report_model_error_issue
// Address: 0x102600a60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned int __RNvCs8IpwkmZUuEM_11thread_view31should_report_model_error_issue(unsigned long *a0) // return-dupe x10
{
  long v1; // x9
  unsigned long *v2; // x0 | x10 | x19
  long v3; // stack - 0x40 | x8
  unsigned long v4; // x10 | x11 | x8
  long *v5; // x10
  unsigned long v6; // x10 | x11 | x8
  long v7; // stack - 0x38 | x1
  unsigned long v8; // stack - 0x30
  
  __RNvCs8IpwkmZUuEM_11thread_view17open_router_error(&v3,a0);
  if (v3 != -1) {
    if ((v3 || v7 != -1) && v7) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7,1);
      return 0;
    }
    return 0;
  }
  if (__RNvMsb_CsdNV5Aq88hmr_5agentNtB5_10ModelError29is_transient_provider_failure(a0) & 1)
    return 0;
  v4 = *a0;
  v1 = 0;
  if (0x19 <= v4)
    v1 = v4 - 0x19;
  if (0x1a <= v4) { // branch-flip
    if ((unsigned long)(v1 - 3U) <= 3)
      return 0;
    if (v1 == 2)
      return 1;
    v2 = (unsigned long *)a0[1];
    v6 = *(unsigned long *)a0[1];
  }
  else {
    v2 = a0;
    v6 = v4;
    if ((v4 <= 0xe) && (*(short *)&a0[0xd] == 0x1c3))
      return 0;
  }
  if ((((v6 <= 0xe) && (v2[5] != 0xffffffffffffffff)) && (v2[7] == 0x1d)) && (v5 = (long *)v2[6], ((*v5 == 0x6e67696c6173696d && v5[1] == 0x6c6f705f746e656d) && v5[2] == 0x6c6f69765f796369) && *(long *)((long)v5 + 0x15) == 0x6e6f6974616c6f69))
    return 0;
  if (3 <= v1)
    return 0;
  v6 = v4;
  if (v1) {
    if (v1 != 1)
      return 1;
    v6 = *(unsigned long *)a0[1];
  }
  if (v6 == 5)
    return 0;
  if (0x1a <= v4)
    return 1;
  v6 = v4 - 0xf;
  if (v4 <= 0xe)
    v6 = 2;
  if (!(1L << (v6 & 0x3f) & 0x6b2U)) {
    if (!(1L << (v6 & 0x3f) & 0x149U))
      return 0x3fb3U >> (unsigned long)((int)v4 - (unsigned int)(v4 != 0) & 0x1f) & 1;
    return 0;
  }
  return 1;
}
