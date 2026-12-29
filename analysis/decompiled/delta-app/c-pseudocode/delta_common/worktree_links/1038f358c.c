// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::worktree_links::WorktreeLinkPosition>::reveal_in_editor
// Address: 0x1038f358c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs3_NtCs5yj3heXl1W2_12delta_common14worktree_linksNtB5_20WorktreeLinkPosition16reveal_in_editor(unsigned long a0,unsigned long a1,unsigned long a2)
{
  unsigned long v1; // stack - 0x38 | x0
  unsigned char v2; // stack - 0x29 | w8
  unsigned long *v3; // stack - 0x28 | x9
  unsigned long v4; // stack - 0x20 | x1
  unsigned char *v5; // stack - 0x18 | x9
  
  v2 = 0;
  v3 = &v1;
  v5 = &v2;
  v1 = a0;
  v4 = a1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,a1,"editor6::Editordelta_common::notifications::Notifications",0xf,&v3,0x109751460);
  if (v2 & 1)
    return;
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109751420); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
