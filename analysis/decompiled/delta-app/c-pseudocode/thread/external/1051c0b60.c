// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::external::tool_call::ExternalToolCallState>::name
// Address: 0x1051c0b60; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMNtNtCsd3o7nXBhynO_6thread8external9tool_callNtB2_21ExternalToolCallState4name(void)
{
  char v1 [16]; // x1:x0
  void *v2; // pc
  long v3; // tmp_ldxn | x8
  long *v4; // x8
  
  *(unsigned __int128 *)v1 = __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisterINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCshxvaOLs88l5_5alloc4sync3ArceEEE4readCsd3o7nXBhynO_6thread();
  v4 = *(long **)*SUB168(*(unsigned __int128 *)v1,0);
  if (!v4) {
    *(unsigned long *)&v1[8] = 0;
    *(unsigned long *)v1 = SUB168(*(unsigned __int128 *)v1,8);
    return *(unsigned __int128 *)v1 << 0x40;
  }
  v3 = *v4;
  *v4 = v3 + 1;
  if (0 <= v3)
    return *SUB168(*(unsigned __int128 *)v1,0);
  v2 = (void *)SoftwareBreakpoint(1,0x1051c0ba4); // jump-as-call
  return (*v2)();
}
