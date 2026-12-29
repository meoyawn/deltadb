// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::attachment::image_is_mentioned
// Address: 0x10508fc74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsd3o7nXBhynO_6thread10attachment18image_is_mentioned(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3) // early-return x2
{
  long *v1; // stack - 0x40 | x0 | x21
  long v2; // tmp_ldxn | x8
  long *v3; // stack - 0x40 | x0 | x21
  unsigned long v4; // x0 | x19
  unsigned __int128 v5; // x1:x0
  unsigned long v6; // stack - 0x38 | x1
  
  if (__RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(a2,a3,a0,a1) & 1)
    return 1;
  v5 = __RNvCsd3o7nXBhynO_6thread28image_key_for_display_source(a2,a3);
  v6 = SUB168(v5,8);
  v3 = SUB168(v5,0);
  if (!v3)
    return 0;
  v1 = v3;
  v4 = __RNvXst_NtNtCs8Mbv00yxnRz_4core3str7patternReNtB5_7Pattern15is_contained_in(&v3[2],v6,a0,a1);
  v2 = *v3;
  *v3 = v2 + -1;
  LORelease();
  if (v2 != 1)
    return v4;
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&v1);
  return v4;
}
