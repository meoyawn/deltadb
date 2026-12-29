// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004a84f4; symbol: __RINvMs6_CslVgUnQAawMN_9delta_ipcNtB6_8Listener4bindNtNtCs82bWklYMk3w_3std4path7PathBufECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Listener>::bind::<std::path::PathBuf>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs6_CslVgUnQAawMN_9delta_ipcNtB6_8Listener4bindNtNtCs82bWklYMk3w_3std4path7PathBufECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64, mut a1: *mut i64) -> u64
{
  let mut v1: *mut u8; // x0 | x8
  let mut v2: i64; // x19
  let mut v3: i64; // x1
  let mut v4: u8; // stack - 0x68
  let mut v5: i32; // stack - 0x78 | w8
  let mut v6: i32; // stack - 0x74 | stack - 0x7c | w22
  let mut v7: i64; // stack - 0x60 | x24 | x8
  let mut v8: u64; // x0 | x26
  let mut v9: i64; // stack - 0x60 | x0 | x1 | x24
  let mut v10: u64; // x1 | x2
  let mut v11: i64; // x1 | x23
  let mut v12: u64; // x0 | x8
  let mut v13: u64; // x25
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: i32; // stack - 0x74 | w22
  let mut v16: u64; // stack - 0x70 | x8
  let mut v17: u8; // stack - 0x67
  let mut v18: u8; // stack - 0x66
  let mut v19: u8; // stack - 0x65
  let mut v20: i32; // stack - 0x64 | w24
  let mut v21: u64; // stack - 0x58 | x1
  
  v2 = a1[1];
  v11 = a1[2];
  v14 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v2,v11);
  v10 = SUB168(v14,8);
  v1 = __another_process_owns_the_IPC_endpointfile_path_can_t_be_empty_;
  if SUB168(v14,0) != core::ptr::null_mut__ { // branch-flip
    v1 = SUB168(v14,0);
  }
  else {
    v10 = 1;
  }
  v17 = 1;
  v4 = 0xff;
  v18 = 1;
  v8 = __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&mut v4,v1,v10);
  if v8 != 0 {
    *a0 = 0xffffffffffffffff;
    a0[1] = v8;
    v11 = *a1;
    /* kuna: unstructured goto to label_1004a85bc */ panic!("kuna: unstructured goto to label_1004a85bc");
  }
  __RNvCslVgUnQAawMN_9delta_ipc14ownership_path(&mut v4,v2,v11);
  v9 = v7;
  v8 = __RNvCslVgUnQAawMN_9delta_ipc19open_ownership_file(&mut v5,v7,v21);
  if v5 != 1 { // branch-flip
    v6 = v15;
    v3 = CONCAT44(v20,CONCAT13(v19,CONCAT12(v18,CONCAT11(v17,v4))));
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
    }
    v14 = __RNvMs2_NtCs82bWklYMk3w_3std2fsNtB5_4File8try_lock(&mut v6);
    v9 = SUB168(v14,8);
    if SUB168(v14,0) != 1 { // branch-flip
      v8 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs11remove_file(v2,v11);
      if v8 != 0 {
        v13 = v8 & 3;
        if 2 <= v13 { // branch-flip
          if v13 != 2 { // branch-flip
            v12 = v8 >> 0x20;
          }
          else {
            v12 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v8 >> 0x20);
          }
        }
        else if v13 != 0 { // branch-flip
          v12 = *((v8 + 0x1f) as *mut u8) as u64;
        }
        else {
          v12 = *((v8 + 0x10) as *mut u8) as u64;
        }
        if v12 & 0xff != 0 {
          a0[1] = v8;
          /* kuna: unstructured goto to label_1004a8688 */ panic!("kuna: unstructured goto to label_1004a8688");
        }
        if (2 <= v13 - 2 && (v13 != 0)) {
          v7 = v8 - 1;
          v4 = 3;
          __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v7);
        }
      }
      __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net8listenerNtB5_12UnixListener4bindRNtNtBd_4path4PathECs8hsSsqM5tuH_9delta_app(&mut v4,v2,v11);
      if v4 & 1 != 0 { // branch-flip
        *a0 = 0xffffffffffffffff;
        a0[1] = v7;
      }
      else {
        v9 = __RNvCslVgUnQAawMN_9delta_ipc27restrict_socket_permissions(v2,v11);
        if v9 == 0 {
          v8 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(a0,v2,v11);
          *(&mut a0[3] as *mut i32) = v15;
          *((a0 as i64 + 0x1c) as *mut i32) = v20;
          v11 = *a1;
          /* kuna: unstructured goto to label_1004a85bc */ panic!("kuna: unstructured goto to label_1004a85bc");
        }
        *a0 = 0xffffffffffffffff;
        a0[1] = v9;
        close(v20);
      }
    }
    else {
      if v9 == 0 {
        v9 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newReECs82bWklYMk3w_3std(0xd,_another_process_owns_the_IPC_endpointfile_path_can_t_be_empty_,0x25);
      }
      a0[1] = v9;
// label_1004a8688:
      *a0 = 0xffffffffffffffff;
    }
    v8 = (close(v15) as u32) as u64;
  }
  else {
    v11 = CONCAT44(v20,CONCAT13(v19,CONCAT12(v18,CONCAT11(v17,v4))));
    *a0 = 0xffffffffffffffff;
    a0[1] = v16;
    if v11 != 0 {
      v8 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v11,1);
      v11 = *a1;
      /* kuna: unstructured goto to label_1004a85bc */ panic!("kuna: unstructured goto to label_1004a85bc");
    }
  }
  v11 = *a1;
