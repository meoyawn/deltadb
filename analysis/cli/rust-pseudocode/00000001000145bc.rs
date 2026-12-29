// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x00000001000145bc; symbol: delta::report_failure::<std::io::stdio::StdoutLock>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(mut a0: u64, mut a1: u64, mut a2: i32, mut a3: u64) -> u32 // return-dupe
{
  let mut v1: [u8; 16]; // q0 | q1 | stack - 0x100 | stack - 0x198 | stack - 0x1a0 | stack - 0xa0
  let mut v2: [u8; 16]; // q0 | stack - 0x190 | stack - 0x80 | stack - 0x88
  let mut v3: i64; // stack - 0x250 | x22
  let mut v4: i64; // stack - 0x240 | x1
  let mut v5: [u8; 16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1b0 | stack - 0x208 | stack - 0x210 | stack - 0xa8 | stack - 0xb0 | x0 | x19 | x8 | x9
  let mut v6: [u8; 16]; // q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1b0 | stack - 0xb0 | x8
  let mut v7: i64; // stack - 0x150 | stack - 0x228 | x23 | x9
  let mut v8: [i64; 2]; // stack - 0x130 | stack - 0x228 | x23 | x9
  let mut v9: u64; // stack - 0x140 | stack - 0x238 | x8
  let mut v10: [u8; 16]; // stack - 0x120 | stack - 0x218 | w12
  let mut v11: [u8; 16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x248 | stack - 0x250 | x20 | x22 | x3 | x8
  let mut v12: [u8; 16]; // d0 | q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xa8 | x19 | x8
  let mut v13: i64; // q1 | stack - 0x1d8 | x0
  let mut v14: u64; // stack - 0x1c8
  let mut v15: u64; // stack - 0x210
  let mut v16: i64; // q0 | q1 | stack - 0x178 | stack - 0x78 | stack - 0xd8
  let mut v17: i32; // w0
  let mut v18: *mut i64; // x0 | x21
  let mut v19: *mut u32; // x0
  let mut v20: i64; // stack - 0x108 | stack - 0xa8 | stack - 0xb0 | x0 | x19 | x8 | x9
  let mut v21: u64; // x0
  let mut v22: u64; // stack - 0x158 | stack - 0x160 | x8
  let mut v23: i64; // x8
  let mut v24: *mut u8; // x21
  let mut v25: i64; // stack - 0x130 | stack - 0x228 | x23 | x9
  let mut v26: [u8; 16]; // x1:x0
  let mut v27: u64; // stack - 0x248
  let mut v28: u64; // stack - 0x238 | x8
  let mut v29: u64; // stack - 0x230 | x11
  let mut v30: i64; // stack - 0x228 | x23 | x9
  let mut v31: u64; // stack - 0x148 | stack - 0x220 | x10 | x8
  let mut v32: u8; // stack - 0x218 | w12
  let mut v33: u8; // stack - 0x217
  let mut v34: u64; // stack - 0x208
  let mut v35: u64; // stack - 0x200
  let mut v36: u64; // stack - 0x1f8
  let mut v37: u64; // d0 | stack - 0x1f0
  let mut v38: [u8; 16]; // d1 | q0 | q1 | ram 0x10075d3e8 | stack - 0x1e8
  let mut v39: i64; // stack - 0x1d0 | x1 | x8
  let mut v40: *mut u32; // stack - 0x1c0 | x0
  let mut v41: u64; // stack - 0x1b8 | x8
  let mut v42: u64; // d1 | stack - 0x1a0 | stack - 0x1b8 | stack - 0x98 | x8
  let mut v43: u64; // q1 | stack - 0x198 | stack - 0x90
  let mut v44: [u8; 16]; // d1 | q1 | stack - 0x180 | stack - 0x70 | stack - 0x78
  let mut v45: i64; // stack - 0x170 | stack - 0x68 | x8 | x9
  let mut v46: u64; // stack - 0x148 | stack - 0x220 | x10 | x8
  let mut v47: u64; // stack - 0x138 | stack - 0x230 | x11
  let mut v48: [u8; 16]; // d0 | q0 | stack - 0x88 | stack - 0x90 | stack - 0xf0
  let mut v49: u64; // d0 | d1 | stack - 0x180 | stack - 0x80 | stack - 0xe0
  let mut v50: i64; // d0 | d1 | stack - 0x170 | stack - 0x70 | stack - 0xd0 | x9
  let mut v51: i64; // q0 | q1 | stack - 0x68 | stack - 0xc8 | x1
  let mut v52: u64; // d0 | d1 | stack - 0x60 | stack - 0xc0
  let mut v53: u64; // q0 | q1 | stack - 0x58 | stack - 0xb8
  let mut v54: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x1a8 | stack - 0x1f8 | stack - 0x200 | stack - 0xa0
  let mut v55: u64; // d0 | q1 | stack - 0x1f0 | stack - 0x90 | stack - 0xf0
  let mut v56: u64; // q0 | stack - 0x1e8 | stack - 0x88 | stack - 0xe8
  let mut v57: u64; // d0 | d1 | stack - 0x1e0 | stack - 0x80 | stack - 0xe0
  let mut v58: i64; // q0 | q1 | stack - 0x1d8 | stack - 0x78 | stack - 0xd8
  let mut v59: i64; // d0 | d1 | stack - 0x1d0 | stack - 0x70 | stack - 0xd0 | x8
  let mut v60: i64; // q0 | q1 | stack - 0x68 | stack - 0xc8 | x8
  let mut v61: u64; // d0 | d1 | stack - 0x60 | stack - 0xc0
  let mut v62: u64; // q0 | q1 | stack - 0x58 | stack - 0xb8
  
  __RNvMs3_Cs40CL2fjZNU_5deltaNtB5_14CommandFailure10from_error(&mut v3,a0);
  v5._8_8_ = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as u64;
  v5._0_8_ = &mut v4 as u64;
  __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10072bd7e,v5);
  if (a2 == 0 || (a1 == 4)) {
    /* kuna: unstructured goto to label_1000149c8 */ panic!("kuna: unstructured goto to label_1000149c8");
  }
  v18 = (*dat_1007dee38)() as *mut i64;
  if *(&mut v18[2] as *mut u8) != 0x1 { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v39 = SUB168(v26,8);
    v13 = SUB168(v26,0);
    v18[1] = v39;
    *(&mut v18[2] as *mut u8) = 1;
  }
  else {
    v13 = *v18;
    v39 = v18[1];
  }
  *v18 = v13 + 1;
  v15 = 0;
  v34 = 8;
  v35 = 0;
  v37 = SUB168(dat_10075d3d8,8);
  v36 = SUB168(dat_10075d3d8,0);
  v38._0_16_ = dat_10075d3e8;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
  if v19 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
    v20 = v23;
    /* kuna: unstructured goto to label_100014ac4 */ panic!("kuna: unstructured goto to label_100014ac4");
  }
  *(&mut v19[1] as *mut u8) = 0x72;
  *v19 = 0x6f727265;
  v14 = 5;
  v40 = v19;
  v41 = 5;
  if 3 <= a1 - 1 { // branch-flip
    v25 = 0;
    v7 = v30;
  }
  else {
    v31 = *((v33 as u64 * 8 + 0x10067e628) as *mut u64);
    v7 = *((v33 as u64 * 8 + 0x10075d7c0) as *mut i64);
    v25 = v30;
  }
  v9 = v28;
  v47 = v29;
  v10[0] = v32;
  v11._8_8_ = v27;
  v11._0_8_ = v3;
  v20 = 3;
  if v25 != 0 {
    v20 = 4;
  }
  v46 = v31;
  v8[0] = v25;
  __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB4_10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer16serialize_struct(v5,_ErrorDocumentreasonmessageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xd,v3 + v20);
  v20 = v5._8_8_;
  if v5._0_8_ == -2 {
    /* kuna: unstructured goto to label_100014ac4 */ panic!("kuna: unstructured goto to label_100014ac4");
  }
  v49 = v57;
  v16 = v58;
  v50 = v59;
  v51 = v60;
  v52 = v61;
  v53 = v62;
  v48._8_8_ = v56;
  v48._0_8_ = v55;
  v1._0_16_ = v54._0_16_;
  v24 = v6;
  v6._0_16_ = v5._0_16_;
  v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldReECs40CL2fjZNU_5delta(v6,_code_r_,4,&mut v7);
  if ((v20 != 0 || ((((v25 != 0 && (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldINtNtCs8Mbv00yxnRz_4core6option6OptionReEECs40CL2fjZNU_5delta(v6,_reasonmessageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,6,v8), v20 != 0)) || (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldReECs40CL2fjZNU_5delta(v6,_messageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,7,&mut v9), v20 != 0)) || (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldbECs40CL2fjZNU_5delta(v6,_retryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,9,v10), v20 != 0)))) || ((v3 != 0 && (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldINtNtCs8Mbv00yxnRz_4core6option6OptionyEECs40CL2fjZNU_5delta(v6,_retry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xe,v11), v20 != 0)))) {
// label_100014a30:
    if v6._0_8_ != -1 { // branch-flip
      __RINvMsa_NtCsftEwoegLXVZ_9hashbrown3rawNtB6_13RawTableInner16drop_inner_tablejNtNtNtNtCs1ndTrUC6f4R_14allocator_api26stable5alloc6global6GlobalECs40CL2fjZNU_5delta(&mut v1[8],&mut v16,8,8);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v6);
      if v6._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._8_8_,v6._0_8_ * 0x68,8);
      }
      if (v51 != -1 && (v51 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v51,1);
      }
    }
    else if v6._8_8_ != -1 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&mut v24[8]);
    }
