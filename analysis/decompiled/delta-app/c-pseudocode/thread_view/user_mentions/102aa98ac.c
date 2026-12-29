// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::user_mentions::join_names
// Address: 0x102aa98ac; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8IpwkmZUuEM_11thread_view13user_mentions10join_names(unsigned long a0,long a1,long a2) // return-dupe
{
  long v1; // x9
  long v2; // stack - 0x60 | x1 | x8
  long v3; // stack - 0x58 | x1 | x8
  long *v4; // sp | stack - 0x40 | x20
  unsigned long v5; // stack - 0x50
  void *v6; // stack - 0x38
  long *v7; // sp | stack - 0x30 | x9
  void *v8; // stack - 0x28
  
  v1 = a2 + -1;
  if (!v1) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,a1); // tail-call
    return;
  }
  v4 = &v2;
  if (a2 == 2) {
    v3 = a1 + 0x18;
    v6 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v7 = &v3;
    v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
    v2 = a1;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10939cbd8,&v4);
    return;
  }
  v2 = a1 + v1 * 0x18;
  __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECs8IpwkmZUuEM_11thread_view(&v3,a1,v1,", Only the thread\'s owner can grant access. Land Changes From This ThreadCreates a subthread that runs your project\'s land skill./reviewStart ReviewCreates a subthread that walks through the changes.index not founda sequencehistory_idtimeline_idGitObjectIdscommitsblobsthread_view::ToggleModelSelectorFragmentIdinsertion_idoffsetTimelineIdHistoryVersionScratchStartbuffer_idEndfragment_idHistoryIddestination and source slices have different lengthsthread_view::ConfigureModelProvidersSealedIntervalKeystartseal_idinterval_indexa Display implementation returned an error unexpectedlyRepositoryDeltaVersionErrorDiffAnchorkeyOrderedMapKeykey_bytesLastEntryKeythread_view::CycleFavoriteModelsPoisonError..InsertionIdis_base",2);
  v6 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v8 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
  v4 = &v3;
  v7 = &v2;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x10939cbe1,&v4);
  if (!v3)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v3,1);
  return;
}
