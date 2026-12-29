// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::user_mentions::join_names
// Address: 0x102aa98ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view13user_mentions10join_names(mut a0: u64, mut a1: i64, mut a2: i64) // return-dupe
{
  let mut v1: i64; // x9
  let mut v2: i64; // stack - 0x60 | x1 | x8
  let mut v3: i64; // stack - 0x58 | x1 | x8
  let mut v4: *mut i64; // sp | stack - 0x40 | x20
  let mut v5: u64; // stack - 0x50
  let mut v6: *mut *const (); // stack - 0x38
  let mut v7: *mut i64; // sp | stack - 0x30 | x9
  let mut v8: *mut *const (); // stack - 0x28
  
  v1 = a2 + -1;
  if v1 == 0 {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1); // tail-call
    return;
  }
  v4 = &mut v2;
  if a2 == 2 {
    v3 = a1 + 0x18;
    v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v7 = &mut v3;
    v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v2 = a1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10939cbd8,&mut v4);
    return;
  }
  v2 = a1 + v1 * 0x18;
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8IpwkmZUuEM_11thread_view(&mut v3,a1,v1,___Only_the_thread_s_owner_can_grant_access__Land_Changes_From_This_ThreadCreates_a_subthread_that_runs_your_project_s_land_skill__reviewStart_ReviewCreates_a_subthread_that_walks_through_the_changes_index_not_founda_sequencehistory_idtimeline_idGitObjectIdscommitsblobsthread_view::ToggleModelSelectorFragmentIdinsertion_idoffsetTimelineIdHistoryVersionScratchStartbuffer_idEndfragment_idHistoryIddestination_and_source_slices_have_different_lengthsthread_view::ConfigureModelProvidersSealedIntervalKeystartseal_idinterval_indexa_Display_implementation_returned_an_error_unexpectedlyRepositoryDeltaVersionErrorDiffAnchorkeyOrderedMapKeykey_bytesLastEntryKeythread_view::CycleFavoriteModelsPoisonError__InsertionIdis_base_,2);
  v6 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
  v4 = &mut v3;
  v7 = &mut v2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10939cbe1,&mut v4);
  if v3 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3,1);
  return;
}
