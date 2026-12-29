// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x1000145bc

unsigned int __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(unsigned long a0,unsigned long a1,int a2,unsigned long a3) // return-dupe
{
  char v1 [16]; // q0 | q1 | stack - 0x100 | stack - 0x198 | stack - 0x1a0 | stack - 0xa0
  char v2 [16]; // q0 | stack - 0x190 | stack - 0x80 | stack - 0x88
  long v3; // stack - 0x250 | x22
  long v4; // stack - 0x240 | x1
  char v5 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1b0 | stack - 0x208 | stack - 0x210 | stack - 0xa8 | stack - 0xb0 | x0 | x19 | x8 | x9
  char v6 [16]; // q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x1b0 | stack - 0xb0 | x8
  long v7; // stack - 0x150 | stack - 0x228 | x23 | x9
  long v8 [2]; // stack - 0x130 | stack - 0x228 | x23 | x9
  unsigned long v9; // stack - 0x140 | stack - 0x238 | x8
  char v10 [16]; // stack - 0x120 | stack - 0x218 | w12
  char v11 [16]; // q0 | stack - 0x158 | stack - 0x160 | stack - 0x248 | stack - 0x250 | x20 | x22 | x3 | x8
  char v12 [16]; // d0 | q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1c0 | stack - 0x1c8 | stack - 0xa8 | x19 | x8
  long v13; // q1 | stack - 0x1d8 | x0
  unsigned long v14; // stack - 0x1c8
  unsigned long v15; // stack - 0x210
  long v16; // q0 | q1 | stack - 0x178 | stack - 0x78 | stack - 0xd8
  int v17; // w0
  long *v18; // x0 | x21
  unsigned int *v19; // x0
  long v20; // stack - 0x108 | stack - 0xa8 | stack - 0xb0 | x0 | x19 | x8 | x9
  unsigned long v21; // x0
  unsigned long v22; // stack - 0x158 | stack - 0x160 | x8
  long v23; // x8
  char *v24; // x21
  long v25; // stack - 0x130 | stack - 0x228 | x23 | x9
  unsigned __int128 v26; // x1:x0
  unsigned long v27; // stack - 0x248
  unsigned long v28; // stack - 0x238 | x8
  unsigned long v29; // stack - 0x230 | x11
  long v30; // stack - 0x228 | x23 | x9
  unsigned long v31; // stack - 0x148 | stack - 0x220 | x10 | x8
  char v32; // stack - 0x218 | w12
  unsigned char v33; // stack - 0x217
  unsigned long v34; // stack - 0x208
  unsigned long v35; // stack - 0x200
  unsigned long v36; // stack - 0x1f8
  unsigned long v37; // d0 | stack - 0x1f0
  char v38 [16]; // d1 | q0 | q1 | ram 0x10075d3e8 | stack - 0x1e8
  long v39; // stack - 0x1d0 | x1 | x8
  unsigned int *v40; // stack - 0x1c0 | x0
  unsigned long v41; // stack - 0x1b8 | x8
  unsigned long v42; // d1 | stack - 0x1a0 | stack - 0x1b8 | stack - 0x98 | x8
  unsigned long v43; // q1 | stack - 0x198 | stack - 0x90
  char v44 [16]; // d1 | q1 | stack - 0x180 | stack - 0x70 | stack - 0x78
  long v45; // stack - 0x170 | stack - 0x68 | x8 | x9
  unsigned long v46; // stack - 0x148 | stack - 0x220 | x10 | x8
  unsigned long v47; // stack - 0x138 | stack - 0x230 | x11
  char v48 [16]; // d0 | q0 | stack - 0x88 | stack - 0x90 | stack - 0xf0
  unsigned long v49; // d0 | d1 | stack - 0x180 | stack - 0x80 | stack - 0xe0
  long v50; // d0 | d1 | stack - 0x170 | stack - 0x70 | stack - 0xd0 | x9
  long v51; // q0 | q1 | stack - 0x68 | stack - 0xc8 | x1
  unsigned long v52; // d0 | d1 | stack - 0x60 | stack - 0xc0
  unsigned long v53; // q0 | q1 | stack - 0x58 | stack - 0xb8
  char v54 [16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x1a8 | stack - 0x1f8 | stack - 0x200 | stack - 0xa0
  unsigned long v55; // d0 | q1 | stack - 0x1f0 | stack - 0x90 | stack - 0xf0
  unsigned long v56; // q0 | stack - 0x1e8 | stack - 0x88 | stack - 0xe8
  unsigned long v57; // d0 | d1 | stack - 0x1e0 | stack - 0x80 | stack - 0xe0
  long v58; // q0 | q1 | stack - 0x1d8 | stack - 0x78 | stack - 0xd8
  long v59; // d0 | d1 | stack - 0x1d0 | stack - 0x70 | stack - 0xd0 | x8
  long v60; // q0 | q1 | stack - 0x68 | stack - 0xc8 | x8
  unsigned long v61; // d0 | d1 | stack - 0x60 | stack - 0xc0
  unsigned long v62; // q0 | q1 | stack - 0x58 | stack - 0xb8
  
  __RNvMs3_Cs40CL2fjZNU_5deltaNtB5_14CommandFailure10from_error(&v3,a0);
  *(unsigned long *)&v5[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  *(unsigned long *)v5 = (unsigned long)&v4;
  __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10072bd7e,v5);
  if ((!a2) || (a1 == 4)) goto label_1000149c8;
  v18 = (long *)(*dat_1007dee38)();
  if (*(char *)&v18[2] != '\x01') { // branch-flip
    v26 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v39 = SUB168(v26,8);
    v13 = SUB168(v26,0);
    v18[1] = v39;
    *(char *)&v18[2] = 1;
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
  memcpy(&v38,&dat_10075d3e8,0x10);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v19 = (unsigned int *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1);
  if (!v19) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
    v20 = v23;
    goto label_100014ac4;
  }
  *(char *)&v19[1] = 0x72;
  *v19 = 0x6f727265;
  v14 = 5;
  v40 = v19;
  v41 = 5;
  if (3 <= a1 - 1) { // branch-flip
    v25 = 0;
    v7 = v30;
  }
  else {
    v31 = *(unsigned long *)(v33 * 8UL + 0x10067e628);
    v7 = *(long *)(v33 * 8UL + 0x10075d7c0);
    v25 = v30;
  }
  v9 = v28;
  v47 = v29;
  v10[0] = v32;
  *(unsigned long *)&v11[8] = v27;
  *(unsigned long *)v11 = v3;
  v20 = 3;
  if (v25)
    v20 = 4;
  v46 = v31;
  v8[0] = v25;
  __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB4_10SerializerNtNtCslyhr8wrNgdB_10serde_core3ser10Serializer16serialize_struct(v5,"ErrorDocumentreasonmessageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xd,v3 + v20);
  v20 = *(unsigned long *)&v5[8];
  if (*(unsigned long *)v5 == -2) goto label_100014ac4;
  v49 = v57;
  v16 = v58;
  v50 = v59;
  v51 = v60;
  v52 = v61;
  v53 = v62;
  *(unsigned long *)&v48[8] = v56;
  *(unsigned long *)v48 = v55;
  memcpy(&v1,&v54,0x10);
  v24 = v6;
  memcpy(&v6,&v5,0x10);
  v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldReECs40CL2fjZNU_5delta(v6,"code\r",4,&v7);
  if (((v20) || ((((v25 && (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldINtNtCs8Mbv00yxnRz_4core6option6OptionReEECs40CL2fjZNU_5delta(v6,"reasonmessageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",6,v8), v20)) || (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldReECs40CL2fjZNU_5delta(v6,"messageretryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",7,&v9), v20)) || (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldbECs40CL2fjZNU_5delta(v6,"retryableretry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",9,v10), v20)))) || ((v3 && (v20 = __RINvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB6_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct15serialize_fieldINtNtCs8Mbv00yxnRz_4core6option6OptionyEECs40CL2fjZNU_5delta(v6,"retry_after_mscancelled\n}{credential input must be a JSON object with user_id and access_tokenthe following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0xe,v11), v20)))) {
label_100014a30:
    if (*(unsigned long *)v6 != -1) { // branch-flip
      __RINvMsa_NtCsftEwoegLXVZ_9hashbrown3rawNtB6_13RawTableInner16drop_inner_tablejNtNtNtNtCs1ndTrUC6f4R_14allocator_api26stable5alloc6global6GlobalECs40CL2fjZNU_5delta(&v1[8],&v16,8,8);
      __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtNtB7_6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs40CL2fjZNU_5delta(v6);
      if (*(unsigned long *)v6)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&v6[8],*(unsigned long *)v6 * 0x68,8);
      if ((v51 != -1) && (v51))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v51,1);
    }
    else if (*(unsigned long *)&v6[8] != -1)
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(&v24[8]);
label_100014ac4:
    while( true ) {
      *(unsigned long *)v5 = v20;
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("called `Result::unwrap()` on an `Err` valueinvalid_recordinvalid_pathsequence_gapnot_visibleinvalid_referencedata_missingcheckout_conflictorganization_requiredremotestoragewatch_overflowwatch_resetthread_gonesession_endednot_sharedunsupported_thread_versionidentity_mismatchremote_refusedcheckout_inactiveunreadable_historyconcurrent_changehistory_resetreload_requiredworktree_merge_identity_mismatchworktree_same_timelineinvalid_worktree_versionworktree_merge_failedinvalid_worktree_referenceinvalid_worktree_timelineambiguous_worktree_timelinenot_git_repositoryworktree_not_visibleworktree_data_missingworktree_conflictworktree_binding_not_foundworktree_directory_missingworktree_directory_changedworktree_directory_divergedworktree_directory_in_useworktree_owner_not_runningworktree_checkout_inactiveworktree_unsupportedworktree_remote_failedworktree_sync_failedworktree_storage_failedauthentication_requiredwrong_accountdisplay_unavailableopen_failedwindowed_owner_runningno_active_databasedifferent_databasecommand_failedauth_busyunknown_logininvalid_credentialscredential_store_unavailablecloud_request_failedsession_failedaccess_deniedlogin_failedlogin_timed_outorganization_not_memberno_current_organizationorganization_persistence_failedinvalid_organization_nameorganization_creation_failedorganization_session_changedorganization_invitations_unavailableorganization_invitation_forbiddenorganization_invitation_request_failed",0x2b,v5,0x10075d570,0x10075d3c0);
label_100014aec:
      v20 = (long)*(unsigned long *)&v12[8];
    }
  }
  v55 = *(unsigned long *)v48;
  v56 = *(unsigned long *)&v48[8];
  v57 = v49;
  v58 = v16;
  v59 = v50;
  v60 = v51;
  v61 = v52;
  v62 = v53;
  memcpy(&v5,&v6,0x10);
  memcpy(&v54,&v1,0x10);
  __RNvXs6_NtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_12SerializeMapNtNtCslyhr8wrNgdB_10serde_core3ser15SerializeStruct3end(v12,v5);
  if (*(unsigned long *)v12 == -1) goto label_100014aec;
  v24 = v5;
  v49 = *(unsigned long *)v44;
  v16 = *(unsigned long *)&v44[8];
  v50 = v45;
  *(unsigned long *)&v1[8] = v43;
  *(unsigned long *)v1 = v42;
  memcpy(&v6,&v12,0x10);
  v21 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v13,&v14);
  *(unsigned long *)v12 = v14;
  *(unsigned int **)&v12[8] = v40;
  v42 = v41;
  __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCs40CL2fjZNU_5delta(v5,&v15,v21,v12,v6);
  *(unsigned long *)v12 = *(unsigned long *)&v5[8];
  *(unsigned long *)&v12[8] = (unsigned int *)*(unsigned long *)v54;
  v42 = *(unsigned long *)&v54[8];
  v43 = v55;
  *(unsigned long *)&v2[8] = v57;
  *(unsigned long *)v2 = v56;
  *(unsigned long *)&v44[8] = v59;
  *(unsigned long *)v44 = v58;
  v45 = v60;
  if (*(unsigned long *)&v5[8] != -1)
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v12);
  v55 = v37;
  v56 = *(unsigned long *)v38;
  v57 = *(unsigned long *)&v38[8];
  v58 = v13;
  v59 = v39;
  *(unsigned long *)&v5[8] = v34;
  *(unsigned long *)v5 = v15;
  *(unsigned long *)&v54[8] = v36;
  *(unsigned long *)v54 = v35;
  if (a1 != 2) { // branch-flip
    *(unsigned long *)&v12[8] = (unsigned int *)__RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v12 = (unsigned long)v5;
    *(unsigned long *)&v11[8] = 0;
    *(unsigned long *)v11 = a3;
    v17 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10075f158,0x10067eb20,v12);
    v22 = *(unsigned long *)&v11[8];
    if (v17) goto label_100014960;
label_1000148f8:
    v22 = 0;
    if (*(unsigned long *)&v11[8]) {
      if ((2 <= (*(unsigned long *)&v11[8] & 3) - 2) && (*(unsigned long *)&v11[8] & 3)) {
        *(unsigned long *)&v6[8] = *(unsigned long *)&v11[8] - 1;
        v6[0] = 3;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6[8]);
      }
      v22 = 0;
    }
  }
  else {
    *(unsigned long *)&v12[8] = (unsigned int *)__RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v12 = (unsigned long)v5;
    *(unsigned long *)&v11[8] = 0;
    *(unsigned long *)v11 = a3;
    v17 = __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v11,0x10075f158,0x10072bd8a,v12);
    v22 = *(unsigned long *)&v11[8];
    if (!v17) goto label_1000148f8;
label_100014960:
    if (!v22) {
      v20 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("a formatting trait implementation returned an error when the underlying stream did notfailed to fill whole buffer",0xad,0x10075f188);
      goto label_100014a30;
    }
  }
  if (v22) {
    *(unsigned long *)v11 = v22;
    *(unsigned long *)&v6[8] = (unsigned long)__RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
    *(unsigned long *)v6 = (unsigned long)v11;
    __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067ae53,v6);
    if ((2 <= (*(unsigned long *)v11 & 3) - 2) && (*(unsigned long *)v11 & 3)) {
      *(unsigned long *)&v6[8] = *(unsigned long *)v11 - 1;
      v6[0] = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&v6[8]);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECs40CL2fjZNU_5delta(v5);
label_1000149c8:
  if (v4)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28,v4,1);
  if (2 > a1)
    return 2;
  return 1;
}