// label_1004a85bc:
  if v11 != 0 {
    v8 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v11,1);
  }
  return v8;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004aefb0; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::send::<delta_ipc::IpcRequest>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app(mut a0: u64, mut a1: i64) -> i64 // return-dupe
{
  let mut v1: u32; // tmp
  let mut v2: u64; // stack - 0x58 | x22
  let mut v3: [u8; 24]; // stack - 0x80
  let mut v4: *mut u64; // stack - 0x68 | x1 | x20 | x8
  let mut v5: *mut *mut u64; // stack - 0x48 | x8
  let mut v6: u64; // stack - 0x40 | stack - 0x58 | w8 | x22
  let mut v7: *mut *const (); // stack - 0x60 | x0 | x19 | x21
  let mut v8: i64; // x0 | x19
  let mut v9: *mut u64; // stack - 0x68 | x1 | x20
  let mut v10: *mut *mut u64; // x20
  let mut v11: *mut *const (); // stack - 0x60 | x0 | x21 | x8
  let mut v12: u64; // stack - 0x58 | x22
  let mut v13: *mut *const (); // stack - 0x50
  let mut v14: *mut *mut *mut u64; // stack - 0x38 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut *const ();
  if v11 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v4 = 0x80 as *mut u64;
  v5 = &mut v4;
  *v11 = 0x7b;
  v12 = 1;
  v6 = CONCAT62(v6._2_6_,0x100);
  v14 = &mut v5;
  v7 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCslVgUnQAawMN_9delta_ipc14StoreSelectionECs8hsSsqM5tuH_9delta_app(&mut v6,_storecommandCurrentBaseDefaultInMemoryDaemonStatusDaemonStopAuthLoginAuthCancelcancelledoperationinternally_tagged_enum_OrganizationResultlistedcurrentorganizationswitchedcreatedrefresh_warninginvitedresultsinternally_tagged_enum_OrganizationInviteResultemailfailed_,5,a1 + 0xa0) as *mut *const ();
  if v7 == core::ptr::null_mut__ {
    if v6 as u8 != 0x1 { // branch-flip
      v7 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs8hsSsqM5tuH_9delta_app(&mut v6,_commandCurrentBaseDefaultInMemoryDaemonStatusDaemonStopAuthLoginAuthCancelcancelledoperationinternally_tagged_enum_OrganizationResultlistedcurrentorganizationswitchedcreatedrefresh_warninginvitedresultsinternally_tagged_enum_OrganizationInviteResultemailfailed_,7,a1) as *mut *const ();
      if v7 == core::ptr::null_mut__ {
        if (v6 & 1 == 0 && (v6._1_1_ != b'\0')) {
          v10 = *v14;
          v9 = v10[2];
          if *v10 == v9 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v10,v9,1,1,1);
            v9 = v10[2];
          }
          *((v10[1] as i64 + v9 as i64) as *mut u8) = 0x7d;
          v10[2] = (v9 as i64 + 1) as *mut u64;
        }
        v2 = v12;
        v7 = v11;
        v9 = v4;
        if v4 != 0xffffffffffffffff as *mut u64 {
          if 0x2010001 <= v12 { // branch-flip
            v6 = v12;
            v4 = &mut v6;
            v11 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            v12 = 0x107750418;
            v13 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x109350e72,&mut v4);
            v8 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x14,v3);
          }
          else {
            v1 = (v12 as u32 & 0xff00ff00) >> 8 | (v12 as u32 & 0xff00ff) << 8;
            v4 = CONCAT44(v4._4_4_,v1 >> 0x10 | v1 << 0x10) as *mut u64;
            v8 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,&mut v4,4);
            if (v8 == 0 && (v8 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,v7,v2), v8 == 0)) {
              if v9 == core::ptr::null_mut__ {
                return 0;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,1);
              return 0;
            }
          }
          if v9 == core::ptr::null_mut__ {
            return v8;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,1);
          return v8;
        }
        return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7); // return-dupe
      }
    }
    else {
      v7 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut *const ();
    }
  }
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v4,1);
    return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7);
  }
  return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004af200; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::send::<delta_ipc::IpcResponse>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(mut a0: u64, mut a1: *mut *mut *mut *mut i64) -> i64 // return-dupe
{
  let mut v1: u16; // tmp
  let mut v2: u32; // tmp
  let mut v3: *mut *mut *mut *mut i64; // stack - 0xc8 | x20 | x8
  let mut v4: *mut *mut *mut *mut *mut i64; // stack - 0xa8 | x21 | x22
  let mut v5: [u8; 24]; // stack - 0xe0
  let mut v6: *mut *mut *mut *mut i64; // stack - 0xc8 | x1 | x20 | x8
  let mut v7: [*mut *mut *mut *mut *mut i64; 3]; // stack - 0xa8 | x20 | x21 | x22 | x8
  let mut v8: *mut *mut *mut *mut i64; // stack - 0x90 | stack - 0xb8 | w8 | x22
  let mut v9: *mut *const (); // stack - 0xc0 | x0 | x21 | x8
  let mut v10: i64; // x0 | x10 | x19 | x8
  let mut v11: *mut u8; // x1
  let mut v12: *mut *mut *mut *mut i64; // stack - 0x90 | stack - 0xb8 | x1 | x22
  let mut v13: *mut *mut *mut i64; // x1
  let mut v14: *mut *mut *mut i64; // x1 | x21 | x8 | x9
  let mut v15: *mut *mut *mut i64; // x20
  let mut v16: *mut *mut *mut *mut *mut i64; // stack - 0x88 | stack - 0xa8 | x20 | x21 | x22
  let mut v17: *mut *const (); // stack - 0xc0 | x0 | x21 | x8
  let mut v18: *mut *mut *mut *mut i64; // stack - 0xb8 | x1 | x22 | x8
  let mut v19: *mut *const (); // stack - 0xb0
  let mut v20: *mut *mut *mut *mut *mut i64; // stack - 0x88 | x21 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut *const ();
  if v17 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v6 = 0x80 as *mut *mut *mut *mut i64;
  v7[0] = &mut v6 as *mut *mut *mut *mut *mut i64;
  v10 = *a1 as i64 + 0x7ffffffffffffff3;
  if *a1 <= (0x800000000000000c as *mut *mut *mut i64) {
    v10 = 5;
  }
  if 3 <= v10 { // branch-flip
    if 5 <= v10 {
      if v10 != 5 { // branch-flip
        *(v17 as *mut u16) = 0x227b;
        v18 = 0x2 as *mut *mut *mut *mut i64;
        __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_ResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_,10);
        if v6 == v18 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
        }
        v4 = v7[0];
        v17[v18 as i64] = 0x22;
        v18 = (v18 as i64 + 1) as *mut *mut *mut *mut i64;
        v12 = v7[0][2];
        if *v7[0] == v12 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
          v12 = v4[2];
        }
        *((v4[1] as i64 + v12 as i64) as *mut u8) = 0x3a;
        v4[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
        v9 = __RINvYQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEENtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRBQ_ECs8hsSsqM5tuH_9delta_app(v7,&mut a1[1]) as *mut *const ();
      }
      else {
        *(v17 as *mut u16) = 0x227b;
        v18 = 0x2 as *mut *mut *mut *mut i64;
        __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_ResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_,6);
        if v6 == v18 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
        }
        v4 = v7[0];
        v17[v18 as i64] = 0x22;
        v18 = (v18 as i64 + 1) as *mut *mut *mut *mut i64;
        v12 = v7[0][2];
        if *v7[0] == v12 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
          v12 = v4[2];
        }
        *((v4[1] as i64 + v12 as i64) as *mut u8) = 0x3a;
        v4[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
        v9 = __RINvXNvCslVgUnQAawMN_9delta_ipcsB_1__NtB5_9IpcResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs8hsSsqM5tuH_9delta_app(a1,v7) as *mut *const ();
      }
      if v9 != core::ptr::null_mut__ {
// label_1004af7a4:
        if v6 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v6,1);
        }
        return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v9); // return-dupe
      }
// label_1004af450:
      v12 = v7[0][2];
      v16 = v7[0];
      if *v7[0] == v12 {
// label_1004af650:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v16,v12,1,1,1);
        v12 = v16[2];
      }
      /* kuna: unstructured goto to label_1004af464 */ panic!("kuna: unstructured goto to label_1004af464");
    }
    if v10 != 3 {
      *(v17 as *mut u16) = 0x227b;
      v18 = 0x2 as *mut *mut *mut *mut i64;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_ErrorResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_,5);
      if v6 == v18 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
      }
      v4 = v7[0];
      v17[v18 as i64] = 0x22;
      v18 = (v18 as i64 + 1) as i64;
      v12 = v7[0][2];
      if *v7[0] == v12 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
        v12 = v4[2];
      }
      *((v4[1] as i64 + v12 as i64) as *mut u8) = 0x3a;
      v4[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
      v14 = a1[1];
      if 0 <= (v14 as i64) {
        v14 = 0x6 as *mut *mut *mut i64;
      }
      v1 = *(&mut (0x10774ec00 as *mut u8)[v14 as i64 * 2] as *mut u16);
      return (*((v1 as u64 * 4 + 0x1004af70c) as *mut *const ()))(); // jump-as-call
    }
    *v17 = 0x22;
    v18 = 0x1 as *mut *mut *mut *mut i64;
    __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_DoneErrorResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_,4);
    if v6 == v18 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
    }
    v17[v18 as i64] = 0x22;
    v12 = (v18 as i64 + 1) as *mut *mut *mut *mut i64;
    v3 = v6;
    v9 = v17;
  }
  else {
    if v10 == 0 {
      v14 = a1[2];
      v15 = a1[3];
      *(v17 as *mut u16) = 0x227b;
      v11 = _OutputStderrLoginUrlDoneErrorResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_;
// label_1004af3a0:
      v18 = 0x2 as *mut *mut *mut *mut i64;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,v11,6);
      if v6 == v18 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
      }
      v4 = v7[0];
      v17[v18 as i64] = 0x22;
      v18 = (v18 as i64 + 1) as *mut *mut *mut *mut i64;
      v12 = v7[0][2];
      if *v7[0] == v12 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
        v12 = v4[2];
      }
      v16 = v7[0];
      *((v4[1] as i64 + v12 as i64) as *mut u8) = 0x3a;
      v4[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
      v12 = v7[0][2];
      if *v7[0] == v12 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
        v12 = v16[2];
      }
      *((v16[1] as i64 + v12 as i64) as *mut u8) = 0x22;
      v16[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(v16,v14,v15);
      v12 = v16[2];
      if *v16 == v12 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v16,v12,1,1,1);
        v12 = v16[2];
      }
      *((v16[1] as i64 + v12 as i64) as *mut u8) = 0x22;
      v16[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
      /* kuna: unstructured goto to label_1004af450 */ panic!("kuna: unstructured goto to label_1004af450");
    }
    if v10 == 1 {
      v14 = a1[2];
      v15 = a1[3];
      *(v17 as *mut u16) = 0x227b;
      v11 = _StderrLoginUrlDoneErrorResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_;
      /* kuna: unstructured goto to label_1004af3a0 */ panic!("kuna: unstructured goto to label_1004af3a0");
    }
    *(v17 as *mut u16) = 0x227b;
    v18 = 0x2 as *mut *mut *mut *mut i64;
    __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_LoginUrlDoneErrorResultResultParttool_use_idtool_namecontentoutputTextImagesignatureToolUseToolResultCompactionSummaryprovider_stateProviderStateprovider_idpayloadrolecachereasoning_detailsdescriptioninputinput_schemause_input_streamingCustomGrammarsyntaxdefinitionlarkregexAnyNoneuser_promptsubagenttool_resultsthread_summarizationthread_context_summarizationcreate_fileedit_fileinline_assistterminal_inline_assistgenerate_git_commit_messageprompt_idintenttoolstool_choicetemperaturethinking_effortspeedcompact_at_tokensmax_output_tokensstandardfastFileOpenDiagnosticstimeline_idfile_inode_idresolved_file_existstext_loadedpending_requesttimeline_syncPendingFileOpenDiagnosticsage_mslive_waiterstotal_joinsincluded_in_current_syncTimelineSyncDiagnosticsstagestage_age_mslast_successful_install_age_msTimelineSyncStageidlequeuedbackground_handlingstorage_evolveremote_historyload_repositoriesload_content_blobsmaterializeawaiting_foreground_installforeground_installtimestamplevelfingerprintextrareleaseenvironmentschema_versionrunomittedtool_idserver_idserver_namescorematched_keywordsnewresumedrestarted_,8);
    if v6 == v18 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
    }
    v4 = v7[0];
    v17[v18 as i64] = 0x22;
    v18 = (v18 as i64 + 1) as *mut *mut *mut *mut i64;
    v12 = v7[0][2];
    if *v7[0] == v12 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
      v12 = v4[2];
    }
    v16 = v7[0];
    *((v4[1] as i64 + v12 as i64) as *mut u8) = 0x3a;
    v4[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
    v12 = v7[0][2];
    if *v7[0] == v12 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7[0],v12,1,1,1);
      v12 = v16[2];
    }
    *((v16[1] as i64 + v12 as i64) as *mut u8) = 0x7b;
    v16[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
    v8 = CONCAT62(v8._2_6_,0x100) as *mut *mut *mut *mut i64;
    v20 = v7 as *mut *mut *mut *mut *mut i64;
    v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v8,_urlwrong_accountAuthAccountaccount_idlogin_,3,&mut a1[1]) as *mut *const ();
    if v9 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1004af7a4 */ panic!("kuna: unstructured goto to label_1004af7a4");
    }
    if v8 as u64 & 1 != 0 { // branch-flip
      __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_code_,0x28,0x109524158);
      v14 = v13;
