// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::thread_tags::StoredThreadTags>::tag_ids_for_thread
// Address: 0x101da2d74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMs1_NtCsf6Ugp14WWaS_9delta_app11thread_tagsNtB5_16StoredThreadTags18tag_ids_for_thread(void *a0,unsigned long a1)
{
  long v1; // stack - 0x30 | x8
  long v2; // stack - 0x28 | x8
  long v3; // stack - 0x18 | x9
  
  if (!((long *)a0)[3])
    return ZEXT816(1);
  __RINvMs_NtNtNtCshxvaOLs88l5_5alloc11collections5btree6searchINtNtB7_4node7NodeRefNtNtBY_6marker3MutNtCsd3o7nXBhynO_6thread8ThreadIdINtNtBb_3vec3VecNtNtCsf6Ugp14WWaS_9delta_app11thread_tags5TagIdENtB1i_14LeafOrInternalE11search_treeB1y_EB2o_(&v1,((long *)a0)[3],((unsigned long *)a0)[4],a1);
  if (v1 == 1)
    return ZEXT816(1);
  return *(char (*)[16])(v2 + v3 * 0x18 + 0x220);
}
