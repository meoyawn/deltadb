// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::sender_drafts::Relocation>::capture
// Address: 0x1051c0d08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCsd3o7nXBhynO_6thread13sender_draftsNtB5_10Relocation7capture(struct_102 *a0,unsigned long *a1,unsigned char *a2)
{
  char v1 [48]; // stack - 0x60
  unsigned long v2; // x1
  unsigned char v3; // w9
  unsigned __int128 v4; // x1:x0
  
  v4 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(*a1);
  v2 = SUB168(v4,8);
  if ((SUB168(v4,0) == 1 && (unsigned long)a1[1] <= v2) && v2 <= (unsigned long)a1[2]) {
    v3 = *a2;
    if ((v3) && (v3 != 1))
      v3 = a2[1];
    a0->field_0x0 = v2 - a1[1];
    a0->field_0x8 = v3 & 1;
    return;
  }
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v1);
  a0->field_0x0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread("an anchor inside a moved draft no longer resolves within it",0x3b,v1);
  a0->field_0x8 = 2;
  return;
}