// label_1004b002c:
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v14,1,1,1);
      v14 = a1[2];
// label_1004af628:
      *((a1[1] as i64 + v14 as i64) as *mut u8) = 0x7d;
      a1[2] = (v14 as i64 + 1) as *mut *mut *mut i64;
    }
    else {
      v16 = v20;
      if v8._1_1_ != b'\0' {
        a1 = *v20;
        v14 = a1[2];
        if *a1 == v14 {
          /* kuna: unstructured goto to label_1004b002c */ panic!("kuna: unstructured goto to label_1004b002c");
        }
        /* kuna: unstructured goto to label_1004af628 */ panic!("kuna: unstructured goto to label_1004af628");
      }
    }
    v16 = *v16 as *mut *mut *mut *mut *mut i64;
    v12 = v16[2];
    if *v16 == v12 {
      /* kuna: unstructured goto to label_1004af650 */ panic!("kuna: unstructured goto to label_1004af650");
    }
// label_1004af464:
    *((v16[1] as i64 + v12 as i64) as *mut u8) = 0x7d;
    v16[2] = (v12 as i64 + 1) as *mut *mut *mut *mut i64;
    v12 = v18;
    v3 = v6;
    v9 = v17;
  }
  v6 = v3;
  v17 = v9;
  if v3 != 0xffffffffffffffff as *mut *mut *mut *mut i64 {
    if 0x2010001 <= v12 { // branch-flip
      v6 = &mut v8 as *mut *mut *mut *mut i64;
      v17 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v18 = 0x107750418 as *mut *mut *mut *mut i64;
      v19 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      v8 = v12;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109350e72,&mut v6);
      v10 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x14,v5);
    }
    else {
      v2 = (v12 as u32 & 0xff00ff00) >> 8 | (v12 as u32 & 0xff00ff) << 8;
      v6._4_4_ = ((v3 as u64) >> 0x20) as u32;
      v6 = CONCAT44(v6._4_4_,v2 >> 0x10 | v2 << 0x10) as *mut *mut *mut *mut i64;
      v10 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,&mut v6,4);
      if (v10 == 0 && (v10 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,v9,v12), v10 == 0)) {
        if v3 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
          return 0;
        }
        return 0;
      }
    }
    if v3 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
    }
    return v10;
  }
  return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v9);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b006c; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::send::<delta_ipc::IpcHandshake>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app(mut a0: u64, mut a1: i64) -> i64 // return-dupe
{
  let mut v1: u32; // tmp
  let mut v2: u64; // stack - 0x58 | x22
  let mut v3: [u8; 24]; // stack - 0x80
  let mut v4: *mut u64; // stack - 0x68 | x1 | x20 | x8
  let mut v5: *mut *mut u64; // stack - 0x48 | x8
  let mut v6: u64; // stack - 0x40 | stack - 0x58 | w8 | x22
  let mut v7: *mut *const (); // stack - 0x60 | x0 | x19 | x21
  let mut v8: i64; // x0 | x19
  let mut v9: *mut u64; // stack - 0x68 | x1 | x20
  let mut v10: *mut *mut u64; // x20
  let mut v11: *mut *const (); // stack - 0x60 | x0 | x21 | x8
  let mut v12: u64; // stack - 0x58 | x22
  let mut v13: *mut *const (); // stack - 0x50
  let mut v14: *mut *mut *mut u64; // stack - 0x38 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut *const ();
  if v11 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v4 = 0x80 as *mut u64;
  v5 = &mut v4;
  *v11 = 0x7b;
  v12 = 1;
  v6 = CONCAT62(v6._2_6_,0x100);
  v14 = &mut v5;
  v7 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryemECs8hsSsqM5tuH_9delta_app(&mut v6,_protocol_versionbuild_commitAcceptedIncompatibleBusyapp_protocol_versionapp_commitmaximum_connections_,0x10,a1 + 0x18) as *mut *const ();
  if v7 == core::ptr::null_mut__ {
    if v6 as u8 != 0x1 { // branch-flip
      v7 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v6,_build_commitAcceptedIncompatibleBusyapp_protocol_versionapp_commitmaximum_connections_,0xc,a1) as *mut *const ();
      if v7 == core::ptr::null_mut__ {
        if (v6 & 1 == 0 && (v6._1_1_ != b'\0')) {
          v10 = *v14;
          v9 = v10[2];
          if *v10 == v9 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v10,v9,1,1,1);
            v9 = v10[2];
          }
          *((v10[1] as i64 + v9 as i64) as *mut u8) = 0x7d;
          v10[2] = (v9 as i64 + 1) as *mut u64;
        }
        v2 = v12;
        v7 = v11;
        v9 = v4;
        if v4 != 0xffffffffffffffff as *mut u64 {
          if 0x2010001 <= v12 { // branch-flip
            v6 = v12;
            v4 = &mut v6;
            v11 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            v12 = 0x107750418;
            v13 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v3,0x109350e72,&mut v4);
            v8 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x14,v3);
          }
          else {
            v1 = (v12 as u32 & 0xff00ff00) >> 8 | (v12 as u32 & 0xff00ff) << 8;
            v4 = CONCAT44(v4._4_4_,v1 >> 0x10 | v1 << 0x10) as *mut u64;
            v8 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,&mut v4,4);
            if (v8 == 0 && (v8 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,v7,v2), v8 == 0)) {
              if v9 == core::ptr::null_mut__ {
                return 0;
              }
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,1);
              return 0;
            }
          }
          if v9 == core::ptr::null_mut__ {
            return v8;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v9,1);
          return v8;
        }
        return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7); // return-dupe
      }
    }
    else {
      v7 = __RNvNtCsiplOEWqr4uH_10serde_json3ser17invalid_raw_value() as *mut *const ();
    }
  }
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v4,1);
    return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7);
  }
  return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v7);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b02bc; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::send::<delta_ipc::IpcHandshakeResponse>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app(mut a0: u64, mut a1: *mut *mut *mut *mut *mut *mut i64) -> i64 // return-dupe
{
  let mut v1: bool; // tmp
  let mut v2: u32; // tmp
  let mut v3: *mut *mut *mut *mut *mut *mut i64; // stack - 0x68 | x20 | x8
  let mut v4: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x48 | x21
  let mut v5: [u8; 24]; // stack - 0x80
  let mut v6: *mut *mut *mut *mut *mut *mut i64; // stack - 0x68 | x1 | x20 | x8
  let mut v7: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x48 | x21 | x8
  let mut v8: *mut *mut *mut *mut *mut *mut i64; // stack - 0x40 | stack - 0x58 | w8 | x22
  let mut v9: *mut *const (); // stack - 0x60 | x0 | x21 | x8
  let mut v10: i64; // x0 | x19
  let mut v11: *mut *mut *mut *mut *mut *mut i64; // stack - 0x40 | stack - 0x58 | x1 | x22
  let mut v12: *mut *mut *mut *mut *mut i64; // x1
  let mut v13: *mut *mut *mut *mut *mut i64; // x1
  let mut v14: *mut *mut *mut *mut *mut i64; // x1
  let mut v15: u64; // x8 | x9
  let mut v16: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x38 | stack - 0x48 | x21
  let mut v17: *mut *const (); // stack - 0x60 | x0 | x21 | x8
  let mut v18: *mut *mut *mut *mut *mut *mut i64; // stack - 0x58 | x1 | x22 | x8
  let mut v19: *mut *const (); // stack - 0x50
  let mut v20: *mut *mut *mut *mut *mut *mut *mut i64; // stack - 0x38 | x21 | x8
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut *const ();
  if v17 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v6 = 0x80 as *mut *mut *mut *mut *mut *mut i64;
  v7 = &mut v6 as *mut *mut *mut *mut *mut *mut *mut i64;
  v15 = *a1 as u64 ^ 0x8000000000000000;
  if 0 <= (*a1 as i64) {
    v15 = 1;
  }
  if v15 != 0 { // branch-flip
    if v15 != 1 { // branch-flip
      *(v17 as *mut u16) = 0x227b;
      v18 = 0x2 as *mut *mut *mut *mut *mut *mut i64;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_Busyapp_protocol_versionapp_commitmaximum_connections_,4);
      if v6 == v18 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
      }
      v16 = v7;
      v17[v18 as i64] = 0x22;
      v18 = (v18 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v11 = v7[2];
      if *v7 == v11 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7,v11,1,1,1);
        v11 = v16[2];
      }
      v4 = v7;
      *((v16[1] as i64 + v11 as i64) as *mut u8) = 0x3a;
      v16[2] = (v11 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v11 = v7[2];
      if *v7 == v11 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7,v11,1,1,1);
        v11 = v4[2];
      }
      *((v4[1] as i64 + v11 as i64) as *mut u8) = 0x7b;
      v4[2] = (v11 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v8 = CONCAT62(v8._2_6_,0x100) as *mut *mut *mut *mut *mut *mut i64;
      v20 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut i64;
      v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryejECs8hsSsqM5tuH_9delta_app(&mut v8,_maximum_connections_,0x13,&mut a1[1]) as *mut *const ();
      v16 = v20;
// label_1004b05d8:
      v20 = v16;
      if v9 == core::ptr::null_mut__ {
        if v8 as u64 & 1 == 0 {
          v8._1_1_ = ((v8 as u64) >> 8) as u8;
          v1 = v8._1_1_ != b'\0';
          if v1 {
            a1 = *v16;
            v12 = a1[2];
            if *a1 == v12 {
              /* kuna: unstructured goto to label_1004b07ac */ panic!("kuna: unstructured goto to label_1004b07ac");
            }
            /* kuna: unstructured goto to label_1004b042c */ panic!("kuna: unstructured goto to label_1004b042c");
          }
          /* kuna: unstructured goto to label_1004b0440 */ panic!("kuna: unstructured goto to label_1004b0440");
        }
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_code_,0x28,0x109524158);
        v12 = v13;
// label_1004b0778:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v12,1,1,1);
        v12 = a1[2];
// label_1004b0454:
        *((a1[1] as i64 + v12 as i64) as *mut u8) = 0x7d;
        a1[2] = (v12 as i64 + 1) as *mut *mut *mut *mut *mut i64;
        v11 = v18;
        v3 = v6;
        v9 = v17;
        /* kuna: unstructured goto to label_1004b04c4 */ panic!("kuna: unstructured goto to label_1004b04c4");
      }
    }
    else {
      *(v17 as *mut u16) = 0x227b;
      v18 = 0x2 as *mut *mut *mut *mut *mut *mut i64;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_IncompatibleBusyapp_protocol_versionapp_commitmaximum_connections_,0xc);
      if v6 == v18 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
      }
      v4 = v7;
      v17[v18 as i64] = 0x22;
      v18 = (v18 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v11 = v7[2];
      if *v7 == v11 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7,v11,1,1,1);
        v11 = v4[2];
      }
      v16 = v7;
      *((v4[1] as i64 + v11 as i64) as *mut u8) = 0x3a;
      v4[2] = (v11 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v11 = v7[2];
      if *v7 == v11 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v7,v11,1,1,1);
        v11 = v16[2];
      }
      *((v16[1] as i64 + v11 as i64) as *mut u8) = 0x7b;
      v16[2] = (v11 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
      v8 = CONCAT62(v8._2_6_,0x100) as *mut *mut *mut *mut *mut *mut i64;
      v20 = &mut v7 as *mut *mut *mut *mut *mut *mut *mut i64;
      v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryemECs8hsSsqM5tuH_9delta_app(&mut v8,_app_protocol_versionapp_commitmaximum_connections_,0x14,&mut a1[3]) as *mut *const ();
      if v9 == core::ptr::null_mut__ {
        if v8 as u8 != 0x1 {
          v9 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryeNtNtBR_6string6StringECs8hsSsqM5tuH_9delta_app(&mut v8,_app_commitmaximum_connections_,10,a1) as *mut *const ();
          v16 = v20;
          /* kuna: unstructured goto to label_1004b05d8 */ panic!("kuna: unstructured goto to label_1004b05d8");
        }
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_code_,0x28,0x10951d4c8);
        v12 = v14;
// label_1004b07ac:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(a1,v12,1,1,1);
        v12 = a1[2];
// label_1004b042c:
        *((a1[1] as i64 + v12 as i64) as *mut u8) = 0x7d;
        a1[2] = (v12 as i64 + 1) as *mut *mut *mut *mut *mut i64;
// label_1004b0440:
        a1 = *v16;
        v12 = a1[2];
        if *a1 == v12 {
          /* kuna: unstructured goto to label_1004b0778 */ panic!("kuna: unstructured goto to label_1004b0778");
        }
        /* kuna: unstructured goto to label_1004b0454 */ panic!("kuna: unstructured goto to label_1004b0454");
      }
    }
    if v6 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v6,1);
    }
  }
  else {
    *v17 = 0x22;
    v18 = 0x1 as *mut *mut *mut *mut *mut *mut i64;
    __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(&mut v6,_AcceptedIncompatibleBusyapp_protocol_versionapp_commitmaximum_connections_,8);
    if v6 == v18 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v6,v18,1,1,1);
    }
    v17[v18 as i64] = 0x22;
    v11 = (v18 as i64 + 1) as *mut *mut *mut *mut *mut *mut i64;
    v3 = v6;
    v9 = v17;
