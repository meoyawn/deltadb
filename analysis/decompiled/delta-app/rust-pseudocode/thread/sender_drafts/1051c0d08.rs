// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::sender_drafts::Relocation>::capture
// Address: 0x1051c0d08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCsd3o7nXBhynO_6thread13sender_draftsNtB5_10Relocation7capture(mut a0: *mut struct_102, mut a1: *mut u64, mut a2: *mut u8)
{
  let mut v1: [u8; 48]; // stack - 0x60
  let mut v2: u64; // x1
  let mut v3: u8; // w9
  let mut v4: [u8; 16]; // x1:x0
  
  v4 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(*a1);
  v2 = SUB168(v4,8);
  if (SUB168(v4,0) == 1 && (a1[1] as u64) <= v2) && v2 <= (a1[2] as u64) {
    v3 = *a2;
    if (v3 != 0 && (v3 != 1)) {
      v3 = a2[1];
    }
    (*a0).field_0x0 = v2 - a1[1];
    (*a0).field_0x8 = v3 & 1;
    return;
  }
  __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v1);
  (*a0).field_0x0 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsd3o7nXBhynO_6thread(_an_anchor_inside_a_moved_draft_no_longer_resolves_within_it_,0x3b,v1);
  (*a0).field_0x8 = 2;
  return;
}
