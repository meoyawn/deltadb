// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_tags::StoredThreadTags>::tag_ids_for_thread
// Address: 0x101da2d74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsf6Ugp14WWaS_9delta_app11thread_tagsNtB5_16StoredThreadTags18tag_ids_for_thread(mut a0: *mut (), mut a1: u64) -> [u8; 16]
{
  let mut v1: i64; // stack - 0x30 | x8
  let mut v2: i64; // stack - 0x28 | x8
  let mut v3: i64; // stack - 0x18 | x9
  
  if *((a0 as i64 + 0x18) as *mut i64) == 0 {
    return ZEXT816(1);
  }
  __RINvMs_NtNtNtCshxvaOLs88l5_5alloc11collections5btree6searchINtNtB7_4node7NodeRefNtNtBY_6marker3MutNtCsd3o7nXBhynO_6thread8ThreadIdINtNtBb_3vec3VecNtNtCsf6Ugp14WWaS_9delta_app11thread_tags5TagIdENtB1i_14LeafOrInternalE11search_treeB1y_EB2o_(&mut v1,*((a0 as i64 + 0x18) as *mut i64),*((a0 as i64 + 0x20) as *mut u64),a1);
  if v1 == 1 {
    return ZEXT816(1);
  }
  return *((v2 + v3 * 0x18 + 0x220) as *mut [u8; 16]);
}
