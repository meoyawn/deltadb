// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::worktree_text::append_merge_marker
// Address: 0x105ddac6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(unsigned char a0,long *a1,long *a2)
{
  char *v1; // x8
  long v2; // x21
  
  *a1 = *a1 + *(long *)(a0 * 8UL + 0x1091ddd20);
  v2 = a2[2];
  if (v2 == *a2)
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(a2);
  v1 = (char *)(a2[1] + v2 * 0x48);
  *v1 = 0xff;
  *(unsigned long *)&v1[8] = 0;
  v1[0x10] = a0;
  v1[0x40] = 2;
  a2[2] = v2 + 1;
  return;
}