// label_1004b04c4:
    v6 = v3;
    v17 = v9;
    if v3 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut i64 {
      if 0x2010001 <= v11 { // branch-flip
        v6 = &mut v8 as *mut *mut *mut *mut *mut *mut i64;
        v17 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v18 = 0x107750418 as *mut *mut *mut *mut *mut *mut i64;
        v19 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        v8 = v11;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109350e72,&mut v6);
        v10 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x14,v5);
      }
      else {
        v2 = (v11 as u32 & 0xff00ff00) >> 8 | (v11 as u32 & 0xff00ff) << 8;
        v6._4_4_ = ((v3 as u64) >> 0x20) as u32;
        v6 = CONCAT44(v6._4_4_,v2 >> 0x10 | v2 << 0x10) as *mut *mut *mut *mut *mut *mut i64;
        v10 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,&mut v6,4);
        if (v10 == 0 && (v10 = __RNvYNtCslVgUnQAawMN_9delta_ipc10ConnectionNtNtCs82bWklYMk3w_3std2io5Write9write_allCs8hsSsqM5tuH_9delta_app(a0,v9,v11), v10 == 0)) {
          if v3 == core::ptr::null_mut__ {
            return 0;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
          return 0;
        }
      }
      if v3 == core::ptr::null_mut__ {
        return v10;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
      return v10;
    }
  }
  return __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v9);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b07d4; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::receive::<delta_ipc::IpcRequest>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: u64) // return-dupe x3
{
  let mut v1: u32; // w20
  let mut v2: u32; // stack - 0x12c | w23
  let mut v3: u32; // stack - 0x12c | w23
  let mut v4: u64; // stack - 0x128 | stack - 0x58 | x20
  let mut v5: [u8; 24]; // stack - 0x120
  let mut v6: *mut u64; // d0 | stack - 0x108 | x8
  let mut v7: i64; // stack - 0x60 | x0 | x21
  let mut v8: i64; // stack - 0x60 | x0 | x21
  let mut v9: i64; // x0
  let mut v10: u64; // stack - 0x128 | stack - 0x58 | x20
  let mut v11: *mut *const (); // q0 | stack - 0x100
  let mut v12: i64; // d1 | stack - 0xf8
  let mut v13: *mut *const (); // q1 | stack - 0xf0
  let mut v14: i64; // d1 | stack - 0xe8
  let mut v15: i64; // q1 | stack - 0xe0
  let mut v16: [u8; 16]; // q0 | stack - 0xd8
  let mut v17: i64; // d0 | stack - 0xc8
  let mut v18: i64; // q0 | stack - 0xc0
  let mut v19: i64; // d1 | stack - 0xb8
  let mut v20: i64; // q1 | stack - 0xb0
  let mut v21: i64; // d1 | stack - 0xa8
  let mut v22: i64; // q1 | stack - 0xa0
  let mut v23: i64; // d0 | stack - 0x98
  let mut v24: i64; // q0 | stack - 0x90
  let mut v25: i64; // d0 | stack - 0x88
  let mut v26: i64; // q0 | stack - 0x80
  let mut v27: i64; // d1 | stack - 0x78
  let mut v28: i64; // q1 | stack - 0x70
  let mut v29: i64; // stack - 0x68 | x8
  let mut v30: u64; // stack - 0x128 | stack - 0x58 | x20
  let mut v31: u64; // stack - 0x50
  let mut v32: u64; // stack - 0x48
  
  v3 = 0;
  v8 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,&mut v3,4);
  if v8 == 0 {
    v2 = v3;
    v1 = (v3 & 0xff00ff00) >> 8 | (v3 & 0xff00ff) << 8;
    v1 = v1 >> 0x10 | v1 << 0x10;
    v10 = v1 as u64;
    v4 = v10;
    if v1 <= 0x2010000 {
      if v3 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v8 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v10,1);
        if v8 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,v8,v10);
      }
      else {
        v8 = 1;
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,1,v10);
      }
      if v9 != 0 { // branch-flip
        *a0 = -1;
        a0[1] = v9;
        if v2 == 0 {
          return;
        }
      }
      else {
        v31 = 0;
        v32 = 0;
        v7 = v8;
        v30 = v10;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc10IpcRequestECs8hsSsqM5tuH_9delta_app(&mut v6,&mut v7);
        if v6 != 0xffffffffffffffff as *mut u64 { // branch-flip
          a0[0x10] = v25;
          a0[0x11] = v26;
          a0[0x12] = v27;
          a0[0x13] = v28;
          a0[0x14] = v29;
          a0[8] = v17;
          a0[9] = v18;
          a0[10] = v19;
          a0[0xb] = v20;
          a0[0xc] = v21;
          a0[0xd] = v22;
          a0[0xe] = v23;
          a0[0xf] = v24;
          *a0 = v6 as i64;
          a0[1] = v11 as i64;
          a0[2] = v12;
          a0[3] = v13 as i64;
          a0[4] = v14;
          a0[5] = v15;
          *(&mut a0[6] as *mut [u8; 16]) = v16._0_16_;
          if v2 == 0 {
            return;
          }
        }
        else {
          v9 = __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v11);
          *a0 = -1;
          a0[1] = v9;
          if v2 == 0 {
            return;
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v10,1);
      return;
    }
    v6 = &mut v4;
    v11 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v12 = 0x107750418;
    v13 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v5,0x109350e72,&mut v6);
    v8 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x15,v5);
  }
  *a0 = -1;
  a0[1] = v8;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b0984; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::receive::<delta_ipc::IpcResponse>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(mut a0: *mut [u8; 16], mut a1: u64) // return-dupe x3
{
  let mut v1: u32; // w20
  let mut v2: [u8; 16]; // q0
  let mut v3: u32; // stack - 0x11c | w23
  let mut v4: u32; // stack - 0x11c | w23
  let mut v5: u64; // stack - 0x118 | stack - 0x58 | x20
  let mut v6: [u8; 24]; // stack - 0x110
  let mut v7: *mut u64; // stack - 0xf8 | x8
  let mut v8: i64; // stack - 0x60 | x0 | x21
  let mut v9: i64; // stack - 0x60 | x0 | x21
  let mut v10: i64; // x0
  let mut v11: u64; // x0
  let mut v12: u64; // stack - 0x118 | stack - 0x58 | x20
  let mut v13: *mut *const (); // stack - 0xf0
  let mut v14: u64; // d1 | stack - 0xe8
  let mut v15: *mut *const (); // q1 | stack - 0xe0
  let mut v16: u64; // d0 | stack - 0xd8
  let mut v17: u64; // q0 | stack - 0xd0
  let mut v18: u64; // d1 | stack - 0xc8
  let mut v19: u64; // q1 | stack - 0xc0
  let mut v20: u64; // d0 | stack - 0xb8
  let mut v21: u64; // q0 | stack - 0xb0
  let mut v22: u64; // d1 | stack - 0xa8
  let mut v23: u64; // q1 | stack - 0xa0
  let mut v24: u64; // d0 | stack - 0x98
  let mut v25: u64; // q0 | stack - 0x90
  let mut v26: u64; // d1 | stack - 0x88
  let mut v27: u64; // q1 | stack - 0x80
  let mut v28: u64; // d0 | stack - 0x78
  let mut v29: u64; // q0 | stack - 0x70
  let mut v30: u64; // stack - 0x68 | x8
  let mut v31: u64; // stack - 0x118 | stack - 0x58 | x20
  let mut v32: u64; // stack - 0x50
  let mut v33: u64; // stack - 0x48
  
  v4 = 0;
  v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,&mut v4,4);
  if v9 == 0 {
    v3 = v4;
    v1 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v1 = v1 >> 0x10 | v1 << 0x10;
    v12 = v1 as u64;
    v5 = v12;
    if v1 <= 0x2010000 {
      if v4 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v9 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v12,1);
        if v9 == 0 {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v10 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,v9,v12);
      }
      else {
        v9 = 1;
        v10 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,1,v12);
      }
      if v10 != 0 { // branch-flip
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *(&mut (*a0)[8] as *mut i64) = v10;
        if v3 == 0 {
          return;
        }
      }
      else {
        v32 = 0;
        v33 = 0;
        v8 = v9;
        v31 = v12;
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc11IpcResponseECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v8);
        if v7 != 0xffffffffffffffff as *mut u64 { // branch-flip
          *(a0[6] as *mut u64) = v24;
          *(&mut a0[6][8] as *mut u64) = v25;
          *(a0[7] as *mut u64) = v26;
          *(&mut a0[7][8] as *mut u64) = v27;
          *(a0[8] as *mut u64) = v28;
          *(&mut a0[8][8] as *mut u64) = v29;
          *(a0[9] as *mut u64) = v30;
          *(a0[2] as *mut u64) = v16;
          *(&mut a0[2][8] as *mut u64) = v17;
          *(a0[3] as *mut u64) = v18;
          *(&mut a0[3][8] as *mut u64) = v19;
          *(a0[4] as *mut u64) = v20;
          *(&mut a0[4][8] as *mut u64) = v21;
          *(a0[5] as *mut u64) = v22;
          *(&mut a0[5][8] as *mut u64) = v23;
          v2._8_8_ = v13 as u64;
          v2._0_8_ = v7 as u64;
          *a0 = v2._0_16_;
          *(a0[1] as *mut u64) = v14;
          *(&mut a0[1][8] as *mut *mut *const ()) = v15;
          if v3 == 0 {
            return;
          }
        }
        else {
          v11 = __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v13);
          *(*a0 as *mut u64) = 0xffffffffffffffff;
          *(&mut (*a0)[8] as *mut u64) = v11;
          if v3 == 0 {
            return;
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v12,1);
      return;
    }
    v7 = &mut v5;
    v13 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v14 = 0x107750418;
    v15 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109350e72,&mut v7);
    v9 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x15,v6);
  }
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut i64) = v9;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b0b34; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::receive::<delta_ipc::IpcHandshake>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app(mut a0: *mut [u8; 16], mut a1: u64) // return-dupe x3
{
  let mut v1: u32; // w20
  let mut v2: [u8; 16]; // q0 | stack - 0x78 | stack - 0x80 | x8
  let mut v3: u32; // stack - 0xa4 | w23
  let mut v4: u32; // stack - 0xa4 | w23
  let mut v5: u64; // stack - 0x58 | stack - 0xa0 | x20
  let mut v6: [u8; 24]; // stack - 0x98
  let mut v7: *mut u64; // stack - 0x60 | x0 | x21 | x8
  let mut v8: i64; // stack - 0x80 | x8
  let mut v9: i64; // x0
  let mut v10: *mut u64; // stack - 0x60 | x0 | x21
  let mut v11: u64; // x0
  let mut v12: u64; // stack - 0x58 | stack - 0xa0 | x20
  let mut v13: u64; // stack - 0x78
  let mut v14: u64; // d1 | stack - 0x70
  let mut v15: u64; // q1 | stack - 0x68
  let mut v16: *mut *const (); // stack - 0x58
  let mut v17: u64; // stack - 0x50
  let mut v18: *mut *const (); // stack - 0x48
  
  v4 = 0;
  v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,&mut v4,4);
  if v9 == 0 {
    v3 = v4;
    v1 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v1 = v1 >> 0x10 | v1 << 0x10;
    v12 = v1 as u64;
    v5 = v12;
    if v1 <= 0x2010000 {
      if v4 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v12,1) as *mut u64;
        if v10 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,v10,v12);
      }
      else {
        v10 = 0x1 as *mut u64;
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,1,v12);
      }
      if v9 != 0 { // branch-flip
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *(&mut (*a0)[8] as *mut i64) = v9;
        if v3 == 0 {
          return;
        }
      }
      else {
        v17 = 0;
        v18 = core::ptr::null_mut__;
        v7 = v10;
        v16 = v12 as *mut *const ();
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc12IpcHandshakeECs8hsSsqM5tuH_9delta_app(&mut v8,&mut v7);
        if v8 != -1 { // branch-flip
          v2._8_8_ = v13;
          v2._0_8_ = v8;
          *a0 = v2._0_16_;
          *(a0[1] as *mut u64) = v14;
          *(&mut a0[1][8] as *mut u64) = v15;
          if v3 == 0 {
            return;
          }
        }
        else {
          v11 = __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v13);
          *(*a0 as *mut u64) = 0xffffffffffffffff;
          *(&mut (*a0)[8] as *mut u64) = v11;
          if v3 == 0 {
            return;
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v12,1);
      return;
    }
    v7 = &mut v5;
    v16 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v17 = 0x107750418;
    v18 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109350e72,&mut v7);
    v9 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x15,v6);
  }
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut i64) = v9;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1004b0cac; symbol: __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app
// Demangled: <delta_ipc::Connection>::receive::<delta_ipc::IpcHandshakeResponse>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app(mut a0: *mut [u8; 16], mut a1: u64) // return-dupe x3
{
  let mut v1: u32; // w20
  let mut v2: [u8; 16]; // q0 | stack - 0x78 | stack - 0x80 | x8
  let mut v3: u32; // stack - 0xa4 | w23
  let mut v4: u32; // stack - 0xa4 | w23
  let mut v5: u64; // stack - 0x58 | stack - 0xa0 | x20
  let mut v6: [u8; 24]; // stack - 0x98
  let mut v7: *mut u64; // stack - 0x60 | x0 | x21 | x8
  let mut v8: i64; // stack - 0x80 | x8
  let mut v9: i64; // x0
  let mut v10: *mut u64; // stack - 0x60 | x0 | x21
  let mut v11: u64; // x0
  let mut v12: u64; // stack - 0x58 | stack - 0xa0 | x20
  let mut v13: u64; // stack - 0x78
  let mut v14: u64; // d1 | stack - 0x70
  let mut v15: u64; // q1 | stack - 0x68
  let mut v16: *mut *const (); // stack - 0x58
  let mut v17: u64; // stack - 0x50
  let mut v18: *mut *const (); // stack - 0x48
  
  v4 = 0;
  v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,&mut v4,4);
  if v9 == 0 {
    v3 = v4;
    v1 = (v4 & 0xff00ff00) >> 8 | (v4 & 0xff00ff) << 8;
    v1 = v1 >> 0x10 | v1 << 0x10;
    v12 = v1 as u64;
    v5 = v12;
    if v1 <= 0x2010000 {
      if v4 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = __RNvCs1njKG4L9aB3_7___rustc19___rust_alloc_zeroed(v12,1) as *mut u64;
        if v10 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v12); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,v10,v12);
      }
      else {
        v10 = 0x1 as *mut u64;
        v9 = __RINvNtCs82bWklYMk3w_3std2io18default_read_exactNtCslVgUnQAawMN_9delta_ipc10ConnectionECs8hsSsqM5tuH_9delta_app(a1,1,v12);
      }
      if v9 != 0 { // branch-flip
        *(*a0 as *mut u64) = 0xffffffffffffffff;
        *(&mut (*a0)[8] as *mut i64) = v9;
        if v3 == 0 {
          return;
        }
      }
      else {
        v17 = 0;
        v18 = core::ptr::null_mut__;
        v7 = v10;
        v16 = v12 as *mut *const ();
        __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app(&mut v8,&mut v7);
        if v8 != -1 { // branch-flip
          v2._8_8_ = v13;
          v2._0_8_ = v8;
          *a0 = v2._0_16_;
          *(a0[1] as *mut u64) = v14;
          *(&mut a0[1][8] as *mut u64) = v15;
          if v3 == 0 {
            return;
          }
        }
        else {
          v11 = __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(v13);
          *(*a0 as *mut u64) = 0xffffffffffffffff;
          *(&mut (*a0)[8] as *mut u64) = v11;
          if v3 == 0 {
            return;
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v12,1);
      return;
    }
    v7 = &mut v5;
    v16 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    v17 = 0x107750418;
    v18 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v6,0x109350e72,&mut v7);
    v9 = __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtB7_6string6StringECsHHpCuYtQKD_14rustls_pemfile(0x15,v6);
  }
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut i64) = v9;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1006fcb08; symbol: __RINvNtCslVgUnQAawMN_9delta_ipc11native_path11deserializeINtNtNtNtCsjFGgHA0vjA4_5serde7private2de7content19ContentDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app
// Demangled: delta_ipc::native_path::deserialize::<serde::private::de::content::ContentDeserializer<serde_json::error::Error>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc11native_path11deserializeINtNtNtNtCsjFGgHA0vjA4_5serde7private2de7content19ContentDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut u8)
{
  let mut v1: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v2: u8; // stack - 0x88 | w8
  let mut v3: i64; // stack - 0x50 | x21
  let mut v4: i64; // stack - 0x50 | stack - 0x80 | x0 | x20 | x21
  let mut v5: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v6: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v7: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x9
  let mut v8: u32; // stack - 0x87
  let mut v9: u8; // stack - 0x84
  let mut v10: [u8; 3]; // stack - 0x83
  let mut v11: i64; // stack - 0x80 | x20
  let mut v12: [u8; 16]; // q0 | stack - 0x78
  let mut v13: i64; // q0 | stack - 0x40 | stack - 0x60 | x8
  let mut v14: i64; // stack - 0x38 | stack - 0x58 | x9
  let mut v15: i64; // d0 | q0 | stack - 0x40 | stack - 0x48 | stack - 0x60 | stack - 0x68 | x20 | x8
  let mut v16: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v17: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x9
  
  v2 = *a1;
  v4 = *(&mut a1[8] as *mut i64);
  if v2 == 0xff {
// label_1006fcc28:
    a0[1] = v4;
    *a0 = -1;
    return;
  }
  v10 = ((*(&mut a1[4] as *mut u32) as u32) >> 8) as [u8; 3];
  v8 = *(&mut a1[1] as *mut u32) as [u8; 3];
  v9 = *(&mut a1[4] as *mut u32) as u8;
  v12._0_16_ = *(&mut a1[0x10] as *mut [u8; 16]);
  v11 = v4;
  __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_strNtNtB22_5impls13StringVisitorECs8hsSsqM5tuH_9delta_app(&mut v1,&mut v2);
  if v1 != -1 { // branch-flip
    v15 = v1;
    v16 = v13;
    v17 = v14;
    v6 = v13;
    v7 = v14;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v2);
    v5 = v1;
  }
  else {
    v3 = 2;
    v15 = v13;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v3);
    __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCslVgUnQAawMN_9delta_ipc11native_path1__NtB39_11EncodedPathNtB22_11Deserialize11deserialize9___VisitorECs8hsSsqM5tuH_9delta_app(&mut v3,&mut v2);
    v4 = v3;
    if v3 == 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v3);
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(_data_did_not_match_any_variant_of_untagged_enum_EncodedPathnativeanswerrelevancethresholdlate_frameblocking_worktask_pollduration_msdepthactioninput_kindcaused_invalidationwindow_idinvalidationsrequest_layout_msprepaint_msphaseself_mspresentmeasurement_versiontriggerduring_active_useactive_msdirty_to_present_mssealed_bybusy_fractionevent_countsmall_poll_total_msdropped_eventsjournal_discontinuouscontributorscontributors_elided_,0x3b);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v2);
      /* kuna: unstructured goto to label_1006fcc28 */ panic!("kuna: unstructured goto to label_1006fcc28");
    }
    v5 = v15;
    v6 = v16;
    v7 = v17;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v2);
    if (v4 == 1 && (v5 == -1)) {
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(0x10776c68d as *mut u8,0xc);
      *a0 = -1;
      a0[1] = v4;
      return;
    }
  }
  a0[1] = v6;
  a0[2] = v7;
  *a0 = v5;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1006fcc70; symbol: __RINvNtCslVgUnQAawMN_9delta_ipc11native_path11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtBY_4read9SliceReadEECs8hsSsqM5tuH_9delta_app
