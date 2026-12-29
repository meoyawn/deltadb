// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::settled_subagents::prepare_settled_subagents_table
// Address: 0x105238264; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread17settled_subagents31prepare_settled_subagents_table() -> i64
{
  let mut v1: i64; // stack - 0x30 | x19
  let mut v2: *mut *const (); // pc | x20
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: i64; // stack - 0x28 | x0 | x1
  
  __RNvMsf_NtCs3D23YHuNlAj_7deltadb7storageNtB5_18StorageTransaction7sql_mut(&mut v1);
  if v1 != 0 {
    v2 = *((v4 + 0x40) as *mut *mut *const ());
    v3 = (*v2)(v1,_CREATE_TABLE_IF_NOT_EXISTS_app_settled_subagents___n____________child_TEXT_PRIMARY_KEY_NOT_NULL__n____________thread_id_TEXT_NOT_NULL__n____________version_TEXT_NOT_NULL__n____________last_used_ms_INTEGER_NOT_NULL_n__________WITHOUT_ROWIDSELECT_1_FROM_sqlite_master_WHERE_type____table__AND_name____app_settled_subagents_SELECT_child__thread_id__version__last_used_ms_FROM_app_settled_subagentsINSERT_INTO_app_settled_subagents__child__thread_id__version__last_used_ms__n_________VALUES______________n_________ON_CONFLICT_child__DO_UPDATE_SET_n____________thread_id___excluded_thread_id__n____________version___excluded_version__n____________last_used_ms___excluded_last_used_msUPDATE_app_settled_subagents_SET_last_used_ms___MAX_last_used_ms_____WHERE_child____DELETE_FROM_app_settled_subagents_WHERE_child____SELECT_1_FROM_app_settled_subagents_WHERE_child_____AND_version____DROP_TABLE_IF_EXISTS_app_idle_subagent_checkoutsAssistantUnknownFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_id_,0xe9,8,0);
    v4 = SUB168(v3,8);
    if SUB168(v3,0) != 1 || v4 == 0 {
      v3 = (*v2)(v1,_DROP_TABLE_IF_EXISTS_app_idle_subagent_checkoutsAssistantUnknownFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_id_,0x30,8,0);
      v4 = SUB168(v3,8);
      if SUB168(v3,0) & 1 == 0 {
        v4 = 0;
      }
    }
  }
  return v4;
}