// label_100014ac4:
    loop {
      v5._0_8_ = v20;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed_,0x2b,v5,0x10075d570,0x10075d3c0);
// label_100014aec:
      v20 = v12._8_8_ as i64;
    }
  }
  v55 = v48._0_8_;
  v56 = v48._8_8_;
  v57 = v49;
  v58 = v16;
  v59 = v50;
  v60 = v51;
  v61 = v52;
  v62 = v53;
  v5._0_16_ = v6._0_16_;
  v54._0_16_ = v1._0_16_;
  __RNvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct3end(v12,v5);
  if v12._0_8_ == -1 {
    /* kuna: unstructured goto to label_100014aec */ panic!("kuna: unstructured goto to label_100014aec");
  }
  v24 = v5;
  v49 = v44._0_8_;
  v16 = v44._8_8_;
  v50 = v45;
  v1._8_8_ = v43;
  v1._0_8_ = v42;
  v6._0_16_ = v12._0_16_;
  v21 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&mut v13,&mut v14);
  v12._0_8_ = v14;
  v12._8_8_ = v40;
  v42 = v41;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v5,&mut v15,v21,v12,v6);
  v12._0_8_ = v5._8_8_;
  v12._8_8_ = v54._0_8_ as *mut u32;
  v42 = v54._8_8_;
  v43 = v55;
  v2._8_8_ = v57;
  v2._0_8_ = v56;
  v44._8_8_ = v59;
  v44._0_8_ = v58;
  v45 = v60;
  if v5._8_8_ != -1 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v12);
  }
  v55 = v37;
  v56 = v38._0_8_;
  v57 = v38._8_8_;
  v58 = v13;
  v59 = v39;
  v5._8_8_ = v34;
  v5._0_8_ = v15;
  v54._8_8_ = v36;
  v54._0_8_ = v35;
  if a1 != 2 { // branch-flip
    v12._8_8_ = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut u32;
    v12._0_8_ = v5 as u64;
    v11._8_8_ = 0;
    v11._0_8_ = a3;
    v17 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10075f158,0x10067eb20,v12);
    v22 = v11._8_8_;
    if v17 != 0 {
      /* kuna: unstructured goto to label_100014960 */ panic!("kuna: unstructured goto to label_100014960");
    }