// Demangled: delta_ipc::native_path::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::SliceRead>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc11native_path11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtBY_4read9SliceReadEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64)
{
  let mut v1: u64; // stack - 0x50 | stack - 0x87 | w8 | w9 | x21
  let mut v2: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v3: u8; // stack - 0x50 | stack - 0x88 | w8
  let mut v4: i64; // stack - 0x50 | x0 | x20 | x21
  let mut v5: i64; // d0 | stack - 0x48 | stack - 0x68 | x20 | x8
  let mut v6: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v7: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x8
  let mut v8: u32; // stack - 0x4f | stack - 0x87 | w9
  let mut v9: [u8; 3]; // stack - 0x83
  let mut v10: i64; // stack - 0x48 | stack - 0x80 | x20 | x9
  let mut v11: i64; // q0 | stack - 0x40 | stack - 0x60 | x8
  let mut v12: i64; // stack - 0x38 | stack - 0x58 | x8
  let mut v13: i64; // d0 | q0 | stack - 0x40 | stack - 0x48 | stack - 0x60 | stack - 0x68 | x0 | x20 | x8 | x9
  let mut v14: i64; // d0 | q0 | stack - 0x40 | stack - 0x60 | stack - 0xa0 | x8
  let mut v15: i64; // q0 | stack - 0x38 | stack - 0x58 | stack - 0x98 | x8
  
  __RINvYQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB9_4read9SliceReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer24___deserialize_content_v1NtNtNtNtCsjFGgHA0vjA4_5serde7private2de7content14ContentVisitorECs8hsSsqM5tuH_9delta_app(&mut v1);
  if v1 as u8 == 0xff {
// label_1006fcd08:
    a0[1] = v13;
    *a0 = -1;
    return;
  }
  v9 = ((v1 as u64) >> 0x28) as [u8; 3];
  v3 = v1 as u8;
  v10 = v13;
  v8 = v1._1_4_;
  __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_strNtNtB22_5impls13StringVisitorECs8hsSsqM5tuH_9delta_app(&mut v2,&mut v3);
  if v2 != -1 { // branch-flip
    v13 = v2;
    v14 = v11;
    v15 = v12;
    v6 = v11;
    v7 = v12;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
    v5 = v2;
  }
  else {
    v1 = 2;
    v13 = v11;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v1);
    __RINvXsD_NtNtNtCsjFGgHA0vjA4_5serde7private2de7contentINtB6_22ContentRefDeserializerNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_anyNtNvXNvNtCslVgUnQAawMN_9delta_ipc11native_path1__NtB39_11EncodedPathNtB22_11Deserialize11deserialize9___VisitorECs8hsSsqM5tuH_9delta_app(&mut v1,&mut v3);
    v4 = v1;
    if v1 == 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultNtNtCslVgUnQAawMN_9delta_ipc11native_path11EncodedPathNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEECs8hsSsqM5tuH_9delta_app(&mut v1);
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(_data_did_not_match_any_variant_of_untagged_enum_EncodedPathnativeanswerrelevancethresholdlate_frameblocking_worktask_pollduration_msdepthactioninput_kindcaused_invalidationwindow_idinvalidationsrequest_layout_msprepaint_msphaseself_mspresentmeasurement_versiontriggerduring_active_useactive_msdirty_to_present_mssealed_bybusy_fractionevent_countsmall_poll_total_msdropped_eventsjournal_discontinuouscontributorscontributors_elided_,0x3b);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
      v13 = v4;
      /* kuna: unstructured goto to label_1006fcd08 */ panic!("kuna: unstructured goto to label_1006fcd08");
    }
    v5 = v13;
    v6 = v14;
    v7 = v15;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtCslyhr8wrNgdB_10serde_core7private7content7ContentECs8hsSsqM5tuH_9delta_app(&mut v3);
    if (v4 == 1 && (v5 == -1)) {
      v4 = __RINvXs6_NtCsiplOEWqr4uH_10serde_json5errorNtB6_5ErrorNtNtCslyhr8wrNgdB_10serde_core2de5Error6customReECs8hsSsqM5tuH_9delta_app(0x10776c68d as *mut u8,0xc);
      *a0 = -1;
      a0[1] = v4;
      return;
    }
  }
  a0[1] = v6;
  a0[2] = v7;
  *a0 = v5;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1006fcde8; symbol: __RINvNtCslVgUnQAawMN_9delta_ipc11native_path9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs8hsSsqM5tuH_9delta_app
