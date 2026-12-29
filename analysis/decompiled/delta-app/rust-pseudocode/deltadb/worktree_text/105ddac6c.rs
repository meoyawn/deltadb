// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::worktree_text::append_merge_marker
// Address: 0x105ddac6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text19append_merge_marker(mut a0: u8, mut a1: *mut i64, mut a2: *mut i64)
{
  let mut v1: *mut u8; // x8
  let mut v2: i64; // x21
  
  *a1 = *a1 + *((a0 as u64 * 8 + 0x1091ddd20) as *mut i64);
  v2 = a2[2];
  if v2 == *a2 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1V_5delta12LocalDeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(a2);
  }
  v1 = (a2[1] + v2 * 0x48) as *mut u8;
  *v1 = 0xff;
  *(&mut v1[8] as *mut u64) = 0;
  v1[0x10] = a0;
  v1[0x40] = 2;
  a2[2] = v2 + 1;
  return;
}
