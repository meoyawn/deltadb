// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_records::HistoryRecordChannels>::receiver
// Address: 0x1062f06e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCs3D23YHuNlAj_7deltadb15history_recordsNtB2_21HistoryRecordChannels8receiver(mut a0: *mut [u8; 16], mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: *mut [u8; 16])
{
  let mut v1: u64; // x10
  let mut v2: u64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x78 | stack - 0x80
  let mut v5: u64; // stack - 0x88 | x24
  let mut v6: u64; // stack - 0x88 | x24
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut struct_2; // tmp_stxn | x0
  let mut v9: i64; // x12 | x9
  let mut v10: i64; // x22
  let mut v11: u64; // stack - 0x80 | x1 | x21
  let mut v12: u64; // stack - 0x78 | x2 | x20
  let mut v13: u64; // stack - 0x70 | stack - 0x88 | x24 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x68
  let mut v15: [u8; 16]; // q1 | stack - 0x58
  let mut v16: u8; // stack - 0x48
  
  __RINvNtCs5msrwDcjMdD_5watch8snapshot7channeluECs3D23YHuNlAj_7deltadb(&mut v6);
  v5 = v6;
  v4._8_8_ = v12;
  v4._0_8_ = v11;
  *a0 = v4._0_16_;
  *(a0[1] as *mut u64) = v13;
  v10 = *a1;
  if v10 != 0 {
    v9 = *((v10 + 0x20) as *mut u64);
    loop {
      if 0 <= v9 {
        v6 = 0; // return-dupe
        v13 = v5;
        v14._0_16_ = *a4;
        v15._0_16_ = a4[1];
        v16 = 1;
        v11 = a2;
        v12 = a3;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_history_record_notification_task_is_runningcapacity_must_be_positiveassertion_failed__k____self_len__called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v6,0x10994d4e0,0x10994d3e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if (v9 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCreateScratchBufferScratchBufferEditCreateRegisterRegisterSetCreateMapMapInsertMapRemoveCreateWorktreeWorktreeUpdateWorktreeResetWorktreeSetHeadSetSerializedVersionCreateTimelineWorktreeSetMergeBaseWorktreeSetRemoteBranchWorktreeSetMergeBaseV2BufferSealMergeWorktreeWorktreeCommitWorktreeSetGitVersionWorktreeRefreshMergeBaseUnknownEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finisheda_newly_constructed_mount_owns_its_error_streamrepository_index_exceeds_SQLite_integer_rangeINSERT_OR_REPLACE_INTO_app_repositories_n__________id__repository_index__state__n_________VALUES__________SELECT_id__repository_index__state_n_________FROM_app_repositories_n_________ORDER_BY_repository_indexidinvalid_app_repositories_idinvalid_repository_indexstateCREATE_TABLE_IF_NOT_EXISTS_app_repositories___n____________id_BLOB_PRIMARY_KEY__n____________repository_index_INTEGER_NOT_NULL__n____________state_BLOB_NOT_NULL_n_________SELECT_1_n_____________FROM_sqlite_master_n_____________WHERE_type____table__AND_name____app_repositories_github_com_,0x46,0x109946910);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // return-dupe
        v6 = 0;
        v13 = v5;
        v14._0_16_ = *a4;
        v15._0_16_ = a4[1];
        v16 = 1;
        v11 = a2;
        v12 = a3;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_history_record_notification_task_is_runningcapacity_must_be_positiveassertion_failed__k____self_len__called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v6,0x10994d4e0,0x10994d3e0);
      }
      v1 = v9 + 1;
      v2 = *((v10 + 0x20) as *mut u64);
      v3 = v2 != v9;
      v9 = v2;
      if !(v3) {
        break;
      }
    }
    *((v10 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut struct_2;
    if v8 != core::ptr::null_mut__ {
      (*v8).field_0x0 = 0;
      (*v8).field_0x8 = a2;
      (*v8).field_0x10 = a3;
      (*v8).field_0x18 = v6;
      v4._0_16_ = a4[1];
      *((*v8).field_0x20 as *mut [u8; 16]) = *a4;
      *(&mut (*v8).field_0x20[0x10] as *mut [u8; 16]) = v4._0_16_;
      (*v8).field_0x40 = 0;
      LOAcquire();
      v7 = *((v10 + 0x10) as *mut i64);
      *((v10 + 0x10) as *mut i64) = v8 as i64;
      LORelease();
      *((v7 + 0x40) as *mut *mut struct_2) = v8;
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v10 + 0x30); // tail-call
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  v6 = 0;
  v13 = v5;
  v14._0_16_ = *a4;
  v15._0_16_ = a4[1];
  v16 = 1;
  v11 = a2;
  v12 = a3;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_history_record_notification_task_is_runningcapacity_must_be_positiveassertion_failed__k____self_len__called__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_state_,0x2b,&mut v6,0x10994d4e0,0x10994d3e0);
}