// Demangled: delta_ipc::native_path::serialize::<&mut serde_json::ser::Serializer<&mut alloc::vec::Vec<u8>>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc11native_path9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEEECs8hsSsqM5tuH_9delta_app(mut a0: *mut (), mut a1: *mut u64) -> u64 // return-dupe x3
{
  let mut v1: *mut (); // stack - 0x50 | x0 | x22
  let mut v2: i64; // stack - 0x58 | x8
  let mut v3: *mut (); // x0 | x20
  let mut v4: i64; // x1
  let mut v5: i64; // stack - 0x48 | x19
  let mut v6: *mut i64; // x21 | x22
  let mut v7: u64; // x23
  let mut v8: *mut (); // stack - 0x50 | x22
  let mut v9: u64; // stack - 0x48 | x19
  
  v1 = *((a0 as i64 + 8) as *mut *mut ());
  v5 = *((a0 as i64 + 0x10) as *mut u64);
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v2,v1,v5);
  if v2 != 1 { // branch-flip
    v5 = v9;
    if 0 <= (v9 as i64) {
      /* kuna: unstructured goto to label_1006fcf44 */ panic!("kuna: unstructured goto to label_1006fcf44");
    }
// label_1006fcf34:
    v7 = 0;
    v5 = v9;
  }
  else {
    v9 = v5;
    if v5 < 0 {
      /* kuna: unstructured goto to label_1006fcf34 */ panic!("kuna: unstructured goto to label_1006fcf34");
    }
    if v5 == 0 {
      v3 = 0x1 as *mut ();
      v6 = *a1 as *mut i64;
      v4 = v6[2];
      if *v6 == v4 {
// label_1006fd014:
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
        v4 = v6[2];
      }
// label_1006fce68:
      *((v6[1] + v4) as *mut u8) = 0x7b;
      v4 += 1;
      v6[2] = v4;
      if *v6 == v4 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
        v4 = v6[2];
      }
      *((v6[1] + v4) as *mut u8) = 0x22;
      v6[2] = v4 + 1;
      __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(v6,_nativeanswerrelevancethresholdlate_frameblocking_worktask_pollduration_msdepthactioninput_kindcaused_invalidationwindow_idinvalidationsrequest_layout_msprepaint_msphaseself_mspresentmeasurement_versiontriggerduring_active_useactive_msdirty_to_present_mssealed_bybusy_fractionevent_countsmall_poll_total_msdropped_eventsjournal_discontinuouscontributorscontributors_elided_,6);
      v4 = v6[2];
      if *v6 == v4 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
        v4 = v6[2];
      }
      *((v6[1] + v4) as *mut u8) = 0x22;
      v4 += 1;
      v6[2] = v4;
      if *v6 == v4 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
        v4 = v6[2];
      }
      *((v6[1] + v4) as *mut u8) = 0x3a;
      v6[2] = v4 + 1;
      __RINvYQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechEENtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRShECs8hsSsqM5tuH_9delta_app(a1,v3,v5);
      v4 = v6[2];
      if *v6 == v4 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
        v4 = v6[2];
      }
      *((v6[1] + v4) as *mut u8) = 0x7d;
      v6[2] = v4 + 1;
      if v5 == 0 {
        return 0;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v5,1); // return-dupe
      return 0;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = 1;
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,1) as *mut ();
    if v3 != core::ptr::null_mut__ {
      memcpy(v3,v1,v5);
      v6 = *a1 as *mut i64;
      v4 = v6[2];
      if *v6 == v4 {
        /* kuna: unstructured goto to label_1006fd014 */ panic!("kuna: unstructured goto to label_1006fd014");
      }
      /* kuna: unstructured goto to label_1006fce68 */ panic!("kuna: unstructured goto to label_1006fce68");
    }
  }
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v7,v5);
// label_1006fcf44:
    v1 = v8;
    if v5 == 0 {
      v3 = 0x1 as *mut ();
      v6 = *a1 as *mut i64;
      v4 = v6[2];
      if *v6 != v4 {
        /* kuna: unstructured goto to label_1006fcf88 */ panic!("kuna: unstructured goto to label_1006fcf88");
      }
      /* kuna: unstructured goto to label_1006fd048 */ panic!("kuna: unstructured goto to label_1006fd048");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = 1;
    v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,1) as *mut ();
    if !(v3 == core::ptr::null_mut__) {
      break;
    }
  }
  memcpy(v3,v1,v5);
  v6 = *a1 as *mut i64;
  v4 = v6[2];
  if *v6 == v4 {
// label_1006fd048:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
    v4 = v6[2];
  }
