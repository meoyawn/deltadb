// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::worktree_links::WorktreeLinkPosition>::reveal_in_editor
// Address: 0x1038f358c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs5yj3heXl1W2_12delta_common14worktree_linksNtB5_20WorktreeLinkPosition16reveal_in_editor(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: u64; // stack - 0x38 | x0
  let mut v2: u8; // stack - 0x29 | w8
  let mut v3: *mut u64; // stack - 0x28 | x9
  let mut v4: u64; // stack - 0x20 | x1
  let mut v5: *mut u8; // stack - 0x18 | x9
  
  v2 = 0;
  v3 = &mut v1;
  v5 = &mut v2;
  v1 = a0;
  v4 = a1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,a1,_editor6::Editordelta_common::notifications::Notifications_,0xf,&mut v3,0x109751460);
  if v2 & 1 != 0 {
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109751420); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