// label_1000148f8:
    v22 = 0;
    if v11._8_8_ != 0 {
      if (2 <= (v11._8_8_ & 3) - 2 && (v11._8_8_ & 3 != 0)) {
        v6._8_8_ = v11._8_8_ - 1;
        v6[0] = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6[8]);
      }
      v22 = 0;
    }
  }
  else {
    v12._8_8_ = __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt as *mut u32;
    v12._0_8_ = v5 as u64;
    v11._8_8_ = 0;
    v11._0_8_ = a3;
    v17 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10075f158,0x10072bd8a,v12);
    v22 = v11._8_8_;
    if v17 == 0 {
      /* kuna: unstructured goto to label_1000148f8 */ panic!("kuna: unstructured goto to label_1000148f8");
    }
// label_100014960:
    if v22 == 0 {
      v20 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_formatting_trait_implementation_returned_an_error_when_the_underlying_stream_did_notfailed_to_fill_whole_buffer_,0xad,0x10075f188);
      /* kuna: unstructured goto to label_100014a30 */ panic!("kuna: unstructured goto to label_100014a30");
    }
  }
  if v22 != 0 {
    v11._0_8_ = v22;
    v6._8_8_ = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt as u64;
    v6._0_8_ = v11 as u64;
    __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067ae53,v6);
    if (2 <= (v11._0_8_ & 3) - 2 && (v11._0_8_ & 3 != 0)) {
      v6._8_8_ = v11._0_8_ - 1;
      v6[0] = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6[8]);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v5);
// label_1000149c8:
  if v4 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v4,1);
  }
  if 2 > a1 {
    return 2;
  }
  return 1;
}