// label_1006fcf88:
  *((v6[1] + v4) as *mut u8) = 0x22;
  v6[2] = v4 + 1;
  __RINvNtCsiplOEWqr4uH_10serde_json3ser27format_escaped_str_contentsQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECs8hsSsqM5tuH_9delta_app(v6,v3,v5);
  v4 = v6[2];
  if *v6 != v4 { // branch-flip
    *((v6[1] + v4) as *mut u8) = 0x22;
    v6[2] = v4 + 1;
    if v5 == 0 {
      return 0;
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(v6,v4,1,1,1);
    v4 = v6[2];
    *((v6[1] + v4) as *mut u8) = 0x22;
    v6[2] = v4 + 1;
    if v5 == 0 {
      return 0;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v5,1);
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x100ceca70; symbol: __RINvNtCslVgUnQAawMN_9delta_ipc16native_os_string11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB13_4read9SliceReadEECs8hsSsqM5tuH_9delta_app
// Demangled: delta_ipc::native_os_string::deserialize::<&mut serde_json::de::Deserializer<serde_json::read::SliceRead>>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslVgUnQAawMN_9delta_ipc16native_os_string11deserializeQINtNtCsiplOEWqr4uH_10serde_json2de12DeserializerNtNtB13_4read9SliceReadEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x11 | x12
  let mut v2: u64; // x11
  let mut v3: u8; // w16
  let mut v4: u8; // w12 | w13 | w8
  let mut v5: i64; // stack - 0x38 | x8
  let mut v6: i64; // x13 | x8
  let mut v7: u64; // x10
  let mut v8: u64; // x12
  let mut v9: [u8; 16]; // x1:x0
  let mut v10: i64; // stack - 0x30 | x0
  let mut v11: i64; // stack - 0x28 | x9
  
  v2 = *((a1 as i64 + 0x20) as *mut u64);
  if *((a1 as i64 + 0x28) as *mut u64) < v2 {
    v6 = *((a1 as i64 + 0x18) as *mut i64);
    v7 = *((a1 as i64 + 0x28) as *mut u64) + 2;
    loop {
      v3 = *((v6 + v7 + -2) as *mut u8);
      if 0x21 <= v3 || 1 << (v3 as u64 & 0x3f) & 0x100002600 == 0 {
        if v3 == 0x6e {
          v8 = v7 - 1;
          *((a1 as i64 + 0x28) as *mut u64) = v8;
          v1 = v8;
          if v8 <= v2 {
            v1 = v2;
          }
          if v2 <= v8 { // branch-flip
// label_100cecba8:
            v5 = 5;
          }
          else {
            v4 = *((v6 + v7 + -1) as *mut u8);
            *((a1 as i64 + 0x28) as *mut u64) = v7;
            if v4 == b'u' {
              if v7 == v1 {
                /* kuna: unstructured goto to label_100cecba8 */ panic!("kuna: unstructured goto to label_100cecba8");
              }
              v4 = *((v6 + v7) as *mut u8);
              *((a1 as i64 + 0x28) as *mut u64) = v7 + 1;
              if v4 == b'l' {
                if v7 + 1 == v1 {
                  /* kuna: unstructured goto to label_100cecba8 */ panic!("kuna: unstructured goto to label_100cecba8");
                }
                v4 = *((v6 + v7 + 1) as *mut u8);
                *((a1 as i64 + 0x28) as *mut u64) = v7 + 2;
                if v4 == b'l' {
                  *a0 = -1;
                  a0[1] = a1 as i64 + 0x18;
                  a0[2] = a1 as i64;
                  return;
                }
              }
            }
            v5 = 9;
          }
          v9 = __RNvXs5_NtCsiplOEWqr4uH_10serde_json4readNtB5_9SliceReadNtB5_4Read8position();
          v10 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error6syntax(&mut v5,SUB168(v9,0),SUB168(v9,8));
          /* kuna: unstructured goto to label_100cecbcc */ panic!("kuna: unstructured goto to label_100cecbcc");
        }
        break;
      }
      *((a1 as i64 + 0x28) as *mut u64) = v7 - 1;
      v7 += 1;
      if !(v7 - v2 != 2) {
        break;
      }
    }
  }
  __RINvXs5_NtCsiplOEWqr4uH_10serde_json2deQINtB6_12DeserializerNtNtB8_4read9SliceReadENtNtCslyhr8wrNgdB_10serde_core2de12Deserializer15deserialize_seqINtNvXsh_NtB1l_5implsINtNtCshxvaOLs88l5_5alloc3vec3VecpENtB1l_11Deserialize11deserialize10VecVisitorhEECs8hsSsqM5tuH_9delta_app(&mut v5,a1);
  if v5 != -1 {
    *a0 = v5;
    a0[1] = v10;
    a0[2] = v11;
    return;
  }
// label_100cecbcc:
  *a0 = -2;
  a0[1] = v10;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1ce3c; symbol: __RNvCslVgUnQAawMN_9delta_ipc12invalid_data
// Demangled: delta_ipc::invalid_data
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc12invalid_data(mut a0: u64)
{
  __RINvMNtNtCshxvaOLs88l5_5alloc2io5errorNtNtNtCs8Mbv00yxnRz_4core2io5error5Error3newNtNtCsiplOEWqr4uH_10serde_json5error5ErrorEB1m_(0x15,a0); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1ce48; symbol: __RNvCslVgUnQAawMN_9delta_ipc14ownership_path
// Demangled: delta_ipc::ownership_path
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc14ownership_path(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: u64; // d0 | stack - 0x48 | stack - 0x58 | x1 | x20
  let mut v2: *mut (); // stack - 0x50 | x0 | x22
  let mut v3: u64; // x23
  let mut v4: *mut (); // q0 | stack - 0x50 | x0 | x22 | x9
  let mut v5: u64; // stack - 0x48 | stack - 0x58 | x1 | x20 | x8
  
  if 0 <= (a2 as i64) {
    if a2 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
      if v2 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy(v2,a1,a2);
    }
    else {
      v2 = 0x1 as *mut ();
    }
    v1 = a2;
    v4 = v2;
    v5 = a2;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECslVgUnQAawMN_9delta_ipc(&mut v1,a2);
    *((v4 as i64 + v5) as *mut u32) = 0x636f6c2e;
    *(&mut ((v4 as i64 + v5) as *mut u32)[1] as *mut u8) = 0x6b;
    *a0 = v1;
    a0[1] = v4 as u64;
    a0[2] = v5 + 5;
    return;
  }
  v3 = 0;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1cf10; symbol: __RNvCslVgUnQAawMN_9delta_ipc19open_ownership_file
// Demangled: delta_ipc::open_ownership_file
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc19open_ownership_file(mut a0: *mut u32, mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: i32; // stack - 0x50 | w8
  let mut v2: u64; // stack - 0x3c
  let mut v3: u64; // x0
  let mut v4: i64; // x0
  let mut v5: i32; // stack - 0x4c | w22
  let mut v6: u64; // stack - 0x48 | x8
  let mut v7: u32; // stack - 0x34
  
  v2 = 0x101018000000000;
  v7 = 0x10000;
  v3 = __RNvMsj_NtCs82bWklYMk3w_3std2fsNtB5_11OpenOptions5__open(&mut v1,&mut v2,a1,a2);
  if v1 == 1 {
    *(&mut a0[2] as *mut u64) = v6;
    *a0 = 1;
    return v3;
  }
  v4 = __RNvNtNtCs82bWklYMk3w_3std3sys2fs15set_permissions(a1,a2,0x180);
  if v4 != 0 {
    *(&mut a0[2] as *mut i64) = v4;
    *a0 = 1;
    return (close(v5) as u32) as u64;
  }
  *a0 = 0;
  a0[1] = v5;
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1cfe0; symbol: __RNvCslVgUnQAawMN_9delta_ipc27restrict_socket_permissions
// Demangled: delta_ipc::restrict_socket_permissions
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc27restrict_socket_permissions(mut a0: u64, mut a1: u64)
{
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs15set_permissions(a0,a1,0x180); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1cfe8; symbol: __RNvMs6_CslVgUnQAawMN_9delta_ipcNtB5_8Listener8acceptor
// Demangled: <delta_ipc::Listener>::acceptor
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_CslVgUnQAawMN_9delta_ipcNtB5_8Listener8acceptor(mut a0: *mut u32, mut a1: *mut ())
{
  let mut v1: u32; // stack - 0x30 | w8
  let mut v2: u32; // stack - 0x2c | w9
  let mut v3: u64; // stack - 0x28 | x8
  
  if *((a1 as i64 + 0x1c) as *mut i32) == -1 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107de2e52,0x2a,0x1095fe528); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvMs2_NtCs82bWklYMk3w_3std2fsNtB5_4File9try_clone(&mut v1,(a1 as i64 + 0x1c) as *mut i32);
  if v1 & 1 != 0 {
    *(&mut a0[2] as *mut u64) = v3;
    *a0 = 1;
    return;
  }
  *a0 = 0;
  a0[1] = v2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1d06c; symbol: __RNvMs8_CslVgUnQAawMN_9delta_ipcNtB5_8Acceptor6accept
// Demangled: <delta_ipc::Acceptor>::accept
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_CslVgUnQAawMN_9delta_ipcNtB5_8Acceptor6accept(mut a0: *mut u32)
{
  let mut v1: i32; // stack - 0x98 | w8
  let mut v2: u32; // stack - 0x94 | w9
  let mut v3: u64; // stack - 0x90 | x8
  
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net8listenerNtB4_12UnixListener6accept(&mut v1);
  if v1 == 1 {
    *(&mut a0[2] as *mut u64) = v3;
    *a0 = 1;
    return;
  }
  *a0 = 0;
  a0[1] = v2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1d0d0; symbol: __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout
// Demangled: <delta_ipc::Connection>::set_read_timeout
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout()
{
  __RNvMNtNtCs82bWklYMk3w_3std3net3tcpNtB2_9TcpStream16set_read_timeout(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1d0d4; symbol: __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout
// Demangled: <delta_ipc::Connection>::set_write_timeout
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout()
{
  __RNvMNtNtCs82bWklYMk3w_3std3net3tcpNtB2_9TcpStream17set_write_timeout(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x101f1d0d8; symbol: __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection9try_clone
// Demangled: <delta_ipc::Connection>::try_clone
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection9try_clone(mut a0: *mut u32)
{
  let mut v1: i32; // stack - 0x30 | w8
  let mut v2: u32; // stack - 0x2c | w9
  let mut v3: u64; // stack - 0x28 | x8
  
  __RNvMs2_NtCs82bWklYMk3w_3std2fsNtB5_4File9try_clone(&mut v1);
  if v1 == 1 {
    *(&mut a0[2] as *mut u64) = v3;
    *a0 = 1;
    return;
  }
  *a0 = 0;
  a0[1] = v2;
  return;
}

