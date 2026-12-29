// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1005bf3dc; symbol: __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app
// Demangled: <acp_client::npm::InstallOutcome<core::option::Option<delta_fs::TempDir>>>::into_result
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app(mut a0: *mut u8, mut a1: *mut u8) // return-dupe
{
  let mut v1: *mut u64; // x19
  let mut v2: u8; // w9
  let mut v3: u64; // d0 | stack - 0x110 | w8
  let mut v4: u64; // d0 | stack - 0xa0
  let mut v5: *mut *const (); // pc | x8
  let mut v6: u64; // q0 | x20
  let mut v7: i64; // q0 | stack - 0x108 | x8
  let mut v8: [u8; 16]; // q2 | stack - 0x100
  let mut v9: [u8; 16]; // q0 | stack - 0xf0
  let mut v10: [u8; 16]; // q1 | stack - 0xe0
  let mut v11: u64; // d2 | stack - 0xd0
  let mut v12: u64; // q2 | stack - 0xc8
  let mut v13: [u8; 16]; // q3 | stack - 0xc0
  let mut v14: u64; // stack - 0xb0 | x8
  let mut v15: u64; // q0 | stack - 0x98
  let mut v16: u64; // d1 | stack - 0x90
  let mut v17: u64; // q1 | stack - 0x88
  let mut v18: [u8; 16]; // q1 | stack - 0x80
  let mut v19: [u8; 16]; // q0 | stack - 0x70
  let mut v20: u64; // d0 | stack - 0x60
  let mut v21: u64; // q0 | stack - 0x58
  let mut v22: u64; // d1 | stack - 0x50
  let mut v23: u64; // q1 | stack - 0x48
  let mut v24: u64; // stack - 0x40 | x8
  
  v2 = *a1;
  *a1 = 0xfe;
  if v2 == 0xfe {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_installer_result_is_consumed_oncethe_session_s_thread_mounts_are_stoppedthe_session_s_standalone_worktree_runtime_is_stoppedselect_an_organization_in_Delta_before_creating_a_shared_worktreeThe_account_is_signing_out__Retry_after_the_transition_finishes_managed_repositories_directory_has_no_parentbuffer_space_exhausted__sending_this_messages_would_overflow_the_stateEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finished___delta_version0_20_1tenant_urlzed_usernamegithub_username75dff9f48f574e4bd6b1faabb552a711e7ac8f9dstable_,0x21,0x1095234f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *a0 = v2;
  v6 = *(&mut a1[0x39] as *mut u64);
  *(&mut a0[0x31] as *mut u64) = *(&mut a1[0x31] as *mut u64);
  *(&mut a0[0x39] as *mut u64) = v6;
  v6 = *(&mut a1[0x49] as *mut u64);
  *(&mut a0[0x41] as *mut u64) = *(&mut a1[0x41] as *mut u64);
  *(&mut a0[0x49] as *mut u64) = v6;
  v6 = *(&mut a1[0x59] as *mut u64);
  *(&mut a0[0x51] as *mut u64) = *(&mut a1[0x51] as *mut u64);
  *(&mut a0[0x59] as *mut u64) = v6;
  *(&mut a0[0x60] as *mut u64) = *(&mut a1[0x60] as *mut u64);
  v6 = *(&mut a1[9] as *mut u64);
  *(&mut a0[1] as *mut u64) = *(&mut a1[1] as *mut u64);
  *(&mut a0[9] as *mut u64) = v6;
  v6 = *(&mut a1[0x19] as *mut u64);
  *(&mut a0[0x11] as *mut u64) = *(&mut a1[0x11] as *mut u64);
  *(&mut a0[0x19] as *mut u64) = v6;
  v6 = *(&mut a1[0x29] as *mut u64);
  *(&mut a0[0x21] as *mut u64) = *(&mut a1[0x21] as *mut u64);
  *(&mut a0[0x29] as *mut u64) = v6;
  v10._0_16_ = *(&mut a1[0x30] as *mut [u8; 16]);
  v11 = *(&mut a1[0x40] as *mut u64);
  v12 = *(&mut a1[0x48] as *mut u64);
  v13._0_16_ = *(&mut a1[0x50] as *mut [u8; 16]);
  v14 = *(&mut a1[0x60] as *mut u64);
  v3 = *(a1 as *mut u64);
  v7 = *(&mut a1[8] as *mut i64);
  v8._0_16_ = *(&mut a1[0x10] as *mut [u8; 16]);
  v9._0_16_ = *(&mut a1[0x20] as *mut [u8; 16]);
  if v3 as u8 & 0xfe != 8 { // branch-flip
    if v3 as u8 != 0xfe {
      if v3 as u8 != 0xff {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm12InstallErrorECs8hsSsqM5tuH_9delta_app(&mut v3);
        v6 = *(&mut a1[0x68] as *mut u64);
        v1 = *(&mut a1[0x70] as *mut *mut u64);
        v5 = *v1 as *mut *const ();
        /* kuna: unstructured goto to label_1005bf534 */ panic!("kuna: unstructured goto to label_1005bf534");
      }
      /* kuna: unstructured goto to label_1005bf4d0 */ panic!("kuna: unstructured goto to label_1005bf4d0");
    }
  }
  else {
    v20 = *(&mut a1[0x40] as *mut u64);
    v21 = *(&mut a1[0x48] as *mut u64);
    v22 = *(&mut a1[0x50] as *mut u64);
    v23 = *(&mut a1[0x58] as *mut u64);
    v24 = *(&mut a1[0x60] as *mut u64);
    v4 = *(a1 as *mut u64);
    v15 = *(&mut a1[8] as *mut u64);
    v16 = *(&mut a1[0x10] as *mut u64);
    v17 = *(&mut a1[0x18] as *mut u64);
    v18._0_16_ = *(&mut a1[0x20] as *mut [u8; 16]);
    v19._0_16_ = *(&mut a1[0x30] as *mut [u8; 16]);
    (**((*(&mut a1[0x70] as *mut i64) + 0x28) as *mut *mut *const ()))(*(&mut a1[0x68] as *mut u64),&mut v4);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm12InstallErrorECs8hsSsqM5tuH_9delta_app(&mut v4);
    if v3 as u8 == 0xff {
// label_1005bf4d0:
      if v7 != -2 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsljYkpZbVMBP_8delta_fs7TempDirECs8hsSsqM5tuH_9delta_app(&mut v3 as u64 | 8);
      }
    }
  }
  v6 = *(&mut a1[0x68] as *mut u64);
  v1 = *(&mut a1[0x70] as *mut *mut u64);
  v5 = *v1 as *mut *const ();
// label_1005bf534:
  if v5 != core::ptr::null_mut__ {
    (*v5)(v6);
  }
  if v1[1] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v1[1],v1[2]);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1005bf554; symbol: __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app
// Demangled: <acp_client::npm::InstallOutcome<(acp_client::npm::InstalledAgent, delta_fs::TempDir)>>::into_result
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEE11into_resultCs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: *mut u64; // x19
  let mut v2: *mut *const (); // pc | x8
  let mut v3: i64; // x1 | x20 | x9
  let mut v4: *mut i64; // x20
  
  v3 = *a1;
  v4 = &mut a1[1];
  *a1 = -2;
  if v3 == -2 {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_installer_result_is_consumed_oncethe_session_s_thread_mounts_are_stoppedthe_session_s_standalone_worktree_runtime_is_stoppedselect_an_organization_in_Delta_before_creating_a_shared_worktreeThe_account_is_signing_out__Retry_after_the_transition_finishes_managed_repositories_directory_has_no_parentbuffer_space_exhausted__sending_this_messages_would_overflow_the_stateEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finished___delta_version0_20_1tenant_urlzed_usernamegithub_username75dff9f48f574e4bd6b1faabb552a711e7ac8f9dstable_,0x21,0x1095234f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *a0 = v3;
  memcpy(&mut a0[1],v4,0x150);
  __RNvXs3_NtCslNuI3ivjBNK_10acp_client3npmINtB5_14InstallOutcomeTNtB5_14InstalledAgentNtCsljYkpZbVMBP_8delta_fs7TempDirEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(a1);
  v3 = *a1;
  if v3 != -2 {
    if v3 != -1 {
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v4,v3,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordECs8hsSsqM5tuH_9delta_app(&mut a1[3]);
      if a1[0x1f] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x20],a1[0x1f],1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsljYkpZbVMBP_8delta_fs7TempDirECs8hsSsqM5tuH_9delta_app(&mut a1[0x22]);
      v3 = a1[0x2b];
      v1 = a1[0x2c] as *mut u64;
      v2 = *v1 as *mut *const ();
      /* kuna: unstructured goto to label_1005bf5bc */ panic!("kuna: unstructured goto to label_1005bf5bc");
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm12InstallErrorECs8hsSsqM5tuH_9delta_app(v4);
  }
  v3 = a1[0x2b];
  v1 = a1[0x2c] as *mut u64;
  v2 = *v1 as *mut *const ();
// label_1005bf5bc:
  if v2 != core::ptr::null_mut__ {
    (*v2)(v3);
  }
  if v1[1] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v1[1],v1[2]); // tail-call
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10200c0e0; symbol: __RINvNtCslNuI3ivjBNK_10acp_client7session15complete_resumeNtNtB4_17agent_connections14ForegroundWorkECskBvt0J3yUNa_11acp_harness
// Demangled: acp_client::session::complete_resume::<acp_client::agent_connections::ForegroundWork>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCslNuI3ivjBNK_10acp_client7session15complete_resumeNtNtB4_17agent_connections14ForegroundWorkECskBvt0J3yUNa_11acp_harness(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut ()) // return-dupe
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x27 | x8
  let mut v3: u64; // stack - 0xd0 | x2 | x26 | x8 | x9
  let mut v4: u64; // x8
  let mut v5: u16; // tmp
  let mut v6: *mut i64; // d0 | stack - 0xb0 | x8
  let mut v7: i64; // d0 | stack - 0xe0 | x1
  let mut v8: *mut i64; // d0 | stack - 0xc0 | stack - 0xf0 | x19
  let mut v9: i32; // w0
  let mut v10: *mut u64; // x0 | x23
  let mut v11: *mut i64; // x26 | x8
  let mut v12: *mut i64; // x24 | x26 | x8
  let mut v13: u64; // stack - 0xd0 | x26 | x28 | x9
  let mut v14: *mut i64; // d0 | stack - 0xa0 | stack - 0xc0 | stack - 0xf0 | x19 | x23 | x24
  let mut v15: i64; // d0 | q1 | tmp_ldxn | x22 | x8
  let mut v16: *mut u64; // x23
  let mut v17: i64; // d0 | d1 | tmp_ldxn | x1 | x19 | x24 | x27 | x8
  let mut v18: i64; // d0 | q0 | stack - 0x88 | tmp_ldxn | x1 | x21 | x22 | x25 | x8
  let mut v19: *mut i64; // x24 | x25 | x26
  let mut v20: u64; // x24 | x28
  let mut v21: *mut (); // q0 | stack - 0xd8 | x21
  let mut v22: [u8; 16]; // q1
  let mut v23: i64; // stack - 0xe8 | x8 | x9
  let mut v24: *mut (); // q0 | stack - 0xd8 | x21
  let mut v25: u64; // stack - 0xd0 | x26 | x9
  let mut v26: i64; // q0 | stack - 0xb8
  let mut v27: u64; // q0 | stack - 0xa8
  let mut v28: *mut i64; // d1 | stack - 0xa0 | x23 | x24 | x9
  let mut v29: i64; // q1 | stack - 0x98 | x21
  let mut v30: u64; // d2 | stack - 0x90
  let mut v31: i64; // q2 | stack - 0x88 | x22
  let mut v32: u8; // stack - 0x70 | w8
  
  v7 = *a2;
  v21 = a2[1] as *mut ();
  v13 = a2[2];
  v14 = a2[3] as *mut i64;
  v26 = a2[4];
  v24 = v21;
  v25 = v13;
  v8 = v14;
  if (*((a3 as i64 + 0x4b0) as *mut u8) & 1 == 0 && (v18 = *((a3 as i64 + 0x498) as *mut i64), v18 != 0)) {
    v23 = *((a3 as i64 + 0x4a0) as *mut i64);
    loop {
      v5 = *((v18 + 0x42a) as *mut u16);
      v15 = v5 as u64 * 0x18;
      v20 = 0xffffffffffffffff;
      v17 = v18 + 8;
      v10 = (v18 + 200) as *mut u64;
      loop {
        v16 = v10;
        if v15 == 0 {
          v20 = v5 as u64;
          /* kuna: unstructured goto to label_10200c1b8 */ panic!("kuna: unstructured goto to label_10200c1b8");
        }
        v2 = v17 + 0x18;
        v4 = *((v17 + 0x10) as *mut u64);
        v3 = v13;
        if v4 <= v13 {
          v3 = v4;
        }
        v9 = memcmp(v21,*((v17 + 8) as *mut *mut ()),v3);
        v17 = v13 - v4;
        if v9 != 0 {
          v17 = v9 as i64;
        }
        v1 = 0 < v17;
        if v17 <= -1 {
          v1 = 0xff;
        }
        v20 += 1;
        v15 -= 0x18;
        v17 = v2;
        v10 = &mut v16[9];
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        break;
      }
// label_10200c1b8:
      if v23 == 0 {
        /* kuna: unstructured goto to label_10200c3cc */ panic!("kuna: unstructured goto to label_10200c3cc");
      }
      v18 = *((v18 + v20 * 8 + 0x430) as *mut i64);
      v23 -= 1;
    }
    if v16[9] as *mut i64 == v14 {
      if *a1 != -1 { // branch-flip
        *(&mut v16[0x11] as *mut u8) = 2;
        __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids(&mut v6,a1[1],a1[2]);
        v18 = v16[0xc];
        if v18 != 0 {
          v17 = v16[0xe];
          if v17 != 0 {
            v19 = v16[0xb] as *mut i64;
            v12 = &mut v19[1];
            v15 = *v19;
            v13 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
            loop {
              while v13 == 0 {
                v11 = &mut v12[1];
                v15 = *v12;
                v19 = &mut v19[-0x10];
                v13 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
                v12 = v11;
              }
              v20 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
              v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
              v10 = (v19 as i64 + (LZCOUNT(v20 >> 0x20 | v20 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
              v11 = *v10 as *mut i64;
              v15 = *v11;
              *v11 = v15 + -1;
              LORelease();
              if v15 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v10);
              }
              v13 = v13 - 1 & v13;
              v17 -= 1;
              if !(v17 != 0) {
                break;
              }
            }
          }
          v17 = v18 * 0x11 + 0x19;
          if v17 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16[0xb] + v18 * -0x10 + -0x10,v17,8);
          }
        }
        v16[0xd] = v28 as u64;
        v16[0xe] = v29;
        v16[0xf] = v30;
        v16[0x10] = v31;
        v16[0xb] = v6 as u64;
        v16[0xc] = v27;
      }
      else {
        __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1y_17agent_connections14ForegroundWorkEE6removeB18_ECskBvt0J3yUNa_11acp_harness(&mut v6,a3 as i64 + 0x498,&mut v7);
        if v32 != 0xff {
          v18 = *v6;
          *v6 = v18 + -1;
          LORelease();
          if v18 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCslNuI3ivjBNK_10acp_client7session12SessionEventEEp6OutputNtNtB1s_17agent_connections14ForegroundWorkNtNtBO_6marker4SyncNtB37_4SendEL_E9drop_slowB1s_(&mut v6);
          }
          if v29 != 0 {
            if v31 != 0 {
              v19 = &mut v28[1];
              v18 = *v28;
              v13 = CONCAT17(-(0 <= v18),CONCAT16(-(b'\0' <= (((v18 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v18 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v18 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v18 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v18 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v18 as u64) >> 8) as u8)),-(b'\0' <= (v18 as u8))))))))) & 0x8080808080808080;
              v14 = v28;
              v18 = v31;
              loop {
                while v13 == 0 {
                  v12 = &mut v19[1];
                  v17 = *v19;
                  v14 = &mut v14[-0x10];
                  v13 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
                  v19 = v12;
                }
                v20 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
                v20 = (v20 & 0xffff0000ffff0000) >> 0x10 | (v20 & 0xffff0000ffff) << 0x10;
                v10 = (v14 as i64 + (LZCOUNT(v20 >> 0x20 | v20 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
                v12 = *v10 as *mut i64;
                v17 = *v12;
                *v12 = v17 + -1;
                LORelease();
                if v17 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v10);
                }
                v13 = v13 - 1 & v13;
                v18 -= 1;
                if !(v18 != 0) {
                  break;
                }
              }
            }
            v18 = v29 * 0x11 + 0x19;
            if v18 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v28[v29 * -2 + -2],v18,8);
            }
          }
          v14 = v8;
        }
      }
    }
  }
// label_10200c3cc:
  v18 = a1[9];
  v17 = a1[10];
  v15 = a1[0xb];
  a0[8] = a1[8];
  a0[9] = v18;
  a0[10] = v17;
  a0[0xb] = v15;
  v18 = a1[0xd];
  a0[0xc] = a1[0xc];
  a0[0xd] = v18;
  a0[0xe] = a1[0xe];
  v18 = a1[1];
  v17 = a1[2];
  v15 = a1[3];
  *a0 = *a1;
  a0[1] = v18;
  a0[2] = v17;
  a0[3] = v15;
  v22 = *(&mut a1[6] as *mut [u8; 16]);
  *(&mut a0[4] as *mut [u8; 16]) = *(&mut a1[4] as *mut [u8; 16]);
  *(&mut a0[6] as *mut [u8; 16]) = v22;
  v18 = *v14;
  *v14 = v18 + -1;
  LORelease();
  if v18 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCslNuI3ivjBNK_10acp_client7session12SessionEventEEp6OutputNtNtB1s_17agent_connections14ForegroundWorkNtNtBO_6marker4SyncNtB37_4SendEL_E9drop_slowB1s_(&mut v8);
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v7,1);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10200c874; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE4liveCskBvt0J3yUNa_11acp_harness
// Demangled: <acp_client::session::Sessions<acp_client::agent_connections::ForegroundWork>>::live
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE4liveCskBvt0J3yUNa_11acp_harness(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut (), mut a3: u64)
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x28 | x8
  let mut v3: i64; // x20 | x24 | x8
  let mut v4: u64; // x19 | x2 | x8
  let mut v5: u64; // x8
  let mut v6: i32; // w0
  let mut v7: *mut (); // x0 | x22
  let mut v8: i64; // x28 | x8
  let mut v9: i64; // x22
  let mut v10: i64; // x23
  let mut v11: u64; // x23 | x8
  let mut v12: i64; // x24
  let mut v13: u64; // x25
  let mut v14: u64; // x25 | x26
  let mut v15: i64; // x27
  
  if *((a1 as i64 + 0x4b0) as *mut u8) & 1 != 0 {
    *a0 = 1;
    return;
  }
  if *((a1 as i64 + 0x40) as *mut i64) == -1 {
    *a0 = 0;
    return;
  }
  v9 = *((a1 as i64 + 0x498) as *mut i64);
  if v9 != 0 {
    v10 = *((a1 as i64 + 0x4a0) as *mut i64);
    loop {
      v14 = *((v9 + 0x42a) as *mut u16) as u64;
      v15 = v14 * 0x18;
      v13 = 0xffffffffffffffff;
      v8 = v9 + 8;
      v3 = v9 + 200;
      loop {
        v12 = v3;
        if v15 == 0 {
          /* kuna: unstructured goto to label_10200c940 */ panic!("kuna: unstructured goto to label_10200c940");
        }
        v2 = v8 + 0x18;
        v5 = *((v8 + 0x10) as *mut u64);
        v4 = a3;
        if v5 <= a3 {
          v4 = v5;
        }
        v6 = memcmp(a2,*((v8 + 8) as *mut *mut ()),v4);
        v3 = a3 - v5;
        if v6 != 0 {
          v3 = v6 as i64;
        }
        v1 = 0 < v3;
        if v3 <= -1 {
          v1 = 0xff;
        }
        v3 = v12 + 0x48;
        v13 += 1;
        v15 -= 0x18;
        v8 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      v14 = v13;
      if v1 == b'\0' {
        if *((v12 + 0x88) as *mut u8) == 0x2 {
          *a0 = 0xffffffffffffffff;
          a0[1] = v3;
          return;
        }
        if 0 <= (a3 as i64) {
          /* kuna: unstructured goto to label_10200c9c0 */ panic!("kuna: unstructured goto to label_10200c9c0");
        }
        /* kuna: unstructured goto to label_10200c9b0 */ panic!("kuna: unstructured goto to label_10200c9b0");
      }
// label_10200c940:
      if v10 == 0 {
        break;
      }
      v9 = *((v9 + v14 * 8 + 0x430) as *mut i64);
      v10 -= 1;
    }
  }
  if 0 <= (a3 as i64) { // branch-flip
    if a3 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
      if v7 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10200c9b4 */ panic!("kuna: unstructured goto to label_10200c9b4");
      }
      memcpy(v7,a2,a3);
    }
    else {
      v7 = 0x1 as *mut ();
    }
    v11 = 3;
  }
  else {
// label_10200c9b0:
    v11 = 0;
// label_10200c9b4:
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,a3);
// label_10200c9c0:
      if a3 == 0 {
        v7 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_10200ca00 */ panic!("kuna: unstructured goto to label_10200ca00");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
      if !(v7 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v7,a2,a3);
// label_10200ca00:
    v11 = 4;
  }
  *a0 = v11;
  a0[1] = a3;
  a0[2] = v7 as u64;
  a0[3] = a3;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10200ca30; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_5EntryNtNtB7_17agent_connections14ForegroundWorkE7deliverCskBvt0J3yUNa_11acp_harness
// Demangled: <acp_client::session::Entry<acp_client::agent_connections::ForegroundWork>>::deliver
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_5EntryNtNtB7_17agent_connections14ForegroundWorkE7deliverCskBvt0J3yUNa_11acp_harness(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: i64; // x24 | x9
  let mut v2: i64; // x19 | x23 | x24
  let mut v3: u64; // tmp
  let mut v4: i64; // d0 | stack - 0x768
  let mut v5: [u8; 512]; // stack - 0x968
  let mut v6: [u8; 648]; // stack - 0x2e8
  let mut v7: u64; // stack - 0x310 | x8
  let mut v8: *mut u64; // x0
  let mut v9: i64; // stack - 0x980 | x10 | x8 | x9
  let mut v10: *mut i64; // x28 | x8
  let mut v11: i64; // stack - 0x2f8 | x21
  let mut v12: i64; // stack - 0x2f0 | x22
  let mut v13: *mut i64; // x25 | x28
  let mut v14: u64; // x26
  let mut v15: i64; // x1 | x27
  let mut v16: *mut i64; // x28
  let mut v17: i64; // d0 | tmp_ldxn | x8
  let mut v18: i64; // q0 | stack - 0x760
  let mut v19: i64; // d1 | stack - 0x758
  let mut v20: i64; // q1 | stack - 0x750
  let mut v21: i64; // d0 | stack - 0x748
  let mut v22: i64; // q0 | stack - 0x740
  let mut v23: i64; // stack - 0x308 | x23 | x24
  let mut v24: i64; // stack - 0x300 | x23 | x24
  let mut v25: i64; // stack - 0x2f8 | x21
  let mut v26: i64; // stack - 0x2f0 | x22
  
  v1 = *a1;
  v2 = a1[1];
  if v1 != -1 { // branch-flip
    v11 = a1[2];
    v12 = a1[3];
    if v1 == 0xd {
      __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids(&mut v4,v11,v12);
      v9 = a0[3];
      if v9 != 0 {
        v15 = a0[5];
        if v15 != 0 {
          v13 = a0[2] as *mut i64;
          v16 = &mut v13[1];
          v17 = *v13;
          v14 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
          loop {
            while v14 == 0 {
              v10 = &mut v16[1];
              v17 = *v16;
              v13 = &mut v13[-0x10];
              v14 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
              v16 = v10;
            }
            v3 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v8 = (v13 as i64 + (LZCOUNT(v3 >> 0x20 | v3 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
            v10 = *v8 as *mut i64;
            v17 = *v10;
            *v10 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
            }
            v14 = v14 - 1 & v14;
            v15 -= 1;
            if !(v15 != 0) {
              break;
            }
          }
        }
        v15 = v9 * 0x11 + 0x19;
        if v15 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[2] + v9 * -0x10 + -0x10,v15,8);
        }
      }
      a0[2] = v4;
      a0[3] = v18;
      a0[4] = v19;
      a0[5] = v20;
      a0[6] = v21;
      a0[7] = v22;
    }
    memcpy(v5,&mut a1[4],0x200);
    v7 = 0x8000000000000000;
    v24 = v2;
    v23 = v1;
  }
  else {
    v24 = a1[2];
    v11 = a1[3];
    v12 = a1[4];
    v7 = 0x8000000000000001;
    v23 = v2;
  }
  v1 = *a0;
  v2 = a0[1];
  v9 = *((v2 + 0x10) as *mut i64);
  v25 = v11;
  v26 = v12;
  memcpy(v6,v5,0x200);
  (**((v2 + 0x28) as *mut *mut *const ()))(&mut v4,v1 + (v9 - 1 & 0xfffffffffffffff0) + 0x10,&mut v7);
  __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(a2,&mut v4);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x102098e34; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client10connectionINtB2_10ConnectionNtNtB4_17agent_connections14ForegroundWorkE7enqueueCskBvt0J3yUNa_11acp_harness
// Demangled: <acp_client::connection::Connection<acp_client::agent_connections::ForegroundWork>>::enqueue
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client10connectionINtB2_10ConnectionNtNtB4_17agent_connections14ForegroundWorkE7enqueueCskBvt0J3yUNa_11acp_harness(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: *mut u64)
{
  let mut v1: u64; // x10
  let mut v2: u64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut u64; // tmp_stxn | x0
  let mut v6: i64; // x12 | x9
  let mut v7: i64; // x22
  
  v7 = *((a1 as i64 + 0x10) as *mut i64);
  if v7 != 0 {
    v6 = *((v7 + 0x20) as *mut u64);
    while v6 <= -1 {
      if (v6 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCLAUDE_mdCLAUDE_local_mdAGENTS_md_claude_CLAUDE_mdsessionUpdateadditional_directoriesMCP_transport_,0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      v1 = v6 + 1;
      v2 = *((v7 + 0x20) as *mut u64);
      v3 = v2 == v6;
      v6 = v2;
      if v3 {
        *((v7 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
        if v5 != core::ptr::null_mut__ {
          *v5 = a2;
          v5[1] = a3 as u64;
          v5[2] = 0;
          LOAcquire();
          v4 = *((v7 + 0x10) as *mut i64);
          *((v7 + 0x10) as *mut i64) = v5 as i64;
          LORelease();
          *((v4 + 0x10) as *mut *mut u64) = v5;
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v7 + 0x30);
          *a0 = 0xffffffffffffffff;
          return;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
      }
    }
  }
  if *a3 as *mut *const () != core::ptr::null_mut__ {
    (*(*a3 as *mut *const ()))(a2);
  }
  if a3[1] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2,a3[1],a3[2]);
  }
  *a0 = 0x800000000000000a;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10209b778; symbol: __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness
// Demangled: <acp_client::dispatch_queue::DispatchSender<acp_client::agent_connections::ForegroundWork>>::send
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: u64; // x10
  let mut v2: u64; // x12 | x9
  let mut v3: bool; // tmp
  let mut v4: i64; // stack - 0x4b8 | x8
  let mut v5: [u64; 2]; // stack - 0x58
  let mut v6: u8; // stack - 0x41
  let mut v7: i64; // tmp_ldxn | x8
  let mut v8: *mut (); // tmp_stxn | x0 | x20
  let mut v9: i64; // x12 | x9
  let mut v10: i64; // x21
  let mut v11: *mut u8; // stack - 0x4b0
  let mut v12: u64; // d0 | ram 0x107801810 | stack - 0x4a8
  let mut v13: u64; // q0 | ram 0x107801818 | stack - 0x4a0
  let mut v14: *mut u8; // stack - 0x498
  let mut v15: u64; // d0 | ram 0x107deb190 | stack - 0x490
  let mut v16: u64; // q0 | ram 0x107deb198 | stack - 0x488
  let mut v17: *mut u8; // stack - 0x480
  let mut v18: u64; // stack - 0x478
  let mut v19: u64; // d0 | ram 0x107dc9ce8 | stack - 0x470
  let mut v20: *mut u8; // stack - 0x468
  let mut v21: u64; // stack - 0x460
  let mut v22: *mut u64; // stack - 0x458 | x8
  let mut v23: u64; // stack - 0x450
  let mut v24: u8; // stack - 0x60
  
  v10 = *a0;
  if v10 != 0 { // branch-flip
    v9 = *((v10 + 0x20) as *mut u64);
    loop {
      if 0 <= v9 {
        /* kuna: unstructured goto to label_10209b824 */ panic!("kuna: unstructured goto to label_10209b824");
      }
      if (v9 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateCLAUDE_mdCLAUDE_local_mdAGENTS_md_claude_CLAUDE_mdsessionUpdateadditional_directoriesMCP_transport_,0x46,0x10960b170);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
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
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x460,8) as *mut ();
    if v8 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x460);
    }
    memcpy(v8,a1,0x458);
    *((v8 as i64 + 0x458) as *mut u64) = 0;
    LOAcquire();
    v7 = *((v10 + 0x10) as *mut i64);
    *((v10 + 0x10) as *mut i64) = v8 as i64;
    LORelease();
    *((v7 + 0x458) as *mut *mut ()) = v8;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v10 + 0x30);
    v4 = -4;
  }
  else {
// label_10209b824:
    memcpy(&mut v4,a1,0x458);
    v24 = 1;
    if v4 != -4 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&mut v4);
      if dat_109a3e0f8 <= 3 {
        return;
      }
      v5[0] = 0;
      v17 = _acp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v18 = 0x1a;
      v20 = _Dropped_an_ACP_event_because_its_dispatch_queue_closedacp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v21 = 0x6d;
      v4 = 0;
      v11 = _acp_client::dispatch_queueinvalid_keyUntitled_threadclaudeCode_;
      v12 = dat_107801810;
      v13 = dat_107801818;
      v14 = _crates_acp_client_src_dispatch_queue_rs_;
      v15 = dat_107deb190;
      v16 = dat_107deb198;
      v19 = dat_107dc9ce8;
      v22 = v5;
      v23 = 0x109609f68;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v6,&mut v4);
      return;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6result6ResultuINtNtCs5IxHEF41lnq_15futures_channel4mpsc12TrySendErrorINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1W_17agent_connections14ForegroundWorkEEEECskBvt0J3yUNa_11acp_harness(&mut v4);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c7784; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB2_20AgentConnectionError19is_connection_ended
// Demangled: <acp_client::agent_connections::AgentConnectionError>::is_connection_ended
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB2_20AgentConnectionError19is_connection_ended(mut a0: *mut u64) -> bool
{
  let mut v1: u64; // x8 | x9
  let mut v2: i64; // x10
  
  v1 = *a0;
  v2 = v1 + 0x7ffffffffffffff5;
  if v1 <= 0x800000000000000a {
    v2 = 5;
  }
  if v2 != 6 {
    if v2 == 5 {
      return v1 == 0x800000000000000a;
    }
    return v2 == 3;
  }
  if a0[1] == 1 {
    return 1;
  }
  if (a0[1] == 6 && (v1 = a0[2], __RNvNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc28is_incoming_transport_closed(v1 + 0x10) & 1 != 0)) {
    return 1;
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c780c; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations5begin
// Demangled: <acp_client::session::PendingCreations>::begin
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations5begin(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u8; // w16
  let mut v2: [u8; 32]; // stack - 0x40
  let mut v3: *mut i64; // stack - 0x68 | x10 | x9
  let mut v4: u64; // x8
  let mut v5: i64; // x11
  let mut v6: u64; // stack - 0x48 | x12 | x13
  let mut v7: u64; // x12 | x13
  let mut v8: i64; // x15
  let mut v9: u64; // x13 | x16
  let mut v10: u64; // stack - 0x60 | x8
  let mut v11: i64; // d0 | stack - 0x58 | x14 | x9
  let mut v12: u64; // q0 | stack - 0x50
  let mut v13: u64; // stack - 0x48 | x12 | x13
  
  if *((a1 as i64 + 0x18) as *mut i64) == -1 {
    __RNCNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB4_16PendingCreations5begin0B6_(&mut v3);
    a0[2] = v11;
    a0[3] = v12;
    *a0 = v3 as u64;
    a0[1] = v10;
    return;
  }
  v10 = *((a1 as i64 + 0x18) as *mut i64) + 1;
  v3 = (a1 as i64 + 0x20) as *mut i64;
  v11 = *v3;
  *((a1 as i64 + 0x18) as *mut u64) = v10;
  if v11 != 0 {
    v5 = *((a1 as i64 + 0x28) as *mut i64);
    loop {
      v8 = (*((v11 + 0x62) as *mut u16) as u64) << 3;
      v9 = 0;
      loop {
        v7 = v9;
        v6 = *((v11 + 0x62) as *mut u16) as u64;
        if v8 == 0 {
          /* kuna: unstructured goto to label_1035c788c */ panic!("kuna: unstructured goto to label_1035c788c");
        }
        v9 = *((v11 + v7 * 8 + 8) as *mut u64);
        v1 = v9 < v10;
        if v10 < v9 {
          v1 = 0xff;
        }
        v8 -= 8;
        v9 = v7 + 1;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        *((v11 + v7 + 1 + 99) as *mut u8) = 0;
        *a0 = 0xffffffffffffffff;
        a0[1] = v10;
        return;
      }
      v6 = v7;
// label_1035c788c:
      if v5 == 0 {
        break;
      }
      v11 = *((v11 + v6 * 8 + 0x70) as *mut i64);
      v5 -= 1;
    }
  }
  v12 = 0;
  v13 = v6;
  __RNvMs4_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_11VacantEntryybE12insert_entryCslNuI3ivjBNK_10acp_client(v2,&mut v3,0);
  v4 = *((a1 as i64 + 0x18) as *mut u64);
  *a0 = 0xffffffffffffffff;
  a0[1] = v4;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c7920; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations6buffer
// Demangled: <acp_client::session::PendingCreations>::buffer
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations6buffer(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: u64) // return-dupe x5
{
  let mut v1: *mut u16; // tmp
  let mut v2: u64; // x9
  let mut v3: u64; // stack - 0x88 | x1
  let mut v4: *mut u64; // stack - 0x70 | x8
  let mut v5: u8; // stack - 0x51
  let mut v6: i64; // stack - 0x80 | x0 | x25
  let mut v7: *mut (); // x0 | x23
  let mut v8: u64; // x8
  let mut v9: *mut u64; // x8
  let mut v10: *mut i64; // x10 | x11
  let mut v11: *mut i64; // x10 | x11 | x12
  let mut v12: *mut i64; // x10 | x11 | x12
  let mut v13: u64; // x13 | x8 | x9
  let mut v14: *mut i64; // x13
  let mut v15: u64; // stack - 0x78 | x19
  let mut v16: u64; // x21
  let mut v17: u64; // x22 | x23
  let mut v18: u64; // x13 | x24 | x9
  let mut v19: i64; // stack - 0x80 | x0
  let mut v20: u64; // stack - 0x78 | x19
  let mut v21: u64; // stack - 0x68
  let mut v22: u64; // stack - 0x60
  
  v17 = a0[6];
  if v17 == 0 {
    return;
  }
  v18 = a0[2];
  if 0x80 <= v18 {
    v10 = a0[4] as *mut i64;
    if v10 == core::ptr::null_mut__ {
      return;
    }
    v11 = core::ptr::null_mut__;
    v18 = a0[5];
    loop {
      if v11 != core::ptr::null_mut__ { // branch-flip
        if v18 < *((v11 as i64 + 0x62) as *mut u16) {
          /* kuna: unstructured goto to label_1035c799c */ panic!("kuna: unstructured goto to label_1035c799c");
        }
// label_1035c79c8:
        loop {
          v12 = *v11 as *mut i64;
          a2 = v16;
          if v12 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1035c7cfc */ panic!("kuna: unstructured goto to label_1035c7cfc");
          }
          v10 = (v10 as i64 + 1) as *mut i64;
          v1 = &mut v11[0xc] as *mut u16;
          v18 = *v1 as u64;
          v11 = v12;
          if !(*((v12 as i64 + 0x62) as *mut u16) <= *v1) {
            break;
          }
        }
      }
      else {
        while  {
          v11 = v10;
          v18 != 0
        } {
          v18 -= 1;
          v10 = v11[0xe] as *mut i64;
        }
        v10 = core::ptr::null_mut__;
        v18 = 0;
        if *((v11 as i64 + 0x62) as *mut i16) == 0 {
          /* kuna: unstructured goto to label_1035c79c8 */ panic!("kuna: unstructured goto to label_1035c79c8");
        }
// label_1035c799c:
        v12 = v11;
      }
      if v10 != core::ptr::null_mut__ { // branch-flip
        v14 = &mut v12[v18 + 0xf];
        loop {
          v11 = *v14 as *mut i64;
          v14 = &mut v11[0xe];
          v10 = (v10 as i64 + -1) as *mut i64;
          if !(v10 != core::ptr::null_mut__) {
            break;
          }
        }
        v13 = 0;
      }
      else {
        v13 = v18 + 1;
        v11 = v12;
      }
      v10 = core::ptr::null_mut__;
      *((v12 as i64 + v18 + 100) as *mut u8) = 1;
      v17 -= 1;
      v18 = v13;
      if v17 == 0 {
        return;
      }
    }
  }
  v3 = 0;
  v19 = 1;
  v22 = 0x60000020;
  v4 = &mut v3;
  v20 = 0;
  v21 = 0x1096ef218;
  if __RNvXs_NtCsiplOEWqr4uH_10serde_json5valueNtB4_5ValueNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a3,&mut v4) != 0 {
    /* kuna: unstructured goto to label_1035c7d08 */ panic!("kuna: unstructured goto to label_1035c7d08");
  }
  v15 = v20;
  v6 = v19;
  if v3 <= v20 {
// label_1035c7a70:
    v8 = a0[7];
    v13 = 0;
    if v8 <= 0x100000 {
      v13 = 0x100000 - v8;
    }
    v2 = v13 - a2;
// label_1035c7a84:
    if v13 < a2 {
      v10 = a0[4] as *mut i64;
      if v10 != core::ptr::null_mut__ {
        v18 = a0[5];
        v11 = core::ptr::null_mut__;
// label_1035c7ac0:
        loop {
          if v11 != core::ptr::null_mut__ { // branch-flip
            v13 = v18;
            if v18 < *((v11 as i64 + 0x62) as *mut u16) {
              /* kuna: unstructured goto to label_1035c7ad0 */ panic!("kuna: unstructured goto to label_1035c7ad0");
            }
// label_1035c7afc:
            loop {
              v12 = *v11 as *mut i64;
              if v12 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1035c7cfc */ panic!("kuna: unstructured goto to label_1035c7cfc");
              }
              v10 = (v10 as i64 + 1) as *mut i64;
              v1 = &mut v11[0xc] as *mut u16;
              v13 = *v1 as u64;
              v11 = v12;
              if !(*((v12 as i64 + 0x62) as *mut u16) <= *v1) {
                break;
              }
            }
          }
          else {
            while  {
              v11 = v10;
              v18 != 0
            } {
              v18 -= 1;
              v10 = v11[0xe] as *mut i64;
            }
            v10 = core::ptr::null_mut__;
            v13 = 0;
            if *((v11 as i64 + 0x62) as *mut i16) == 0 {
              /* kuna: unstructured goto to label_1035c7afc */ panic!("kuna: unstructured goto to label_1035c7afc");
            }
// label_1035c7ad0:
          }
          if v10 != core::ptr::null_mut__ {
            v14 = &mut v11[v13 + 0xf];
            loop {
              v12 = *v14 as *mut i64;
              v14 = &mut v12[0xe];
              v10 = (v10 as i64 + -1) as *mut i64;
              if !(v10 != core::ptr::null_mut__) {
                break;
              }
            }
            v18 = 0;
            v10 = core::ptr::null_mut__;
            *((v11 as i64 + v13 + 100) as *mut u8) = 1;
            v17 -= 1;
            v11 = v12;
            if v17 == 0 {
              break;
            }
            /* kuna: unstructured goto to label_1035c7ac0 */ panic!("kuna: unstructured goto to label_1035c7ac0");
          }
          v18 = v13 + 1;
          v10 = core::ptr::null_mut__;
          *((v11 as i64 + v13 + 100) as *mut u8) = 1;
          v17 -= 1;
          if !(v17 != 0) {
            break;
          }
        }
      }
      if v15 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v15,1); // return-dupe
      return;
    }
    if v2 < v15 {
      v10 = a0[4] as *mut i64;
      if v10 != core::ptr::null_mut__ {
        v11 = core::ptr::null_mut__;
        v18 = a0[5];
        loop {
          if v11 != core::ptr::null_mut__ { // branch-flip
            if v18 < *((v11 as i64 + 0x62) as *mut u16) {
              /* kuna: unstructured goto to label_1035c7bcc */ panic!("kuna: unstructured goto to label_1035c7bcc");
            }
// label_1035c7bf8:
            loop {
              v12 = *v11 as *mut i64;
              if v12 == core::ptr::null_mut__ {
                /* kuna: unstructured goto to label_1035c7cfc */ panic!("kuna: unstructured goto to label_1035c7cfc");
              }
              v10 = (v10 as i64 + 1) as *mut i64;
              v1 = &mut v11[0xc] as *mut u16;
              v18 = *v1 as u64;
              v11 = v12;
              if !(*((v12 as i64 + 0x62) as *mut u16) <= *v1) {
                break;
              }
            }
          }
          else {
            while  {
              v11 = v10;
              v18 != 0
            } {
              v18 -= 1;
              v10 = v11[0xe] as *mut i64;
            }
            v10 = core::ptr::null_mut__;
            v18 = 0;
            if *((v11 as i64 + 0x62) as *mut i16) == 0 {
              /* kuna: unstructured goto to label_1035c7bf8 */ panic!("kuna: unstructured goto to label_1035c7bf8");
            }
// label_1035c7bcc:
            v12 = v11;
          }
          if v10 != core::ptr::null_mut__ { // branch-flip
            v14 = &mut v12[v18 + 0xf];
            loop {
              v11 = *v14 as *mut i64;
              v14 = &mut v11[0xe];
              v10 = (v10 as i64 + -1) as *mut i64;
              if !(v10 != core::ptr::null_mut__) {
                break;
              }
            }
            v13 = 0;
          }
          else {
            v13 = v18 + 1;
            v11 = v12;
          }
          v10 = core::ptr::null_mut__;
          *((v12 as i64 + v18 + 100) as *mut u8) = 1;
          v17 -= 1;
          v18 = v13;
          if !(v17 != 0) {
            break;
          }
        }
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v15,1);
      return;
    }
    a0[7] = v15 + a2 + v8;
    if a2 == 0 {
      v7 = 0x1 as *mut ();
      v17 = a0[3];
      v13 = *a0;
// label_1035c7cf4:
      if v18 == v13 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCslNuI3ivjBNK_10acp_client7session17EarlyNotificationE8grow_oneBQ_(a0);
      }
      v9 = (a0[1] + v18 * 0x28) as *mut u64;
      *v9 = v7 as u64;
      v9[1] = a2;
      v9[2] = v6;
      v9[3] = v15;
      v9[4] = v17;
      a0[2] = v18 + 1;
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
    if v7 != core::ptr::null_mut__ {
      memcpy(v7,a1,a2);
      v17 = a0[3];
      v13 = *a0;
      /* kuna: unstructured goto to label_1035c7cf4 */ panic!("kuna: unstructured goto to label_1035c7cf4");
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if v20 == 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v3,1);
    v6 = 1;
    v8 = a0[7];
    v13 = 0;
    if v8 <= 0x100000 {
      v13 = 0x100000 - v8;
    }
    v2 = v13 - a2;
    /* kuna: unstructured goto to label_1035c7a84 */ panic!("kuna: unstructured goto to label_1035c7a84");
  }
  v6 = __RNvCs1njKG4L9aB3_7___rustc14___rust_realloc(v19,v3,1,v20);
  if v6 != 0 {
    /* kuna: unstructured goto to label_1035c7a70 */ panic!("kuna: unstructured goto to label_1035c7a70");
  }
// label_1035c7d2c:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v15);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(1,a2);
// label_1035c7cfc:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096ef070);
// label_1035c7d08:
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorTask::poll__downcast_type_mismatchACP_connection_store_stoppedACP_agent_connection_endedAfterFailureUpdateUpdateFailed_,0x37,&mut v5,0x1096ef138,0x1096ef248);
  /* kuna: unstructured goto to label_1035c7d2c */ panic!("kuna: unstructured goto to label_1035c7d2c");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c7d44; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations8complete
// Demangled: <acp_client::session::PendingCreations>::complete
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations8complete(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: u8; // w14
  let mut v2: bool; // tmp
  let mut v3: *mut u64; // stack - 0x4d8 | x10 | x8
  let mut v4: u64; // stack - 0x478 | stack - 0x498 | x27
  let mut v5: bool; // tmp
  let mut v6: u32; // stack - 0x4e4 | w1
  let mut v7: i64; // stack - 0x288 | stack - 0x4f8 | x10 | x20 | x8
  let mut v8: u64; // d0 | stack - 0x478 | stack - 0x498 | x27
  let mut v9: [u8; 512]; // stack - 0x260
  let mut v10: i64; // d0 | stack - 0x4b0 | x8
  let mut v11: i64; // stack - 0x4a0 | stack - 0x4f0 | x10 | x19 | x8 | x9
  let mut v12: *mut u64; // stack - 0x278 | stack - 0x4d8 | x0 | x10 | x19 | x21 | x8 | x9
  let mut v13: *mut i64; // stack - 0x270 | x19 | x8
  let mut v14: *mut u64; // stack - 0x4d8 | x10 | x21 | x8 | x9
  let mut v15: i64; // stack - 0x280 | stack - 0x470 | stack - 0x490 | x26 | x9
  let mut v16: i64; // stack - 0x288 | x10 | x8 | x9
  let mut v17: u64; // x11 | x19 | x24 | x9
  let mut v18: i64; // x12
  let mut v19: i64; // stack - 0x4a0 | x13 | x20
  let mut v20: u64; // x14 | x19
  let mut v21: i64; // stack - 0x288 | stack - 0x4f8 | x10 | x12 | x20
  let mut v22: *mut (); // x28
  let mut v23: i64; // stack - 0x280 | stack - 0x500 | x8 | x9
  let mut v24: u32; // stack - 0x4e4 | w1 | w9
  let mut v25: u64; // stack - 0x4c8 | x8
  let mut v26: i64; // q0 | stack - 0x4a8 | x8
  let mut v27: i64; // stack - 0x4a0 | x19 | x20 | x8
  let mut v28: i64; // q0 | stack - 0x470 | stack - 0x490 | x26
  let mut v29: u64; // d1 | stack - 0x488
  let mut v30: u64; // q1 | stack - 0x480
  let mut v31: u64; // d3 | stack - 0x478 | stack - 0x498 | x27
  let mut v32: i64; // q3 | stack - 0x470 | stack - 0x490 | x26
  let mut v33: u64; // d2 | stack - 0x468
  let mut v34: u64; // q2 | stack - 0x460
  let mut v35: u64; // d0 | stack - 0x458
  let mut v36: u64; // q0 | stack - 0x450
  let mut v37: u64; // d1 | stack - 0x448
  let mut v38: u64; // q1 | stack - 0x440
  let mut v39: u64; // stack - 0x438 | x8
  let mut v40: *mut i64; // d0 | stack - 0x270 | stack - 0x2a0
  let mut v41: i64; // q0 | stack - 0x268 | stack - 0x298
  let mut v42: i64; // stack - 0x280 | x8 | x9
  let mut v43: *mut u64; // stack - 0x278 | x19 | x8
  let mut v44: *mut i64; // d0 | stack - 0x270 | x19
  let mut v45: i64; // q0 | stack - 0x268
  
  v13 = &mut a1[4];
  v11 = *v13;
  if v11 != 0 {
    v15 = a1[5];
    v16 = v11;
    loop {
      v17 = *((v16 + 0x62) as *mut u16) as u64;
      v19 = v17 << 3;
      v21 = 1;
      loop {
        v18 = v21;
        if v19 == 0 {
          /* kuna: unstructured goto to label_1035c7dd0 */ panic!("kuna: unstructured goto to label_1035c7dd0");
        }
        v20 = *((v16 + v18 * 8) as *mut u64);
        v1 = v20 < a2;
        if a2 < v20 {
          v1 = 0xff;
        }
        v19 -= 8;
        v21 = v18 + 1;
        if !(v1 == 0x1) {
          break;
        }
      }
      if v1 == b'\0' {
        v43 = (v18 + -1) as *mut u64;
        v7 = v16;
        v42 = v15;
        v44 = v13;
        v24 = SUB164(__RNvMs5_NtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map5entryINtB5_13OccupiedEntryybE9remove_kvCslNuI3ivjBNK_10acp_client(&mut v7),8);
        v11 = *v13;
        v6 = v24;
        /* kuna: unstructured goto to label_1035c7e08 */ panic!("kuna: unstructured goto to label_1035c7e08");
      }
      v17 = v18 - 1;
// label_1035c7dd0:
      if v15 == 0 {
        /* kuna: unstructured goto to label_1035c7e48 */ panic!("kuna: unstructured goto to label_1035c7e48");
      }
      v16 = *((v16 + v17 * 8 + 0x70) as *mut i64);
      v15 -= 1;
    }
  }
  v5 = 0;
  v24 = 0;
// label_1035c7e54:
  v10 = 0;
  v26 = 8;
  v27 = 0;
  a1[7] = 0;
  v11 = *a1;
  v3 = a1[1] as *mut u64;
  v16 = a1[2];
  *a1 = 0;
  a1[1] = 8;
  a1[2] = 0;
  v14 = v3; // branch-flip
  if v16 != 0 {
    v12 = v3;
    loop {
      v14 = &mut v12[5];
      v22 = *v12 as *mut ();
      if v22 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1035c80a4 */ panic!("kuna: unstructured goto to label_1035c80a4");
      }
      v17 = v12[1];
      v4 = v12[2];
      v15 = v12[3];
      v20 = v12[4];
      if ((a3 != core::ptr::null_mut__ && (v17 == a4)) && (memcmp(v22,a3,a4) == 0)) {
        if a2 <= v20 {
          v29 = 0;
          v30 = 0;
          v8 = v4;
          v28 = v15;
          v31 = v4;
          v32 = v15;
          __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v26client25UpdateSessionNotificationECslNuI3ivjBNK_10acp_client(&mut v7,&mut v8);
          v21 = v7;
          if v7 != -1 { // branch-flip
            v12 = v43;
            v23 = v42;
            v40 = v44;
            v41 = v45;
            memcpy(&mut v8,v9,0x1f8);
            v19 = v27;
            if v27 == v10 {
// label_1035c7fc0:
              v19 = v27;
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v26client25UpdateSessionNotificationNtNtCslNuI3ivjBNK_10acp_client7session12SessionErrorEE8grow_oneB2R_(&mut v10);
            }
          }
          else {
            __RNvXs6_NtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v15errorNtB5_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4from(&mut v8,v42);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
            if v12 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            v12[8] = v33;
            v12[9] = v34;
            v12[10] = v35;
            v12[0xb] = v36;
            v12[0xc] = v37;
            v12[0xd] = v38;
            *v12 = 1;
            v12[1] = 1;
            v12[2] = v8;
            v12[3] = v28;
            v12[0xe] = v39;
            v23 = 9;
            v12[4] = v29;
            v12[5] = v30;
            v12[6] = v31;
            v12[7] = v32;
            v19 = v27;
            if v27 == v10 {
              /* kuna: unstructured goto to label_1035c7fc0 */ panic!("kuna: unstructured goto to label_1035c7fc0");
            }
          }
          v13 = (v26 + v19 * 0x220) as *mut i64;
          *v13 = v21;
          v13[1] = v23;
          v13[2] = v12 as i64;
          v13[3] = v40 as i64;
          v13[4] = v41;
          memcpy(&mut v13[5],&mut v8,0x1f8);
          v27 = v19 + 1;
        }
// label_1035c8004:
        if v17 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v17,1);
        }
        if v15 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v15,1);
        }
      }
      else {
        v2 = 0;
        if v25 <= v20 {
          v2 = v5;
        }
        if !v2 {
          /* kuna: unstructured goto to label_1035c8004 */ panic!("kuna: unstructured goto to label_1035c8004");
        }
        a1[7] = v15 + v17 + a1[7];
        v21 = a1[2];
        if v21 == *a1 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCslNuI3ivjBNK_10acp_client7session17EarlyNotificationE8grow_oneBQ_(a1);
        }
        v12 = (a1[1] + v21 * 0x28) as *mut u64;
        *v12 = v22 as u64;
        v12[1] = v17;
        v12[2] = v4;
        v12[3] = v15;
        v12[4] = v20;
        a1[2] = v21 + 1;
      }
      v12 = v14;
      if !(v14 != &mut v3[v16 * 5]) {
        break;
      }
    }
  }
  else {
// label_1035c80a4:
    v17 = &mut v3[v16 * 5] as i64 - v14 as i64;
    if v17 != 0 {
      v17 /= 0x28;
      v14 = &mut v14[2];
      loop {
        if v14[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[-2],v14[-1],1);
        }
        if v14[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v14,v14[1],1);
        }
        v14 = &mut v14[5];
        v17 -= 1;
        if !(v17 != 0) {
          break;
        }
      }
    }
  }
  if v11 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v11 * 0x28,8);
  }
  v11 = v27;
  if (a3 != core::ptr::null_mut__) & v24 != 0 {
    if v27 == v10 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v26client25UpdateSessionNotificationNtNtCslNuI3ivjBNK_10acp_client7session12SessionErrorEE8grow_oneB2R_(&mut v10);
    }
    v14 = (v26 + v11 * 0x220) as *mut u64;
    *v14 = dat_107dc86d0;
    v14[1] = dat_107dc86d8;
    v27 = v11 + 1;
  }
  *a0 = v10;
  a0[1] = v26;
  a0[2] = v27;
  return;
// label_1035c7e48:
  v24 = 0;
  v6 = v24;
// label_1035c7e08:
  if v11 != 0 {
    v16 = a1[5];
    while v16 != 0 {
      v11 = *((v11 + 0x70) as *mut i64);
      v16 -= 1;
    }
    v24 = v6;
    if *((v11 + 0x62) as *mut i16) != 0 {
      v25 = *((v11 + 8) as *mut u64);
      v5 = 1;
      /* kuna: unstructured goto to label_1035c7e54 */ panic!("kuna: unstructured goto to label_1035c7e54");
    }
  }
  v5 = 0;
  /* kuna: unstructured goto to label_1035c7e54 */ panic!("kuna: unstructured goto to label_1035c7e54");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c81a4; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE21dispatch_notificationB7_
// Demangled: <acp_client::session::Sessions<acp_client::agent_connections::ForegroundWork>>::dispatch_notification
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE21dispatch_notificationB7_(mut a0: *mut i64, mut a1: u64, mut a2: *mut ()) -> u64
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x27 | x8
  let mut v3: u64; // x2 | x22 | x8
  let mut v4: *mut (); // x23
  let mut v5: u64; // x22
  let mut v6: u64; // x8
  let mut v7: u8; // w24
  let mut v8: *mut u64; // x28
  let mut v9: *mut *const (); // pc
  let mut v10: *mut i64; // stack - 0x280 | x8
  let mut v11: i64; // stack - 0x288 | x8
  let mut v12: u64; // stack - 0x4a8
  let mut v13: [u8; 536]; // stack - 0x4a0
  let mut v14: i32; // w0
  let mut v15: *mut i64; // x0
  let mut v16: i64; // x26 | x27 | x8
  let mut v17: i64; // stack - 0x4b8 | tmp_ldxn | x0 | x22 | x8 | x9
  let mut v18: u64; // stack - 0x4d0 | x10 | x19
  let mut v19: u64; // x19
  let mut v20: *mut i64; // x21
  let mut v21: u64; // x24
  let mut v22: i64; // stack - 0x4c8 | x25
  let mut v23: i64; // x25
  let mut v24: *mut u64; // x28
  let mut v25: u8; // wzr
  let mut v26: [u8; 16]; // x1:x0
  let mut v27: i64; // stack - 0x4c0 | x10 | x8
  let mut v28: u64; // stack - 0x278 | x9
  
  if (*((a2 as i64 + 0x10) as *mut i64) == 0xe && (v20 = *((a2 as i64 + 8) as *mut *mut i64), *v20 == 0x2f6e6f6973736573 && *((v20 as i64 + 6) as *mut i64) == 0x6574616470752f6e)) {
    v26 = __RNvXs_NtNtCsiplOEWqr4uH_10serde_json5value5indexeNtB4_5Index10index_into(_sessionIdinternal_error__entered_unreachable_code__a_rendezvous_task_was_polled_after_its_receiver_was_consumedinternal_error__entered_unreachable_code__a_rendezvous_task_was_detached_after_its_receiver_was_consumedconnection_agents_are_allowlistedACP_initialization_has_not_succeededACP_connection_is_closedACP_s_early_notification_buffer_overflowed_during_session_creation__initial_state_may_be_incompletea_Display_implementation_returned_an_error_unexpectedlyErrorTask::poll__downcast_type_mismatchACP_connection_store_stoppedACP_agent_connection_endedAfterFailureUpdateUpdateFailed_,9,a2 as i64 + 0x18);
    v15 = SUB168(v26,0);
    if (v15 != core::ptr::null_mut__ && (*v15 == -0x7ffffffffffffffd)) {
      v4 = v15[2] as *mut ();
      v5 = v15[3];
      v22 = *a0;
      if *((v22 + 0x10) as *mut u8) != b'\0' { // branch-flip
        __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v22 + 0x10,SUB168(v26,8),0xffffffff);
        v7 = *((v22 + 0x4c9) as *mut u8);
      }
      else {
        *((v22 + 0x10) as *mut u8) = 0x1;
        v7 = *((v22 + 0x4c9) as *mut u8);
      }
      v21 = v7 as u64;
      if v7 == 1 {
        v17 = *((v22 + 0x4b0) as *mut i64);
        if v17 != 0 {
          v27 = *((v22 + 0x4b8) as *mut i64);
          loop {
            v18 = *((v17 + 0x42a) as *mut u16) as u64;
            v23 = v18 * 0x18;
            v19 = 0xffffffffffffffff;
            v16 = v17 + 8;
            v8 = (v17 + 200) as *mut u64;
            loop {
              v24 = v8;
              if v23 == 0 {
                /* kuna: unstructured goto to label_1035c8320 */ panic!("kuna: unstructured goto to label_1035c8320");
              }
              v2 = v16 + 0x18;
              v6 = *((v16 + 0x10) as *mut u64);
              v3 = v5;
              if v6 <= v5 {
                v3 = v6;
              }
              v14 = memcmp(v4,*((v16 + 8) as *mut *mut ()),v3);
              v16 = v5 - v6;
              if v14 != 0 {
                v16 = v14 as i64;
              }
              v1 = 0 < v16;
              if v16 <= -1 {
                v1 = 0xff;
              }
              v19 += 1;
              v23 -= 0x18;
              v16 = v2;
              v8 = &mut v24[9];
              if !(v1 == 0x1) {
                break;
              }
            }
            v18 = v19;
            if v1 == b'\0' {
              break;
            }
// label_1035c8320:
            if v27 == 0 {
              /* kuna: unstructured goto to label_1035c83ec */ panic!("kuna: unstructured goto to label_1035c83ec");
            }
            v17 = *((v17 + v18 * 8 + 0x430) as *mut i64);
            v27 -= 1;
          }
          if (*((v22 + 0x4c8) as *mut u8) & 1 == 0 && (*(&mut v24[0x11] as *mut u8) != 0x1)) {
            v10 = v24[9] as *mut i64;
            v17 = *v10;
            *v10 = v17 + 1;
            if v17 < 0 {
              v9 = SoftwareBreakpoint(1,0x1035c84a4) as *mut *const (); // jump-as-call
              return (*v9)();
            }
            v28 = v24[10];
            v11 = 1;
            v17 = *v10;
            *v10 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCslNuI3ivjBNK_10acp_client7session12SessionEventEEp6OutputNtNtB1s_17agent_connections14ForegroundWorkNtNtBO_6marker4SyncNtB37_4SendEL_E9drop_slowB1s_(&mut v10);
            }
            v17 = __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1y_17agent_connections14ForegroundWorkEE7get_muteEB1y_(v22 + 0x4b0,v4,v5);
            if v17 != 0 {
              __RINvXsC_NtNtCsyfgCmyKzsM_21agent_client_protocol6schema8v2_implsNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v26client25UpdateSessionNotificationNtNtBa_7jsonrpc14JsonRpcMessage13parse_messageNtNtCsiplOEWqr4uH_10serde_json5value5ValueECslNuI3ivjBNK_10acp_client(&mut v11,v20,0xe,a2 as i64 + 0x18);
              if v11 != -1 { // branch-flip
                memcpy(&mut v12,&mut v11,0x220);
              }
              else {
                __RNCNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB7_8SessionsNtNtB9_17agent_connections14ForegroundWorkE21dispatch_notifications_0B9_(v13,&mut v10);
                v12 = 0xffffffffffffffff;
              }
              __RNvMs1_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_5EntryNtNtB7_17agent_connections14ForegroundWorkE7deliverB7_(v17,&mut v12,a1);
            }
            v21 = 1;
            if *((v22 + 0x10) as *mut u8) == 0x1 {
              *((v22 + 0x10) as *mut u8) = v25;
              return 1;
            }
            __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v22 + 0x10,0); // return-dupe
            return v21;
          }
        }
// label_1035c83ec:
        if (*((v22 + 0x4c8) as *mut u8) & 1 == 0 && (__RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtBc_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1y_17agent_connections14ForegroundWorkEE3geteEB1y_(v22 + 0x4b0,v4,v5) == 0)) {
          __RNvMNtCslNuI3ivjBNK_10acp_client7sessionNtB2_16PendingCreations6buffer(v22 + 0x18,v4,v5,a2 as i64 + 0x18);
        }
      }
      if *((v22 + 0x10) as *mut u8) == 0x1 {
        *((v22 + 0x10) as *mut u8) = v25;
        return v21;
      }
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v22 + 0x10,0);
      return v21;
    }
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c8684; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE6finishB7_
// Demangled: <acp_client::session::Sessions<acp_client::agent_connections::ForegroundWork>>::finish
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE6finishB7_(mut a0: *mut i64, mut a1: u64, mut a2: *mut i64)
{
  let mut v1: *mut u8; // x0
  let mut v2: u8; // stack - 0x7a0 | w19
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x328 | stack - 0x780 | stack - 0x788 | stack - 0x88 | stack - 0x90
  let mut v5: [u8; 16]; // d1 | q1 | stack - 0x318 | stack - 0x770 | stack - 0x778 | stack - 0x78 | stack - 0x80
  let mut v6: i64; // stack - 0x790 | x8
  let mut v7: u64; // stack - 0x850 | stack - 0x870 | x9
  let mut v8: u64; // stack - 0x338
  let mut v9: *mut i64; // d0 | stack - 0x7e0 | stack - 0x820 | x22 | x8
  let mut v10: *mut u64; // x0 | x22
  let mut v11: i64; // d0 | tmp_ldxn | x8
  let mut v12: *mut i64; // x25 | x8
  let mut v13: i64; // d0 | stack - 0x7b8 | x1 | x10 | x25 | x26
  let mut v14: i64; // q0 | stack - 0x7c8 | stack - 0x7d8 | stack - 0x818 | stack - 0x840 | stack - 0x860 | tmp_ldxn | x1 | x19 | x27 | x8
  let mut v15: *mut i64; // d0 | stack - 0x7d0 | stack - 0x7e0 | stack - 0x820 | x19 | x22 | x25
  let mut v16: i64; // x21
  let mut v17: u64; // stack - 0x838 | stack - 0x858 | x22
  let mut v18: u64; // x22
  let mut v19: u64; // stack - 0x830 | x23 | x8
  let mut v20: *mut i64; // x25
  let mut v21: u8; // wzr
  let mut v22: u64; // stack - 0x868
  let mut v23: i64; // stack - 0x840 | stack - 0x860 | x19
  let mut v24: u64; // stack - 0x838 | stack - 0x858 | x22
  let mut v25: u64; // stack - 0x850 | stack - 0x870 | x9
  let mut v26: u64; // stack - 0x848
  let mut v27: i64; // stack - 0x840 | stack - 0x860 | x19
  let mut v28: u64; // stack - 0x838 | stack - 0x858 | x22
  let mut v29: u64; // stack - 0x830 | x23 | x8
  let mut v30: u32; // stack - 0x79f | stack - 0x828 | w8
  let mut v31: [u8; 3]; // stack - 0x824
  let mut v32: *mut i64; // d0 | stack - 0x7e0 | stack - 0x820 | x22
  let mut v33: i64; // q0 | stack - 0x7d8 | stack - 0x818 | x19
  let mut v34: *mut i64; // d1 | stack - 0x810
  let mut v35: i64; // q1 | stack - 0x808
  let mut v36: [u8; 16]; // q0 | stack - 0x800
  let mut v37: [u8; 16]; // q1 | stack - 0x7f0
  let mut v38: i64; // q0 | stack - 0x7d8 | stack - 0x818 | x19
  let mut v39: *mut i64; // d1 | stack - 0x7d0 | stack - 0x810 | x19 | x25 | x9
  let mut v40: i64; // q1 | stack - 0x7c8 | stack - 0x808 | x27
  let mut v41: [u8; 16]; // q0 | stack - 0x7c0 | stack - 0x800 | x26
  let mut v42: [u8; 16]; // q1 | stack - 0x7b0 | stack - 0x7f0
  let mut v43: u8; // stack - 0x7a0 | w19
  let mut v44: u32; // stack - 0x79f | stack - 0x828 | w8
  let mut v45: [u8; 3]; // stack - 0x79b | stack - 0x824
  let mut v46: [u8; 16]; // d0 | q0 | stack - 0x788 | x9
  let mut v47: u64; // d1 | stack - 0x778
  let mut v48: u64; // q1 | stack - 0x770
  let mut v49: i64; // stack - 0x330 | stack - 0x790 | x8
  let mut v50: u64; // d0 | stack - 0x788 | stack - 0x90
  let mut v51: u64; // q0 | stack - 0x780 | stack - 0x88
  let mut v52: u64; // d1 | stack - 0x778 | stack - 0x80
  let mut v53: u64; // q1 | stack - 0x770 | stack - 0x78
  
  v16 = *a0;
  if *((v16 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v16 + 0x10,a1,0xffffffff);
  }
  else {
    *((v16 + 0x10) as *mut u8) = 0x1;
  }
  *((v16 + 0x4c8) as *mut u8) = 1;
  v6 = *((v16 + 0x38) as *mut i64);
  *((v16 + 0x38) as *mut u64) = 0;
  v46._0_16_ = *((v16 + 0x40) as *mut [u8; 16]);
  *((v16 + 0x48) as *mut u64) = 0;
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapybENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v6);
  v14 = *((v16 + 0x28) as *mut i64);
  *((v16 + 0x28) as *mut u64) = 0;
  if v14 != 0 {
    v10 = (*((v16 + 0x20) as *mut i64) + 0x10) as *mut u64;
    loop {
      if v10[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[-2],v10[-1],1);
      }
      if v10[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v10,v10[1],1);
      }
      v10 = &mut v10[5];
      v14 -= 1;
      if !(v14 != 0) {
        break;
      }
    }
  }
  *((v16 + 0x50) as *mut u64) = 0;
  v14 = *((v16 + 0x4b0) as *mut i64);
  v17 = *((v16 + 0x4b8) as *mut u64);
  v19 = *((v16 + 0x4c0) as *mut u64);
  *((v16 + 0x4b0) as *mut u64) = 0;
  *((v16 + 0x4c0) as *mut u64) = 0;
  v1 = (v16 + 0x10) as *mut u8;
  if *v1 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
  }
  else {
    *v1 = v21;
  }
  if v14 == 0 {
    v19 = 0;
  }
  v7 = (v14 != 0) as u64;
  v22 = 0;
  v26 = 0;
  v16 = *a2;
  v23 = v14;
  v24 = v17;
  v25 = v7;
  v27 = v14;
  v28 = v17;
  v29 = v19;
  __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1x_17agent_connections14ForegroundWorkEE10dying_nextB1x_(&mut v6,&mut v7);
  while v6 != 0 {
    v13 = v6 + v46._8_8_ * 0x18;
    v14 = *((v13 + 8) as *mut i64);
    if v14 == -1 {
      break;
    }
    v11 = v6 + v46._8_8_ * 0x48;
    v32 = *((v11 + 0x110) as *mut *mut i64);
    v33 = *((v11 + 0x118) as *mut i64);
    v34 = *((v11 + 0x120) as *mut *mut i64);
    v35 = *((v11 + 0x128) as *mut i64);
    v36._0_16_ = *((v11 + 0x130) as *mut [u8; 16]);
    v37._0_16_ = *((v11 + 0x140) as *mut [u8; 16]);
    v2 = *((v11 + 0x150) as *mut u8);
    v31 = ((*((v11 + 0x154) as *mut u32) as u32) >> 8) as [u8; 3];
    v30 = *((v11 + 0x151) as *mut u32);
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v13 + 0x10) as *mut u64),v14,1);
    }
    v14 = v33;
    v15 = v32;
    if v2 == 0xff {
      break;
    }
    v9 = v32;
    v38 = v33;
    v39 = v34;
    v40 = v35;
    v41._0_16_ = v36._0_16_;
    v42._0_16_ = v37._0_16_;
    v45 = v31;
    v44 = v30;
    v13 = *((v33 + 0x10) as *mut i64);
    v43 = v2;
    if v16 != -1 { // branch-flip
      __RNvXs1_NtCslNuI3ivjBNK_10acp_client10connectionNtB5_15ConnectionErrorNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a2);
      v50 = v46._0_8_;
      v51 = v46._8_8_;
      v52 = v47;
      v53 = v48;
      v49 = v6;
    }
    else {
      v49 = -1;
    }
    v4._8_8_ = v51;
    v4._0_8_ = v50;
    v5._8_8_ = v53;
    v5._0_8_ = v52;
    v8 = 0x8000000000000003;
    (**((v14 + 0x28) as *mut *mut *const ()))(&mut v6,v15 as i64 + (v13 - 1 & 0xfffffffffffffff0) + 0x10,&mut v8);
    __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendB7_(a1,&mut v6);
    v14 = *v9;
    *v9 = v14 + -1;
    LORelease();
    if v14 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcDINtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCslNuI3ivjBNK_10acp_client7session12SessionEventEEp6OutputNtNtB1s_17agent_connections14ForegroundWorkNtNtBO_6marker4SyncNtB37_4SendEL_E9drop_slowB1s_(&mut v9);
    }
    v14 = v40;
    if v40 != 0 {
      if v41._8_8_ != 0 {
        v20 = &mut v39[1];
        v13 = *v39;
        v18 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
        v15 = v39;
        v13 = v41._8_8_;
        loop {
          while v18 == 0 {
            v12 = &mut v20[1];
            v11 = *v20;
            v15 = &mut v15[-0x10];
            v18 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
            v20 = v12;
          }
          v3 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
          v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
          v10 = (v15 as i64 + (LZCOUNT(v3 >> 0x20 | v3 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
          v12 = *v10 as *mut i64;
          v11 = *v12;
          *v12 = v11 + -1;
          LORelease();
          if v11 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v10);
          }
          v18 = v18 - 1 & v18;
          v13 -= 1;
          if !(v13 != 0) {
            break;
          }
        }
      }
      v13 = v14 * 0x11 + 0x19;
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v39[v14 * -2 + -2],v13,8);
      }
    }
    __RNvMsz_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1x_17agent_connections14ForegroundWorkEE10dying_nextB1x_(&mut v6,&mut v7);
  }
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringINtNtCslNuI3ivjBNK_10acp_client7session5EntryNtNtB1x_17agent_connections14ForegroundWorkEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1x_(&mut v7);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c89d4; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections10retain_log
// Demangled: <acp_client::agent_connections::AgentConnections>::retain_log
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections10retain_log(mut a0: *mut (), mut a1: *mut u64) // return-dupe
{
  let mut v1: u64; // x11 | x8
  let mut v2: *mut i64; // d0 | stack - 0x50 | x8
  let mut v3: i64; // tmp_ldxn | x8 | x9
  let mut v4: u64; // x10 | x8
  let mut v5: *mut u64; // x8
  let mut v6: *mut [u8; 16]; // x8
  let mut v7: u64; // x8 | x9
  let mut v8: u64; // d0 | q0 | q1 | stack - 0x70
  let mut v9: u64; // d1
  let mut v10: [u8; 16]; // q1 | stack - 0x80
  let mut v11: u64; // q1
  let mut v12: i64; // stack - 0x90 | x1
  let mut v13: u64; // stack - 0x88
  let mut v14: i64; // stack - 0x78 | x1
  let mut v15: u64; // q0 | stack - 0x48
  let mut v16: u64; // stack - 0x40 | x9
  
  v4 = *((a0 as i64 + 0x18) as *mut u64);
  v7 = *((a0 as i64 + 0x30) as *mut u64);
  if v7 == v4 {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeNtNtCslNuI3ivjBNK_10acp_client17agent_connections18AgentConnectionLogE4growB19_((a0 as i64 + 0x18) as *mut u64);
    v7 = *((a0 as i64 + 0x30) as *mut u64);
    v4 = *((a0 as i64 + 0x18) as *mut u64);
  }
  *((a0 as i64 + 0x30) as *mut u64) = v7 + 1;
  v7 = *((a0 as i64 + 0x28) as *mut i64) + v7;
  v1 = 0;
  if v4 <= v7 {
    v1 = v4;
  }
  v5 = (*((a0 as i64 + 0x20) as *mut i64) + (v7 - v1) * 0x58) as *mut u64;
  v8 = a1[1];
  v9 = a1[2];
  v11 = a1[3];
  *v5 = *a1;
  v5[1] = v8;
  v5[2] = v9;
  v5[3] = v11;
  v5[10] = a1[10];
  v8 = a1[7];
  v9 = a1[8];
  v11 = a1[9];
  v5[6] = a1[6];
  v5[7] = v8;
  v5[8] = v9;
  v5[9] = v11;
  v8 = a1[5];
  v5[4] = a1[4];
  v5[5] = v8;
  v7 = *((a0 as i64 + 0x30) as *mut u64);
  if v7 <= 4 {
    return;
  }
  loop {
    v3 = *((a0 as i64 + 0x28) as *mut i64);
    v4 = v3 + 1;
    v1 = 0;
    if *((a0 as i64 + 0x18) as *mut u64) <= v4 {
      v1 = *((a0 as i64 + 0x18) as *mut u64);
    }
    *((a0 as i64 + 0x28) as *mut u64) = v4 - v1;
    *((a0 as i64 + 0x30) as *mut u64) = v7 - 1;
    v6 = (*((a0 as i64 + 0x20) as *mut i64) + v3 * 0x58) as *mut [u8; 16];
    v8 = *(v6[2] as *mut u64);
    v2 = *(v6[4] as *mut *mut i64);
    v15 = *(&mut v6[4][8] as *mut u64);
    v16 = *(v6[5] as *mut u64);
    v10 = v6[1];
    v12 = SUB168(*v6,0);
    if v12 != -2 {
      if (v12 != -1 && (v12 != 0)) {
        v13 = SUB168(*v6,8);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v12,1);
      }
      v14 = SUB168(v10,8);
      if (v14 != -1 && (v14 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v14,1);
      }
      v3 = *v2;
      *v2 = v3 + -1;
      LORelease();
      if v3 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client14connection_log8LogStateEE9drop_slowB2c_(&mut v2);
      }
    }
    v7 = *((a0 as i64 + 0x30) as *mut u64);
    if !(5 <= v7) {
      break;
    }
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c8b30; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections11record_exit
// Demangled: <acp_client::agent_connections::AgentConnections>::record_exit
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections11record_exit(mut a0: *mut (), mut a1: *mut (), mut a2: *mut [u8; 16], mut a3: *mut u64)
{
  let mut v1: i64; // x22
  let mut v2: u64; // x26
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x118 | stack - 0x120 | stack - 0x90 | x24 | x8
  let mut v5: u64; // d0 | stack - 0x118 | stack - 0xc0 | x8
  let mut v6: [*mut i64; 5]; // stack - 0xb8 | x8
  let mut v7: u64; // x0 | x28
  let mut v8: *mut (); // stack - 0x128 | x1
  let mut v9: *mut (); // x1
  let mut v10: u8; // b8 | d8 | h8 | s8 | w8
  let mut v11: i64; // stack - 0x108 | stack - 0x120 | x27 | x8
  let mut v12: i64; // stack - 0x130 | tmp_ldxn | x11 | x26 | x8 | x9
  let mut v13: u64; // x23
  let mut v14: u64; // stack - 0x120 | x24
  let mut v15: u64; // d0 | x25 | x8
  let mut v16: u64; // stack - 0xf0 | x27
  let mut v17: u64; // stack - 0xe8 | x28
  let mut v18: u64; // d9 | stack - 0xd8 | x22
  let mut v19: [u8; 16]; // q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x120 | stack - 0x88 | x8
  let mut v20: [u8; 16]; // d0 | q0 | stack - 0x100 | stack - 0x118 | stack - 0xc0 | x8
  let mut v21: u64; // stack - 0xf0 | x27
  let mut v22: u64; // stack - 0xe8 | x28
  let mut v23: *mut i64; // stack - 0xe0 | x9
  let mut v24: u64; // stack - 0xd8 | x22
  let mut v25: u8; // stack - 0xd0 | w10
  let mut v26: u64; // d0 | stack - 0x118 | stack - 0x90
  let mut v27: u64; // q0 | stack - 0x110 | stack - 0x88
  
  if *((a0 as i64 + 0x50) as *mut i64) == 0 {
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32)); // return-dupe
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(a2); // tail-call
    return;
  }
  v8 = *((a1 as i64 + 0x20) as *mut *mut ());
  v13 = *((a1 as i64 + 0x28) as *mut u64);
  v7 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECslNuI3ivjBNK_10acp_client(a0 as i64 + 0x58,v8,v13);
  v12 = 0;
  v11 = *((a0 as i64 + 0x38) as *mut i64);
  v2 = *((a0 as i64 + 0x40) as *mut u64);
  v10 = (v7 >> 0x39) as u8;
  v7 &= v2;
  v18 = *((v11 + v7) as *mut u64);
  v15 = CONCAT17(-(((v18 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v18 as u64) >> 8) as u8 == v10),-(v18 as u8 == v10))))))));
  loop {
    v15 &= 0x8080808080808080;
    if v15 != 0 {
      loop {
        v3 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        v1 = v11 + (v7 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v2) * -0x38;
        if (v13 == *((v1 + -0x30) as *mut u64) && (v9 = *((v1 + -0x38) as *mut *mut ()), memcmp(v8,v9,v13) == 0)) {
          v12 = *((v1 + -0x28) as *mut u64) + 0x7fffffffffffffee;
          if *((v1 + -0x28) as *mut u64) <= 0x8000000000000011 {
            v12 = 2;
          }
          if v12 != 0 { // branch-flip
            if (v12 == 1 && (v12 = *((v1 + -0x20) as *mut i64), *((v12 + 0x550) as *mut i64) == *((a1 as i64 + 0x30) as *mut i64))) {
              v16 = *((v12 + 0x498) as *mut u64);
              v17 = *((v12 + 0x4a0) as *mut u64);
              v18 = *((v12 + 0x4b0) as *mut u64);
              if *((v12 + 0x468) as *mut i64) != -1 { // branch-flip
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,v12 + 0x468);
                v26 = v4._8_8_;
                v27 = v19._0_8_;
                v11 = *((v12 + 0x480) as *mut i64);
                v14 = v4._0_8_;
                if *((v12 + 0x480) as *mut i64) != -1 {
// label_1035c8cb8:
                  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v4,v12 + 0x480);
                  v5 = v4._8_8_;
                  v6[0] = v19._0_8_ as *mut i64;
                  v11 = v4._0_8_;
                }
              }
              else {
                v14 = 0xffffffffffffffff;
                if *((v12 + 0x480) as *mut i64) != -1 {
                  /* kuna: unstructured goto to label_1035c8cb8 */ panic!("kuna: unstructured goto to label_1035c8cb8");
                }
                v11 = -1;
              }
              v25 = *((v12 + 0x4b8) as *mut u8);
              v23 = *((v12 + 0x4a8) as *mut *mut i64);
              v12 = *v23;
              *v23 = v12 + 1;
              if v12 < 0 {
                (*(SoftwareBreakpoint(1,0x1035c8e60) as *mut *const ()))(); // jump-as-call
                return;
              }
              v4._8_8_ = v26;
              v4._0_8_ = v14;
              v19._8_8_ = v11;
              v19._0_8_ = v27;
              v20._8_8_ = v6[0] as u64;
              v20._0_8_ = v5;
              v21 = v16;
              v22 = v17;
              v24 = v18;
              __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections10retain_log(a0,v4);
// label_1035c8d28:
              v4._0_16_ = *a2;
              v19._0_16_ = a2[1];
              v20._0_8_ = *(a2[2] as *mut u64);
              __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReNtNtCslNuI3ivjBNK_10acp_client17agent_connections10AgentEntryNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBT_(&mut v5,a0 as i64 + 0x38,v8,v13,v4);
              if v5 != 0xffffffffffffffff {
                v12 = v5 + 0x7fffffffffffffee;
                if v5 <= 0x8000000000000011 {
                  v12 = 2;
                }
                if v12 != 2 { // branch-flip
                  if v12 != 1 { // branch-flip
                    if (v12 == 0 && (__RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuNtNtB1g_6marker4SendEL_EEENtNtNtB1g_3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(v6), v6[0] != core::ptr::null_mut__)) {
                      v12 = *v6[0];
                      *v6[0] = v12 + -1;
                      LORelease();
                      if v12 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB3h_20AgentConnectionErrorEEEE9drop_slowB3j_(v6);
                      }
                    }
                  }
                  else {
                    v12 = *v6[0];
                    *v6[0] = v12 + -1;
                    if v12 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionE9drop_slowBH_(v6);
                    }
                  }
                }
                else {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(&mut v5);
                }
              }
              __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
              return;
            }
          }
          else if *((v1 + -0x10) as *mut i64) == *((a1 as i64 + 0x30) as *mut i64) {
            /* kuna: unstructured goto to label_1035c8d28 */ panic!("kuna: unstructured goto to label_1035c8d28");
          }
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(a2);
          return;
        }
        v15 = v15 - 1 & v15;
        if !(v15 != 0) {
          break;
        }
      }
    }
    if NEON_umaxv(CONCAT17(-(((v18 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v18 as u64) >> 8) as u8 == 0xff),-(v18 as u8 == 0xff)))))))),1) & 1 != 0 {
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(*a3,*(&mut a3[1] as *mut u32),*((a3 as i64 + 0xc) as *mut u32));
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(a2);
      return;
    }
    v12 += 8;
    v7 = v7 + v12 & v2;
    v18 = *((v11 + v7) as *mut u64);
    v15 = CONCAT17(-(((v18 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v18 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v18 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v18 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v18 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v18 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v18 as u64) >> 8) as u8 == v10),-(v18 as u8 == v10))))))));
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c8e60; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections15existing_global
// Demangled: <acp_client::agent_connections::AgentConnections>::existing_global
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections15existing_global(mut a0: *mut u32, mut a1: *mut ())
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x13
  let mut v3: i64; // stack - 0x40 | x8
  let mut v4: i64; // x9
  let mut v5: u64; // x10
  let mut v6: i64; // x11
  let mut v7: u64; // x12
  let mut v8: i64; // x14
  let mut v9: u64; // d2 | x20
  let mut v10: i64; // stack - 0x38 | x9
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v4 = 0;
    v5 = *((a1 as i64 + 0x3f8) as *mut u64);
    v6 = *((a1 as i64 + 0x3f0) as *mut i64);
    v7 = v5 & 0xf303d0a403e12357;
    v9 = *((v6 + v7) as *mut u64);
    v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'y'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'y'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'y'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'y'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'y'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'y'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'y'),-(v9 as u8 == b'y'))))))));
    loop {
      v2 &= 0x8080808080808080;
      while v2 != 0 {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v8 = v6 + (v7 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v5) * -0x20;
        if *((v8 + -0x18) as *mut i64) == -0xcfc2f5bfc1edca9 && *((v8 + -0x20) as *mut i64) == 0x261fca099cabf853 {
          v9 = *((v8 + -0x10) as *mut u64);
          (**((*((v8 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v9);
          if v10 == -0xcfc2f5bfc1edca9 && v3 == 0x261fca099cabf853 {
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v9);
            return;
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096f1ce0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2 = v2 - 1 & v2;
      }
      if NEON_umaxv(CONCAT17(-(((v9 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v9 as u64) >> 8) as u8 == 0xff),-(v9 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v4 += 8;
      v7 = v7 + v4 & v5;
      v9 = *((v6 + v7) as *mut u64);
      v2 = CONCAT17(-(((v9 as u64) >> 0x38) as u8 == b'y'),CONCAT16(-(((v9 as u64) >> 0x30) as u8 == b'y'),CONCAT15(-(((v9 as u64) >> 0x28) as u8 == b'y'),CONCAT14(-(((v9 as u64) >> 0x20) as u8 == b'y'),CONCAT13(-(((v9 as u64) >> 0x18) as u8 == b'y'),CONCAT12(-(((v9 as u64) >> 0x10) as u8 == b'y'),CONCAT11(-(((v9 as u64) >> 8) as u8 == b'y'),-(v9 as u8 == b'y'))))))));
    }
  }
  *a0 = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c8f98; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections16check_for_update
// Demangled: <acp_client::agent_connections::AgentConnections>::check_for_update
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections16check_for_update(mut a0: u64, mut a1: *mut i64, mut a2: u64, mut a3: u64, mut a4: *mut u64)
{
  let mut v1: [u8; 16]; // q1 | stack - 0xd8
  let mut v2: [u8; 8]; // stack - 0xe8
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut u64; // x0 | x25
  let mut v5: *mut i64; // x0 | x21
  let mut v6: *mut u64; // stack - 0xe0 | x0 | x20
  let mut v7: i64; // tmp_ldxn | x27 | x8
  let mut v8: *mut i64; // d0 | x8
  let mut v9: [u8; 16]; // q0 | stack - 0x100
  let mut v10: u64; // d8
  let mut v11: [u8; 12]; // w1:x0
  let mut v12: *mut u64; // stack - 0xe0 | x0 | x20
  let mut v13: [u8; 16]; // q2 | stack - 0xc8
  let mut v14: [u8; 16]; // q4 | stack - 0xb8
  let mut v15: [u8; 16]; // q3 | stack - 0xa8
  let mut v16: u64; // d1 | stack - 0x98
  let mut v17: u64; // q1 | stack - 0x90
  let mut v18: u64; // d2 | stack - 0x88
  let mut v19: u64; // q2 | stack - 0x80
  let mut v20: u64; // stack - 0x78 | x8
  
  v10 = a4[1];
  v7 = a4[2];
  if v7 != -1 {
    v3 = *((v7 + 8) as *mut i64);
    *((v7 + 8) as *mut i64) = v3 + 1;
    if v3 < 0 {
      (*(SoftwareBreakpoint(1,0x1035c9190) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v6 = *a4 as *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v1,v6,0x1096ef188);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x188,8) as *mut u64;
  if v4 != core::ptr::null_mut__ { // branch-flip
    v4[4] = v10;
    v9 = *(&mut a4[3] as *mut [u8; 16]);
    *(&mut v4[0xe] as *mut [u8; 16]) = v15._0_16_;
    v4[0x10] = v16;
    v4[0x11] = v17;
    v4[0x12] = v18;
    v4[0x13] = v19;
    *(&mut v4[6] as *mut [u8; 16]) = v9;
    *(&mut v4[8] as *mut [u8; 16]) = v1._0_16_;
    *v4 = a2;
    v4[1] = a3;
    v4[2] = a0;
    v4[3] = a1 as u64;
    v4[5] = v7;
    v4[0x14] = v20;
    *(&mut v4[10] as *mut [u8; 16]) = v13._0_16_;
    *(&mut v4[0xc] as *mut [u8; 16]) = v14._0_16_;
    *(&mut v4[0x30] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v5 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035c9174 */ panic!("kuna: unstructured goto to label_1035c9174");
    }
    *v5 = v4 as i64;
    v5[1] = 0x1096eed38;
    v9 = *(&mut v6[0x55] as *mut [u8; 16]);
    v8 = SUB168(v9,0);
    v7 = *v8;
    *v8 = v7 + 1;
    if v7 < 0 {
      (*(SoftwareBreakpoint(1,0x1035c9190) as *mut *const ()))();
      return;
    }
    v11 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
    if v6 == core::ptr::null_mut__ {
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v6 = 0x1096f13f8;
    v6[1] = 0x111;
    v6[2] = 0;
    *(&mut v6[4] as *mut u8) = 0;
    v6[5] = 0x1096ef188;
    v6[6] = SUB128(v11,0);
    *(&mut v6[7] as *mut i32) = SUB124(v11,8);
    *(&mut v6[8] as *mut [u8; 16]) = v9;
    v4 = (*dat_1099fced8)() as *mut u64;
    a1 = v5;
    if *(&mut v4[1] as *mut u8) & 1 != 0 {
      /* kuna: unstructured goto to label_1035c9110 */ panic!("kuna: unstructured goto to label_1035c9110");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188);
// label_1035c9174:
    v4 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10) as *mut u64;
  }
  v4 = __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECslNuI3ivjBNK_10acp_client(v4,0) as *mut u64;
// label_1035c9110:
  v6[10] = *v4;
  v6[0xb] = a1 as u64;
  v6[0xc] = 0x1096eed00;
  v6[0xd] = 0x1096ef188;
  __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECslNuI3ivjBNK_10acp_client(v6,0);
  v2[0] = 1;
  v12 = v6;
  __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCslNuI3ivjBNK_10acp_client(v2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c9194; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections17retire_superseded
// Demangled: <acp_client::agent_connections::AgentConnections>::retire_superseded
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections17retire_superseded(mut a0: *mut i64, mut a1: *mut (), mut a2: u64) -> u64 // return-dupe, return-dupe x7
{
  let mut v1: u64; // x24
  let mut v2: u8; // stack - 0xe8 | w10
  let mut v3: u64; // tmp
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x118 | stack - 0x130 | stack - 0xb0
  let mut v5: *mut *const (); // pc
  let mut v6: i64; // stack - 0x138 | x24 | x8
  let mut v7: [u8; 8]; // d0 | q0 | stack - 0xe0 | x8
  let mut v8: u64; // d0 | stack - 0x130 | stack - 0xb0
  let mut v9: [*mut i64; 5]; // q0 | stack - 0x128 | stack - 0xd8 | x8
  let mut v10: u64; // x0 | x27 | x28
  let mut v11: *mut (); // x1
  let mut v12: u8; // b8 | d8 | h8 | s8 | w8
  let mut v13: i64; // stack - 0x120 | stack - 0x138 | x8
  let mut v14: *mut i64; // stack - 0xf8 | x9
  let mut v15: u64; // d0 | x22 | x28 | x8
  let mut v16: i64; // x22 | x27
  let mut v17: i64; // stack - 0x140 | tmp_ldxn | x11 | x23 | x24 | x28 | x8 | x9
  let mut v18: i64; // stack - 0x138 | x24 | x25
  let mut v19: u64; // stack - 0x108 | x25
  let mut v20: u64; // stack - 0x100 | x26
  let mut v21: u64; // d9 | stack - 0x140 | stack - 0xf0 | x8
  let mut v22: u64; // d0 | stack - 0x130 | stack - 0xe0
  let mut v23: *mut i64; // q0 | stack - 0x128 | stack - 0xd8
  let mut v24: i64; // stack - 0x120 | stack - 0x138 | x8
  let mut v25: u64; // stack - 0x108 | x25
  let mut v26: u64; // stack - 0x100 | x26
  let mut v27: *mut i64; // stack - 0xf8 | x9
  let mut v28: u64; // stack - 0x140 | stack - 0xf0 | x8
  let mut v29: u8; // stack - 0xe8 | w10
  let mut v30: *mut i64; // q0 | stack - 0x128 | stack - 0xa8
  
  if a0[10] == 0 {
    return 0;
  }
  v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECslNuI3ivjBNK_10acp_client(&mut a0[0xb]);
  v17 = 0;
  v18 = a0[7];
  v1 = a0[8];
  v12 = (v10 >> 0x39) as u8;
  v10 &= v1;
  v21 = *((v18 + v10) as *mut u64);
  v15 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v12),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v12),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v12),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v12),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v12),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v12),CONCAT11(-(((v21 as u64) >> 8) as u8 == v12),-(v21 as u8 == v12)))))))) & 0x8080808080808080;
  loop {
    if v15 == 0 {
      if NEON_umaxv(CONCAT17(-(((v21 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v21 as u64) >> 8) as u8 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 == 0 {
        v17 += 8;
        v10 = v10 + v17 & v1;
        v21 = *((v18 + v10) as *mut u64);
        v15 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v12),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v12),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v12),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v12),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v12),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v12),CONCAT11(-(((v21 as u64) >> 8) as u8 == v12),-(v21 as u8 == v12)))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v3 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v16 = v18 + (v10 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v1) * -0x38;
    if (a2 == *((v16 + -0x30) as *mut u64) && (v11 = *((v16 + -0x38) as *mut *mut ()), memcmp(a1,v11,a2) == 0)) {
      if *((v16 + -0x28) as *mut i64) != -0x7fffffffffffffed {
        return 0;
      }
      v17 = *((v16 + -0x20) as *mut i64);
      if *((v17 + 0x4c0) as *mut i64) == -1 {
        return 0;
      }
      if __RNvMs3_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_20InstallationIdentity10is_current(v17 + 0x4c0) & 1 != 0 {
        return 0;
      }
      v10 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECslNuI3ivjBNK_10acp_client(&mut a0[0xb],a1,a2);
      v17 = 0;
      v12 = (v10 >> 0x39) as u8;
      v10 &= v1;
      v21 = *((v18 + v10) as *mut u64);
      v15 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v12),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v12),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v12),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v12),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v12),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v12),CONCAT11(-(((v21 as u64) >> 8) as u8 == v12),-(v21 as u8 == v12))))))));
      loop {
        v15 &= 0x8080808080808080;
        if v15 != 0 {
          loop {
            v3 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v16 = v18 + (v10 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v1) * -0x38;
            if (a2 == *((v16 + -0x30) as *mut u64) && (v11 = *((v16 + -0x38) as *mut *mut ()), memcmp(a1,v11,a2) == 0)) {
              if *((v16 + -0x28) as *mut i64) != -0x7fffffffffffffed {
                return 0;
              }
              v17 = *((v16 + -0x20) as *mut i64);
              v19 = *((v17 + 0x498) as *mut u64);
              v20 = *((v17 + 0x4a0) as *mut u64);
              v21 = *((v17 + 0x4b0) as *mut u64);
              if *((v17 + 0x468) as *mut i64) != -1 { // branch-flip
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v17 + 0x468);
                v9[0] = v23;
                v7._0_8_ = v22 as [u8; 8];
                v18 = v6;
              }
              else {
                v18 = -1;
              }
              v13 = *((v17 + 0x480) as *mut i64);
              if *((v17 + 0x480) as *mut i64) != -1 {
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v17 + 0x480);
                v8 = v22;
                v30 = v23;
                v13 = v6;
              }
              v2 = *((v17 + 0x4b8) as *mut u8);
              v14 = *((v17 + 0x4a8) as *mut *mut i64);
              v17 = *v14;
              *v14 = v17 + 1;
              if 0 <= v17 {
                v22 = v7._0_8_;
                v23 = v9[0];
                v4._8_8_ = v30 as u64;
                v4._0_8_ = v8;
                v16 = *((v16 + -0x20) as *mut i64);
                v17 = *((v16 + 8) as *mut i64);
                *((v16 + 8) as *mut i64) = v17 + 1;
                v6 = v18;
                v24 = v13;
                v25 = v19;
                v26 = v20;
                v27 = v14;
                v28 = v21;
                v29 = v2;
                if v17 != -1 {
                  __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections10retain_log(a0,&mut v6);
                  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtB7_2rc4WeakNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionEE6retainNCNvMs1_BX_NtBX_16AgentConnections6retire0EBZ_(a0);
                  v17 = a0[2];
                  if v17 == *a0 {
                    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_2rc4WeakNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionEE8grow_oneB16_(a0);
                  }
                  *((a0[1] + v17 * 8) as *mut i64) = v16;
                  a0[2] = v17 + 1;
                  v8 = 0x8000000000000015;
                  __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReNtNtCslNuI3ivjBNK_10acp_client17agent_connections10AgentEntryNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBT_(v7,&mut a0[7],a1,a2,&mut v8);
                  if v7._0_8_ == 0xffffffffffffffff {
                    return 1;
                  }
                  v17 = v7._0_8_ as i64 + 0x7fffffffffffffee;
                  if (v7._0_8_ as u64) <= 0x8000000000000011 {
                    v17 = 2;
                  }
                  if v17 == 2 {
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(v7);
                    return 1;
                  }
                  if v17 == 1 {
                    v17 = *v9[0];
                    *v9[0] = v17 + -1;
                    if v17 + -1 == 0 {
                      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionE9drop_slowBH_(v9);
                      return 1;
                    }
                    return 1;
                  }
                  if v17 != 0 {
                    return 1;
                  }
                  __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuNtNtB1g_6marker4SendEL_EEENtNtNtB1g_3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(v9);
                  if v9[0] == core::ptr::null_mut__ {
                    return 1;
                  }
                  v17 = *v9[0];
                  *v9[0] = v17 + -1;
                  LORelease();
                  if v17 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB3h_20AgentConnectionErrorEEEE9drop_slowB3j_(v9);
                    return 1;
                  }
                  return 1;
                }
              }
              v5 = SoftwareBreakpoint(1,0x1035c9564) as *mut *const (); // jump-as-call
              return (*v5)();
            }
            v15 = v15 - 1 & v15;
            if !(v15 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v21 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v21 as u64) >> 8) as u8 == 0xff),-(v21 as u8 == 0xff)))))))),1) & 1 != 0 {
          return 0;
        }
        v17 += 8;
        v10 = v10 + v17 & v1;
        v21 = *((v18 + v10) as *mut u64);
        v15 = CONCAT17(-(((v21 as u64) >> 0x38) as u8 == v12),CONCAT16(-(((v21 as u64) >> 0x30) as u8 == v12),CONCAT15(-(((v21 as u64) >> 0x28) as u8 == v12),CONCAT14(-(((v21 as u64) >> 0x20) as u8 == v12),CONCAT13(-(((v21 as u64) >> 0x18) as u8 == v12),CONCAT12(-(((v21 as u64) >> 0x10) as u8 == v12),CONCAT11(-(((v21 as u64) >> 8) as u8 == v12),-(v21 as u8 == v12))))))));
      }
    }
    v15 = v15 - 1 & v15;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c9564; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections18is_connection_live
// Demangled: <acp_client::agent_connections::AgentConnections>::is_connection_live
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections18is_connection_live(mut a0: *mut (), mut a1: u64) -> u64 // return-dupe
{
  let mut v1: u8; // w12
  let mut v2: u64; // tmp
  let mut v3: i32; // tmp
  let mut v4: *mut *const (); // pc
  let mut v5: i64; // x8 | x9
  let mut v6: *mut u64; // x8
  let mut v7: *mut u64; // x8
  let mut v8: *mut i64; // x10 | x11
  let mut v9: *mut u64; // x10
  let mut v10: *mut i64; // x11
  let mut v11: *mut i64; // x11
  let mut v12: u64; // x11 | x13
  let mut v13: i64; // d0
  
  v5 = *((a0 as i64 + 0x50) as *mut i64);
  if v5 != 0 {
    v8 = *((a0 as i64 + 0x38) as *mut *mut i64);
    v10 = &mut v8[1];
    v13 = *v8;
    v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
    loop {
      while v12 == 0 {
        v11 = &mut v10[1];
        v13 = *v10;
        v8 = &mut v8[-0x38];
        v12 = CONCAT17(-(0 <= v13),CONCAT16(-(b'\0' <= (((v13 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v13 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v13 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v13 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v13 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v13 as u64) >> 8) as u8)),-(b'\0' <= (v13 as u8))))))))) & 0x8080808080808080;
        v10 = v11;
      }
      v2 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v3 = ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) as i32;
      if (v8[-v3 as i64 * 7 + -5] == -0x7fffffffffffffed && (*((v8[-v3 as i64 * 7 + -4] + 0x4b0) as *mut u64) == a1)) {
        return 1;
      }
      v12 = v12 - 1 & v12;
      v5 -= 1;
      if !(v5 != 0) {
        break;
      }
    }
  }
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return 0;
  }
  v5 = *((a0 as i64 + 0x10) as *mut i64) << 3;
  v6 = *((a0 as i64 + 8) as *mut *mut u64);
  loop {
    v7 = &mut v6[1];
    v9 = *v6 as *mut u64;
    if (v9 != 0xffffffffffffffff as *mut u64 && (v12 = *v9, v12 != 0)) {
      *v9 = v12 + 1;
      if 0xffffffffffffffff <= v12 {
        v4 = SoftwareBreakpoint(1,0x1035c9664) as *mut *const (); // jump-as-call
        return (*v4)();
      }
      if v9[0x96] != a1 { // branch-flip
        *v9 = v12;
      }
      else {
        v1 = *((v9[0xab] + 0x10) as *mut u8);
        *v9 = v12;
        if v1 & 1 == 0 {
          return 1;
        }
      }
    }
    v5 -= 8;
    v6 = v7;
    if !(v5 != 0) {
      break;
    }
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c9664; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections20is_connection_shared
// Demangled: <acp_client::agent_connections::AgentConnections>::is_connection_shared
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections20is_connection_shared(mut a0: *mut (), mut a1: i64) -> u64 // return-dupe
{
  let mut v1: u64; // tmp
  let mut v2: i32; // tmp
  let mut v3: i64; // x8
  let mut v4: *mut i64; // x10 | x11
  let mut v5: *mut i64; // x11
  let mut v6: *mut i64; // x11
  let mut v7: u64; // x13
  let mut v8: i64; // d0
  
  v3 = *((a0 as i64 + 0x50) as *mut i64);
  if v3 == 0 {
    return 0;
  }
  v4 = *((a0 as i64 + 0x38) as *mut *mut i64);
  v5 = &mut v4[1];
  v8 = *v4;
  v7 = CONCAT17(-(0 <= v8),CONCAT16(-(b'\0' <= (((v8 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v8 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v8 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v8 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v8 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v8 as u64) >> 8) as u8)),-(b'\0' <= (v8 as u8))))))))) & 0x8080808080808080;
  loop {
    while v7 == 0 {
      v6 = &mut v5[1];
      v8 = *v5;
      v4 = &mut v4[-0x38];
      v7 = CONCAT17(-(0 <= v8),CONCAT16(-(b'\0' <= (((v8 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v8 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v8 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v8 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v8 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v8 as u64) >> 8) as u8)),-(b'\0' <= (v8 as u8))))))))) & 0x8080808080808080;
      v5 = v6;
    }
    v1 = (v7 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v7 >> 7 & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v2 = ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32;
    if (v4[-v2 as i64 * 7 + -5] == -0x7fffffffffffffed && (*((v4[-v2 as i64 * 7 + -4] + 0x4b0) as *mut i64) == a1)) {
      break;
    }
    v7 = v7 - 1 & v7;
    v3 -= 1;
    if v3 == 0 {
      return 0;
    }
  }
  return 1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c96fc; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections4logs
// Demangled: <acp_client::agent_connections::AgentConnections>::logs
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections4logs(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: *mut i64; // x9
  let mut v2: i64; // x10
  let mut v3: i64; // x11
  let mut v4: i64; // x12
  let mut v5: u64; // x13
  let mut v6: i64; // x13
  let mut v7: u64; // x14
  let mut v8: u64; // x14 | x15 | x16
  let mut v9: u64; // x15
  let mut v10: i64; // x13 | x17
  let mut v11: i64; // d0
  
  v1 = *((a1 as i64 + 0x38) as *mut *mut i64);
  v2 = *((a1 as i64 + 0x40) as *mut i64);
  v5 = *((a1 as i64 + 0x30) as *mut u64);
  v11 = *v1;
  v3 = *((a1 as i64 + 0x50) as *mut i64);
  if v5 != 0 { // branch-flip
    v7 = *((a1 as i64 + 0x18) as *mut u64);
    v8 = 0;
    if v7 <= *((a1 as i64 + 0x28) as *mut u64) {
      v8 = v7;
    }
    v4 = *((a1 as i64 + 0x28) as *mut u64) - v8;
    v9 = v7 - v4;
    v10 = v5 - v9;
    v8 = v4 + v5;
    if v9 <= v5 && v10 != 0 {
      v8 = v7;
    }
    v6 = 0;
    if v9 <= v5 && v10 != 0 {
      v6 = v10;
    }
  }
  else {
    v4 = 0;
    v8 = 0;
    v6 = 0;
  }
  v10 = *((a1 as i64 + 0x20) as *mut i64);
  *a0 = v10 + v4 * 0x58;
  a0[1] = v10 + v8 * 0x58;
  a0[2] = v10;
  a0[3] = v10 + v6 * 0x58;
  a0[4] = v1 as i64;
  a0[5] = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
  a0[6] = &mut v1[1] as i64;
  a0[7] = v1 as i64 + v2 + 1;
  a0[8] = v3;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035c9788; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections5start
// Demangled: <acp_client::agent_connections::AgentConnections>::start
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections5start(mut a0: *mut (), mut a1: *mut u64, mut a2: u8, mut a3: *mut [u8; 16], mut a4: *mut u64, mut a5: i64, mut a6: *mut [u8; 16], mut a7: *mut [u8; 16], mut a8: *mut i64) -> [u8; 16]
{
  let mut v1: u32; // stack - 0xbe8 | w1 | w10 | w9
  let mut v2: u32; // stack - 0xbe4 | w2 | w8 | w9
  let mut v3: u64; // stack - 0xbf0 | x2 | x24 | x8
  let mut v4: u64; // tmp
  let mut v5: *mut *const (); // pc
  let mut v6: u64; // d1 | stack - 0xb68 | x8
  let mut v7: u64; // stack - 0xb00
  let mut v8: u64; // stack - 0xba8
  let mut v9: [u8; 96]; // stack - 0xe8
  let mut v10: *mut i64; // q1 | stack - 0xb60 | x8
  let mut v11: [u8; 16]; // q1 | stack - 0x150
  let mut v12: i64; // stack - 0xbe0 | tmp_ldxn | x0 | x1 | x23 | x8 | x9
  let mut v13: i64; // tmp_ldxn | x25 | x8 | x9
  let mut v14: u64; // q0 | tmp_ldxn | x0 | x27 | x8
  let mut v15: *mut u64; // x0 | x20
  let mut v16: *mut u64; // stack - 0xbd0 | x0 | x1 | x11 | x27
  let mut v17: *mut [u8; 16]; // stack - 0xc20 | x0 | x20 | x21 | x6
  let mut v18: *mut u64; // stack - 0xbd0 | x0 | x1 | x11 | x27
  let mut v19: *mut u64; // x0 | x20
  let mut v20: [u8; 16]; // q0 | stack - 0xbd0 | stack - 0xc40 | x19 | x1:x0 | x22
  let mut v21: *mut (); // x1
  let mut v22: u8; // b8 | d8 | h8 | s8 | w8
  let mut v23: u32; // w21 | w8
  let mut v24: *mut i64; // d0 | stack + 0x0 | x22 | x8
  let mut v25: i64; // x8
  let mut v26: *mut u64; // stack - 0xaf8 | x0 | x1 | x20
  let mut v27: *mut [u8; 16]; // stack - 0xba0 | stack - 0xc18 | stack - 0xc20 | x0 | x20 | x21 | x6 | x7
  let mut v28: *mut u64; // stack - 0xbd0 | x1 | x11 | x21 | x27
  let mut v29: *mut u64; // x0 | x23
  let mut v30: u64; // stack - 0xbf0 | x2 | x21 | x24 | x8
  let mut v31: *mut u64; // stack - 0xaf8 | x0 | x25
  let mut v32: u64; // x28 | x9
  let mut v33: *mut i64; // d0 | x8
  let mut v34: u64; // d9 | stack - 0xc40 | x1 | x19 | x22
  let mut v35: [u8; 16]; // x1:x0
  let mut v36: [u8; 12]; // w1:x0
  let mut v37: [u8; 16]; // q0 | stack - 0xc10 | x23 | x5 | x8
  let mut v38: *mut [u8; 16]; // stack - 0xbf8 | x21 | x3 | x8
  let mut v39: u64; // stack - 0xbd8 | x8 | x9
  let mut v40: [u8; 16]; // d0 | q0 | stack - 0xbb8 | stack - 0xbc0
  let mut v41: *mut [u8; 16]; // stack - 0xba0 | stack - 0xc18 | stack - 0xc20 | x0 | x20 | x21 | x6 | x7
  let mut v42: [u8; 16]; // d0 | q0 | stack - 0xb80
  let mut v43: u64; // stack - 0xb70 | x8
  let mut v44: [u8; 16]; // q2 | stack - 0xb58
  let mut v45: [u8; 16]; // q1 | stack - 0xb48
  let mut v46: [u8; 16]; // q0 | stack - 0xb38
  let mut v47: u64; // d1 | stack - 0xb28
  let mut v48: u64; // q1 | stack - 0xb20
  let mut v49: u64; // d2 | stack - 0xb18
  let mut v50: u64; // q2 | stack - 0xb10
  let mut v51: u64; // stack - 0xb08 | x8
  let mut v52: *mut [u8; 16]; // stack - 0xaf8 | stack - 0xc18 | x0 | x21 | x7
  let mut v53: u64; // stack - 0xaf0
  let mut v54: u64; // stack - 0xae8 | stack - 0xbd8 | x8 | x9
  let mut v55: u8; // stack - 0xae0
  let mut v56: u8; // stack - 0xadf | stack - 0xc24 | w2 | w8
  let mut v57: u64; // d1 | stack - 0x1b8 | stack - 0xb68
  let mut v58: *mut i64; // q1 | stack - 0x1b0 | stack - 0xb60
  let mut v59: [u8; 16]; // q2 | stack - 0x1a8 | stack - 0xb58
  let mut v60: [u8; 16]; // q1 | stack - 0x198 | stack - 0xb48
  let mut v61: [u8; 16]; // q0 | stack - 0x188 | stack - 0xb38
  let mut v62: u64; // d1 | stack - 0x178 | stack - 0xb28
  let mut v63: u64; // q1 | stack - 0x170 | stack - 0xb20
  let mut v64: u64; // d2 | stack - 0x168 | stack - 0xb18
  let mut v65: u64; // q2 | stack - 0x160 | stack - 0xb10
  let mut v66: u64; // stack - 0x158 | stack - 0xb08 | x8
  let mut v67: [u8; 16]; // q2 | stack - 0x140
  let mut v68: [u8; 16]; // q4 | stack - 0x130
  let mut v69: [u8; 16]; // q3 | stack - 0x120
  let mut v70: u64; // d1 | stack - 0x110
  let mut v71: u64; // q1 | stack - 0x108
  let mut v72: u64; // d2 | stack - 0x100
  let mut v73: u64; // q2 | stack - 0xf8
  let mut v74: u64; // stack - 0xf0 | x8
  let mut v75: u64; // stack - 0x88 | x8
  
  v24 = a8;
  v37._0_8_ = a5;
  v28 = *a1 as *mut u64;
  v3 = a1[1];
  if *((a0 as i64 + 0x50) as *mut i64) != 0 {
    v14 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECslNuI3ivjBNK_10acp_client(a0 as i64 + 0x58,v28,v3);
    v26 = core::ptr::null_mut__;
    v12 = *((a0 as i64 + 0x38) as *mut i64);
    v30 = *((a0 as i64 + 0x40) as *mut u64);
    v22 = (v14 >> 0x39) as u8;
    v14 &= v30;
    v34 = *((v12 + v14) as *mut u64);
    v32 = CONCAT17(-(((v34 as u64) >> 0x38) as u8 == v22),CONCAT16(-(((v34 as u64) >> 0x30) as u8 == v22),CONCAT15(-(((v34 as u64) >> 0x28) as u8 == v22),CONCAT14(-(((v34 as u64) >> 0x20) as u8 == v22),CONCAT13(-(((v34 as u64) >> 0x18) as u8 == v22),CONCAT12(-(((v34 as u64) >> 0x10) as u8 == v22),CONCAT11(-(((v34 as u64) >> 8) as u8 == v22),-(v34 as u8 == v22)))))))) & 0x8080808080808080;
    loop {
      if v32 == 0 {
        if NEON_umaxv(CONCAT17(-(((v34 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v34 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v34 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v34 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v34 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v34 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v34 as u64) >> 8) as u8 == 0xff),-(v34 as u8 == 0xff)))))))),1) & 1 == 0 {
          v26 = &mut v26[1];
          v14 = v14 + v26 as i64 & v30;
          v34 = *((v12 + v14) as *mut u64);
          v32 = CONCAT17(-(((v34 as u64) >> 0x38) as u8 == v22),CONCAT16(-(((v34 as u64) >> 0x30) as u8 == v22),CONCAT15(-(((v34 as u64) >> 0x28) as u8 == v22),CONCAT14(-(((v34 as u64) >> 0x20) as u8 == v22),CONCAT13(-(((v34 as u64) >> 0x18) as u8 == v22),CONCAT12(-(((v34 as u64) >> 0x10) as u8 == v22),CONCAT11(-(((v34 as u64) >> 8) as u8 == v22),-(v34 as u8 == v22)))))))) & 0x8080808080808080;
          continue;
        }
        v27 = core::ptr::null_mut__;
// label_1035c9948:
        v1 = *(&mut v24[1] as *mut u32);
        v2 = *((v24 as i64 + 0xc) as *mut u32);
        v32 = v24[2];
        /* kuna: unstructured goto to label_1035c9960 */ panic!("kuna: unstructured goto to label_1035c9960");
      }
      v4 = (v32 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v32 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v13 = v12 + (v14 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v30) * -0x38;
      if (v3 == *((v13 + -0x30) as *mut u64) && (v21 = *((v13 + -0x38) as *mut *mut ()), memcmp(v28,v21,v3) == 0)) {
        v12 = *((v13 + -0x28) as *mut u64) + 0x7fffffffffffffee;
        if *((v13 + -0x28) as *mut u64) <= 0x8000000000000011 {
          v12 = 2;
        }
        if 2 <= v12 {
          v23 = 2;
          if v12 != 3 {
            v23 = 1;
          }
          v27 = (v23 as u64) as *mut [u8; 16];
          /* kuna: unstructured goto to label_1035c9948 */ panic!("kuna: unstructured goto to label_1035c9948");
        }
        if v12 != 0 { // branch-flip
          v32 = **((v13 + -0x20) as *mut *mut u64);
          **((v13 + -0x20) as *mut *mut u64) = v32 + 1;
          if 0xffffffffffffffff <= v32 {
            v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const (); // jump-as-call, return-dupe
            return (*v5)();
          }
          v52 = *((v13 + -0x20) as *mut *mut [u8; 16]);
          if a5 == 0 {
            v7 = 0xffffffffffffffff;
            v20._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB31_20AgentConnectionErrorEEE3newB33_(&mut v7,v3);
            v34 = SUB168(v20._0_16_,8);
            v31 = SUB168(v20._0_16_,0);
// label_1035ca0b0:
            v12 = *(*a7 as *mut i64);
            /* kuna: unstructured goto to label_1035ca0b8 */ panic!("kuna: unstructured goto to label_1035ca0b8");
          }
          __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections16check_for_update(v28,v3,a5,a6,v24);
          v7 = 0xffffffffffffffff;
          v20._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB31_20AgentConnectionErrorEEE3newB33_(&mut v7);
          v34 = SUB168(v20._0_16_,8);
          v31 = SUB168(v20._0_16_,0);
          if *(*a7 as *mut i64) != 0 {
            __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCslNuI3ivjBNK_10acp_client3npm15InstallProgressEENtNtNtBU_3ops4drop4Drop4dropB1v_(a7);
            v12 = **(*a7 as *mut *mut i64);
            **(*a7 as *mut *mut i64) = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCslNuI3ivjBNK_10acp_client3npm15InstallProgressEEE9drop_slowB20_(a7);
            }
            v28 = (*a7 as i64 + 8) as *mut u64;
            v24 = *v28 as *mut i64;
            v12 = *v24;
            *v24 = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCslNuI3ivjBNK_10acp_client(v28);
            }
          }
        }
        else {
          v24 = *((v13 + -0x20) as *mut *mut i64);
          if v24 == core::ptr::null_mut__ {
            v31 = core::ptr::null_mut__;
            v34 = 0xffffffffffffffff;
            /* kuna: unstructured goto to label_1035ca0b0 */ panic!("kuna: unstructured goto to label_1035ca0b0");
          }
          v12 = *v24;
          *v24 = v12 + 1;
          if v12 < 0 {
            v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
            return (*v5)();
          }
          v31 = *((v13 + -0x20) as *mut *mut u64);
          v34 = 0xffffffffffffffff;
          v12 = *(*a7 as *mut i64);
// label_1035ca0b8:
          if v12 != 0 {
            __RNvXs2_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCslNuI3ivjBNK_10acp_client3npm15InstallProgressEENtNtNtBU_3ops4drop4Drop4dropB1v_(a7);
            v12 = **(*a7 as *mut *mut i64);
            **(*a7 as *mut *mut i64) = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot5StateINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCslNuI3ivjBNK_10acp_client3npm15InstallProgressEEE9drop_slowB20_(a7);
            }
            v28 = (*a7 as i64 + 8) as *mut u64;
            v24 = *v28 as *mut i64;
            v12 = *v24;
            *v24 = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_waker11AtomicWakerE9drop_slowCslNuI3ivjBNK_10acp_client(v28);
            }
          }
          if a5 != 0 {
            if *(*a6 as *mut *mut *const ()) != core::ptr::null_mut__ {
              (**(*a6 as *mut *mut *const ()))(a5);
            }
            v12 = *((*a6 as i64 + 8) as *mut i64);
            if v12 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a5,v12,*(a6[1] as *mut u64));
            }
          }
        }
        if *a4 as *mut *const () != core::ptr::null_mut__ {
          (*(*a4 as *mut *const ()))(a3);
        }
        if a4[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3,a4[1],a4[2]);
        }
        v20._8_8_ = v34; // return-dupe
        v20._0_8_ = v31 as u64;
        return v20._0_16_;
      }
      v32 = v32 - 1 & v32;
    }
  }
  v27 = core::ptr::null_mut__;
  v1 = *(&mut a8[1] as *mut u32);
  v2 = *((a8 as i64 + 0xc) as *mut u32);
  v32 = a8[2];
// label_1035c9960:
  if v32 != 0xffffffffffffffff { // branch-flip
    v33 = (v32 + 8) as *mut i64;
    v12 = *v33;
    *v33 = v12 + 1;
    if v12 < 0 {
      v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
      return (*v5)();
    }
    v40._0_16_ = *(&mut v24[3] as *mut [u8; 16]);
    v39 = *((a0 as i64 + 0x68) as *mut i64) + 1;
    *((a0 as i64 + 0x68) as *mut u64) = v39;
    v12 = *v33;
    *v33 = v12 + 1;
    if (v12 < 0 || (v12 = *((v32 + 8) as *mut i64), *((v32 + 8) as *mut i64) = v12 + 1, v12 < 0)) {
      v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
      return (*v5)();
    }
  }
  else {
    v40._0_16_ = *(&mut v24[3] as *mut [u8; 16]);
    v39 = *((a0 as i64 + 0x68) as *mut i64) + 1;
    *((a0 as i64 + 0x68) as *mut u64) = v39;
  }
  v29 = &mut v6;
  v12 = *v24;
  v31 = 0x1096ef1a0 as *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v6,v12,0x1096ef1a0);
  v62 = v47;
  v63 = v48;
  v64 = v49;
  v65 = v50;
  v57 = v6;
  v58 = v10;
  v59._0_16_ = v44._0_16_;
  v60._0_16_ = v45._0_16_;
  v61._0_16_ = v46._0_16_;
  v66 = v51;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa28,8) as *mut u64;
  v30 = v3;
  v16 = v28;
  v38 = a3;
  if v15 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1035ca194 */ panic!("kuna: unstructured goto to label_1035ca194");
  }
  memcpy(v15,&mut v7,0x9b0);
  *(&mut v15[0x136] as *mut u32) = v1;
  *((v15 as i64 + 0x9b4) as *mut u32) = v2;
  v15[0x137] = v32;
  v20._0_16_ = *(&mut v24[3] as *mut [u8; 16]);
  *(&mut v15[0x138] as *mut [u8; 16]) = v20._0_16_;
  *(&mut v15[0x13a] as *mut u32) = v1;
  *((v15 as i64 + 0x9d4) as *mut u32) = v2;
  v15[0x13b] = v32;
  *(&mut v15[0x13c] as *mut [u8; 16]) = v20._0_16_;
  v15[0x13e] = v28 as u64;
  v15[0x13f] = v3;
  v15[0x140] = v39;
  v15[0x141] = a3 as u64;
  v15[0x142] = a4 as u64;
  *(&mut v15[0x143] as *mut u8) = v27 as u8;
  *(&mut v15[0x144] as *mut u8) = 0;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
  v18 = v28;
  if v16 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1035ca188 */ panic!("kuna: unstructured goto to label_1035ca188");
  }
  *v16 = v15 as u64;
  v16[1] = 0x1096eed58;
  v38 = (v12 + 0x2a8) as *mut [u8; 16];
  v20._0_16_ = *v38;
  v33 = SUB168(v20._0_16_,0);
  v13 = *v33;
  *v33 = v13 + 1;
  if v13 <= -1 {
    v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
    return (*v5)();
  }
  v35 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v26 = SUB168(v35,8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut [u8; 16];
  if v27 != core::ptr::null_mut__ {
    *(*v27 as *mut u64) = 0x1096f13c8;
    *((*v27 as i64 + 8) as *mut u64) = 0x111;
    *(v27[1] as *mut u64) = 0;
    v27[2][0] = 0;
    *(&mut v27[2][8] as *mut u64) = 0x1096ef1a0;
    *(v27[3] as *mut i64) = SUB168(v35,0);
    *(&mut v27[3][8] as *mut i32) = SUB164(v35,8);
    v27[4] = v20._0_16_;
    a4 = (*dat_1099fced8)() as *mut u64;
    v13 = v25;
    if *(&mut a4[1] as *mut u8) & 1 == 0 {
      /* kuna: unstructured goto to label_1035ca1a0 */ panic!("kuna: unstructured goto to label_1035ca1a0");
    }
    loop {
      *(v27[5] as *mut u64) = *a4;
      *(&mut v27[5][8] as *mut *mut u64) = v16;
      *(v27[6] as *mut u64) = 0x1096eed78;
      *(&mut v27[6][8] as *mut *mut u64) = v31;
      (**((v13 + 8) as *mut *mut *const ()))(v27,0);
      v8 = 0x8000000000000012;
      v41 = v27;
      v20._0_16_ = __RNvMs4_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtCshxvaOLs88l5_5alloc2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB31_20AgentConnectionErrorEEE3newB33_(&mut v8);
      v34 = SUB168(v20._0_16_,8);
      v31 = SUB168(v20._0_16_,0);
      if (v31 != core::ptr::null_mut__ && (v14 = *v31, *v31 = v14 + 1, (v14 as i64) < 0)) {
        v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
        return (*v5)();
      }
      if v32 != 0xffffffffffffffff {
        v33 = (v32 + 8) as *mut i64;
        v13 = *v33;
        *v33 = v13 + 1;
        if (v13 < 0 || (v13 = *v33, *v33 = v13 + 1, v13 < 0)) {
          v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
          return (*v5)();
        }
      }
      v18 = 0x1096ef1b8 as *mut u64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v9,v12,0x1096ef1b8);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x230,8) as *mut u64;
      if v15 != core::ptr::null_mut__ { // branch-flip
        *(v15 as *mut u32) = v1;
        *((v15 as i64 + 4) as *mut u32) = v2;
        v15[1] = v32;
        v15[2] = v40._0_8_;
        v15[3] = v40._8_8_;
        v15[4] = v28 as u64;
        v15[5] = v30;
        v15[6] = v39;
        v15[7] = v31 as u64;
        v15[8] = 0xffffffffffffffff;
        v15[9] = v37._0_8_;
        v15[10] = a6 as u64;
        *(&mut v15[0xb] as *mut u32) = v1;
        *((v15 as i64 + 0x5c) as *mut u32) = v2;
        v15[0xc] = v32;
        v14 = v24[4];
        v15[0xd] = v24[3];
        v15[0xe] = v14;
        v14 = v29[0x157];
        v15[0x15] = v29[0x156];
        v15[0x16] = v14;
        v14 = v29[0x159];
        v15[0x17] = v29[0x158];
        v15[0x18] = v14;
        v14 = v29[0x15b];
        v15[0x19] = v29[0x15a];
        v15[0x1a] = v14;
        v15[0x1b] = v75;
        v14 = v29[0x151];
        v15[0xf] = v29[0x150];
        v15[0x10] = v14;
        v14 = v29[0x153];
        v15[0x11] = v29[0x152];
        v15[0x12] = v14;
        *(&mut v15[0x13] as *mut [u8; 16]) = *(&mut v29[0x154] as *mut [u8; 16]);
        *(&mut v15[0x45] as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
        v27 = a6;
        if v17 != core::ptr::null_mut__ {
          *(*v17 as *mut *mut u64) = v15;
          *((*v17 as i64 + 8) as *mut u64) = 0x1096eedb8;
          v37._0_16_ = *v38;
          v13 = *SUB168(v37._0_16_,0);
          *SUB168(v37._0_16_,0) = v13 + 1;
          if 0 <= v13 {
            v36 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
            v29 = SUB128(v36,0);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut u64;
            if v26 != core::ptr::null_mut__ {
              *v26 = 0x1096f13f8;
              v26[1] = 0x111;
              v26[2] = 0;
              *(&mut v26[4] as *mut u8) = 0;
              v26[5] = 0x1096ef1b8;
              v26[6] = v29 as u64;
              *(&mut v26[7] as *mut i32) = SUB124(v36,8);
              *(&mut v26[8] as *mut [u8; 16]) = v37._0_16_;
              if *(&mut a4[1] as *mut u8) & 1 == 0 {
                /* kuna: unstructured goto to label_1035ca1c0 */ panic!("kuna: unstructured goto to label_1035ca1c0");
              }
              /* kuna: unstructured goto to label_1035c9cd4 */ panic!("kuna: unstructured goto to label_1035c9cd4");
            }
            break;
          }
          v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
          return (*v5)();
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x230);
        v17 = a6;
// label_1035ca1c0:
        __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECslNuI3ivjBNK_10acp_client(a4,0);
// label_1035c9cd4:
        v26[10] = *a4;
        v26[0xb] = v17 as u64;
        v30 = 0x1096eed00;
        v26[0xc] = 0x1096eed00;
        v26[0xd] = 0x1096ef1b8;
        __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECslNuI3ivjBNK_10acp_client(v26,0);
        v7 = CONCAT71(v7._1_7_,1);
        v52 = v26 as *mut [u8; 16];
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCslNuI3ivjBNK_10acp_client(&mut v7);
        if (v31 != core::ptr::null_mut__ && (v14 = *v31, *v31 = v14 + 1, (v14 as i64) < 0)) {
          v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
          return (*v5)();
        }
        v55 = 0xff;
        v53 = 0xffffffffffffffff;
        v54 = v39;
        v15 = 0x7fffffffffffffee as *mut u64;
        v7 = 0x8000000000000012;
        v52 = v31 as *mut [u8; 16];
        v56 = a2;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapReNtNtCslNuI3ivjBNK_10acp_client17agent_connections10AgentEntryNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertBT_(&mut v6,a0 as i64 + 0x38,v28,v3,&mut v7);
        if v6 != 0xffffffffffffffff {
          v13 = v6 + 0x7fffffffffffffee;
          if v6 <= 0x8000000000000011 {
            v13 = 2;
          }
          if v13 != 2 { // branch-flip
            if v13 != 1 { // branch-flip
              if v13 == 0 {
                v15 = &mut v6;
                __RNvXsb_NtNtNtCsbUEgOCc5a7I_12futures_util6future6future6sharedINtB5_6SharedINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB1g_6future6future6Futurep6OutputuNtNtB1g_6marker4SendEL_EEENtNtNtB1g_3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v10);
                if v10 != core::ptr::null_mut__ {
                  v13 = *v10;
                  *v10 = v13 + -1;
                  LORelease();
                  if v13 == 1 {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtNtCsbUEgOCc5a7I_12futures_util6future6future6shared5InnerINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_2rc2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionENtB3h_20AgentConnectionErrorEEEE9drop_slowB3j_(&mut v10);
                  }
                }
              }
            }
            else {
              v13 = *v10;
              *v10 = v13 + -1;
              if v13 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtNtCslNuI3ivjBNK_10acp_client17agent_connections15AgentConnectionE9drop_slowBH_(&mut v10);
              }
            }
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client17agent_connections20AgentConnectionErrorEBF_(&mut v6);
          }
        }
        if *(*a7 as *mut i64) == 0 {
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v12,v1,v2);
          if v32 != 0xffffffffffffffff {
            v12 = *((v32 + 8) as *mut i64);
            *((v32 + 8) as *mut i64) = v12 + -1;
            LORelease();
            if v12 == 1 {
              DataMemoryBarrier(2,1);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v32,0x50,8);
            }
          }
          v20._8_8_ = v34;
          v20._0_8_ = v31 as u64;
          return v20._0_16_;
        }
        v42._0_16_ = *a7;
        v43 = *(a7[1] as *mut u64);
        if (v32 != 0xffffffffffffffff && (v13 = *((v32 + 8) as *mut i64), *((v32 + 8) as *mut i64) = v13 + 1, v13 < 0)) {
          v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
          return (*v5)();
        }
        a0 = 0x1096ef1d0 as *mut ();
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v11,v12,0x1096ef1d0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x228,8) as *mut u64;
        if v18 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x228);
          /* kuna: unstructured goto to label_1035ca1dc */ panic!("kuna: unstructured goto to label_1035ca1dc");
        }
        *v18 = v42._0_8_;
        v18[1] = v42._8_8_;
        v18[5] = v40._0_8_;
        v18[6] = v40._8_8_;
        v20._0_16_ = *(&mut v24[3] as *mut [u8; 16]);
        *(&mut v18[0x14] as *mut [u8; 16]) = v69._0_16_;
        v18[0x16] = v70;
        v18[0x17] = v71;
        v18[0x18] = v72;
        v18[0x19] = v73;
        *(&mut v18[0xc] as *mut [u8; 16]) = v20._0_16_;
        *(&mut v18[0xe] as *mut [u8; 16]) = v11._0_16_;
        v18[2] = v43;
        *(&mut v18[3] as *mut u32) = v1;
        *((v18 as i64 + 0x1c) as *mut u32) = v2;
        v18[4] = v32;
        v18[7] = v28 as u64;
        v18[8] = v3;
        v18[9] = v39;
        *(&mut v18[10] as *mut u32) = v1;
        *((v18 as i64 + 0x54) as *mut u32) = v2;
        v18[0xb] = v32;
        v18[0x1a] = v74;
        *(&mut v18[0x10] as *mut [u8; 16]) = v67._0_16_;
        *(&mut v18[0x12] as *mut [u8; 16]) = v68._0_16_;
        *(&mut v18[0x44] as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        v27 = a7;
        if v19 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1035c9edc */ panic!("kuna: unstructured goto to label_1035c9edc");
        }
      }
// label_1035ca188:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      v26 = v15;
      v16 = v18;
// label_1035ca194:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa28);
// label_1035ca1a0:
      __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECslNuI3ivjBNK_10acp_client(a4,0);
      v13 = *(*v27 as *mut i64);
    }
  }
// label_1035ca1f0:
  __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
// label_1035c9edc:
  *v19 = v18 as u64;
  v19[1] = 0x1096eed98;
  v20._0_16_ = *v38;
  v24 = SUB168(v20._0_16_,0);
  v13 = *v24;
  *v24 = v13 + 1;
  if v13 < 0 {
    v5 = SoftwareBreakpoint(1,0x1035ca1f0) as *mut *const ();
    return (*v5)();
  }
  v36 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  a7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
  if a7 != core::ptr::null_mut__ {
    *(*a7 as *mut u64) = 0x1096f13f8;
    *((*a7 as i64 + 8) as *mut u64) = 0x111;
    *(a7[1] as *mut u64) = 0;
    a7[2][0] = 0;
    *(&mut a7[2][8] as *mut u64) = 0x1096ef1d0;
    *(a7[3] as *mut i64) = SUB128(v36,0);
    *(&mut a7[3][8] as *mut i32) = SUB124(v36,8);
    a7[4] = v20._0_16_;
    v15 = v19;
    if *(&mut a4[1] as *mut u8) & 1 == 0 {
// label_1035ca1dc:
      __RINvMs0_NtNtNtNtCs82bWklYMk3w_3std3sys12thread_local6native4lazyINtB6_7StorageNtNtNtBe_6thread2id8ThreadIdzE16get_or_init_slowNvNvNvNvNtCshe69um9x0vu_9scheduler8executor32spawn_local_with_source_location9thread_id2ID27___rust_std_internal_init_fnECslNuI3ivjBNK_10acp_client(a4,0);
    }
    *(a7[5] as *mut u64) = *a4;
    *(&mut a7[5][8] as *mut *mut u64) = v15;
    *(a7[6] as *mut u64) = 0x1096eed00;
    *(&mut a7[6][8] as *mut u64) = 0x1096ef1d0;
    __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMNtCshe69um9x0vu_9scheduler8executorNtBM_13LocalExecutor8schedule0NtBO_12RunnableMetaECslNuI3ivjBNK_10acp_client(a7,0);
    v7 = CONCAT71(v7._1_7_,1);
    v52 = a7;
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCslNuI3ivjBNK_10acp_client(&mut v7);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v12,v1,v2);
    v20._8_8_ = v34;
    v20._0_8_ = v31 as u64;
    return v20._0_16_;
  }
  __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort();
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035ca1f4; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections5state
// Demangled: <acp_client::agent_connections::AgentConnections>::state
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections5state(mut a0: *mut u8, mut a1: *mut (), mut a2: *mut (), mut a3: u64) // return-dupe
{
  let mut v1: i64; // x1 | x23
  let mut v2: u64; // x25
  let mut v3: *mut i64; // stack - 0x918 | x10
  let mut v4: u64; // tmp
  let mut v5: [u8; 6]; // stack - 0x930
  let mut v6: i64; // d0 | stack - 0x4d0 | stack - 0x92a | x8 | x9
  let mut v7: u16; // stack - 0x92a
  let mut v8: [u8; 6]; // stack - 0x928
  let mut v9: u64; // x0 | x28
  let mut v10: *mut (); // x1
  let mut v11: u8; // b8 | d8 | h8 | s8 | w8
  let mut v12: u8; // w8
  let mut v13: u64; // x22 | x8
  let mut v14: *mut i64; // stack - 0x928 | x8
  let mut v15: u8; // w9
  let mut v16: u8; // w9
  let mut v17: u8; // w9
  let mut v18: i64; // stack - 0x4d0 | stack - 0x920 | tmp_ldxn | x26 | x9
  let mut v19: i64; // x9
  let mut v20: i64; // x9
  let mut v21: *mut i64; // d1 | stack - 0x4c8 | stack - 0x930 | x21
  let mut v22: i64; // tmp_ldxn | x11 | x24 | x8 | x9
  let mut v23: u64; // d9
  let mut v24: u16; // stack - 0x922
  let mut v25: [u8; 6]; // stack - 0x920
  let mut v26: u16; // stack - 0x91a
  let mut v27: [u8; 6]; // stack - 0x918
  let mut v28: u16; // stack - 0x912
  let mut v29: [u8; 6]; // stack - 0x910
  let mut v30: u64; // q0 | stack - 0x4b0 | stack - 0x90a | x8
  let mut v31: *mut i64; // d1 | q0 | stack - 0x4c8 | stack - 0x922 | stack - 0x930 | x21 | x8
  let mut v32: u64; // d1 | q1 | stack - 0x4c0 | stack - 0x91a
  let mut v33: u64; // d0 | q1 | stack - 0x4b8 | stack - 0x912
  let mut v34: u64; // q0 | stack - 0x4b0 | x8
  
  v7 = 0;
  v5 = 0;
  if *((a1 as i64 + 0x50) as *mut i64) != 0 {
    v9 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneReECslNuI3ivjBNK_10acp_client(a1 as i64 + 0x58);
    v22 = 0;
    v18 = *((a1 as i64 + 0x38) as *mut i64);
    v2 = *((a1 as i64 + 0x40) as *mut u64);
    v11 = (v9 >> 0x39) as u8;
    v9 &= v2;
    v23 = *((v18 + v9) as *mut u64);
    v13 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == v11),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == v11),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == v11),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == v11),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == v11),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == v11),CONCAT11(-(((v23 as u64) >> 8) as u8 == v11),-(v23 as u8 == v11)))))))) & 0x8080808080808080;
// label_1035ca268:
    if v13 == 0 {
      if NEON_umaxv(CONCAT17(-(((v23 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v23 as u64) >> 8) as u8 == 0xff),-(v23 as u8 == 0xff)))))))),1) & 1 == 0 {
        v22 += 8;
        v9 = v9 + v22 & v2;
        v23 = *((v18 + v9) as *mut u64);
        v13 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == v11),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == v11),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == v11),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == v11),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == v11),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == v11),CONCAT11(-(((v23 as u64) >> 8) as u8 == v11),-(v23 as u8 == v11)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1035ca268 */ panic!("kuna: unstructured goto to label_1035ca268");
      }
      /* kuna: unstructured goto to label_1035ca36c */ panic!("kuna: unstructured goto to label_1035ca36c");
    }
    v4 = (v13 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v13 >> 7 & 0xff00ff00ff00ff) << 8;
    v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
    v1 = v18 + (v9 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v2) * -0x38;
    if (a3 != *((v1 + -0x30) as *mut u64) || (v10 = *((v1 + -0x38) as *mut *mut ()), memcmp(a2,v10,a3) != 0)) {
      v13 = v13 - 1 & v13;
      /* kuna: unstructured goto to label_1035ca268 */ panic!("kuna: unstructured goto to label_1035ca268");
    }
    v13 = *((v1 + -0x28) as *mut u64);
    v22 = v13 + 0x7fffffffffffffee;
    if v13 <= 0x8000000000000011 {
      v22 = 2;
    }
    if v22 <= 1 {
      if v22 != 0 { // branch-flip
        if *((v1 + -0x18) as *mut u8) & 1 != 0 { // branch-flip
          __RNvXs1l_NtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agentNtB6_18InitializeResponseNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,*((v1 + -0x20) as *mut i64) + 0x10);
          memcpy(&mut v7,&mut v6,0x458);
          v12 = 3;
          v17 = v15;
        }
        else {
          __RNvXs1l_NtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agentNtB6_18InitializeResponseNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,*((v1 + -0x20) as *mut i64) + 0x10);
          memcpy(&mut v7,&mut v6,0x458);
          v12 = 2;
          v17 = v16;
        }
      }
      else if *((v1 + -7) as *mut u8) & 1 != 0 { // branch-flip
        v12 = 0;
        v17 = *((v1 + -8) as *mut u8);
      }
      else {
        v12 = 1;
        v17 = 0;
      }
      /* kuna: unstructured goto to label_1035ca52c */ panic!("kuna: unstructured goto to label_1035ca52c");
    }
    if v22 == 2 {
      v18 = v13 + 0x7ffffffffffffff5;
      v22 = v18;
      if v13 <= 0x800000000000000a {
        v22 = 5;
      }
      if 3 <= v22 { // branch-flip
        if 5 <= v22 { // branch-flip
          if v22 != 5 { // branch-flip
            v21 = *((v1 + -0x20) as *mut *mut i64);
            if 5 <= (v21 as i64) { // branch-flip
              if 7 <= (v21 as i64) { // branch-flip
                if v21 == 0x7 as *mut i64 {
                  /* kuna: unstructured goto to label_1035ca49c */ panic!("kuna: unstructured goto to label_1035ca49c");
                }
                if v21 != 0x8 as *mut i64 {
                  /* kuna: unstructured goto to label_1035ca4e4 */ panic!("kuna: unstructured goto to label_1035ca4e4");
                }
              }
              else if v21 != 0x5 as *mut i64 { // branch-flip
// label_1035ca4e4:
                v14 = *((v1 + -0x18) as *mut *mut i64);
                v18 = *v14;
                *v14 = v18 + 1;
                if v18 < 0 {
                  (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))(); // jump-as-call, return-dupe
                  return;
                }
                v24 = ((v14 as u64) >> 0x30) as u16;
                v8 = SUB86(v14,0);
              }
              else {
                v14 = *((v1 + -0x18) as *mut *mut i64);
                v22 = *v14;
                *v14 = v22 + 1;
                if v22 < 0 {
                  (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))();
                  return;
                }
                v18 = *((v1 + -0x10) as *mut i64);
                v3 = *((v1 + -8) as *mut *mut i64);
                v22 = *v3;
                *v3 = v22 + 1;
                if v22 < 0 {
                  (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))();
                  return;
                }
                v24 = ((v14 as u64) >> 0x30) as u16;
                v8 = SUB86(v14,0);
                v26 = ((v18 as u64) >> 0x30) as u16;
                v25 = v18 as [u8; 6];
                v28 = ((v3 as u64) >> 0x30) as u16;
                v27 = SUB86(v3,0);
              }
            }
            else if 3 <= (v21 as i64) { // branch-flip
// label_1035ca49c:
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,v1 + -0x18);
              v18 = v20;
            }
            else if (0x2 as *mut i64) <= v21 {
              v18 = *((v1 + -0x10) as *mut i64);
              v24 = ((*((v1 + -0x18) as *mut u64) as u64) >> 0x30) as u16;
              v8 = *((v1 + -0x18) as *mut u64) as [u8; 6];
              v26 = ((v18 as u64) >> 0x30) as u16;
              v25 = v18 as [u8; 6];
            }
            v5 = SUB86(v21,0);
            v32 = CONCAT26(v24,v8);
            v33 = CONCAT26(v26,v25);
            v34 = CONCAT26(v28,v27);
            v6 = -0x7fffffffffffffef;
            v31 = v21;
          }
          else {
            __RNvXs1_NtCslNuI3ivjBNK_10acp_client10connectionNtB5_15ConnectionErrorNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,(v1 + -0x28) as *mut u64);
            v18 = v19;
          }
        }
        else {
          if v22 != 3 {
            v31 = *((v1 + -0x20) as *mut *mut i64);
            v22 = *v31;
            *v31 = v22 + 1;
            if v22 < 0 {
              (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))();
              return;
            }
            v18 = -0x7ffffffffffffff1;
            /* kuna: unstructured goto to label_1035ca44c */ panic!("kuna: unstructured goto to label_1035ca44c");
          }
          v22 = -3;
// label_1035ca430:
          v6 = v22 + -0x7fffffffffffffef;
        }
      }
      else {
        if v22 != 0 { // branch-flip
          if v22 != 1 {
            v22 = -4;
            /* kuna: unstructured goto to label_1035ca430 */ panic!("kuna: unstructured goto to label_1035ca430");
          }
          v31 = *((v1 + -0x20) as *mut *mut i64);
          v22 = *v31;
          *v31 = v22 + 1;
          if v22 < 0 {
            (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))();
            return;
          }
          v18 = -0x7ffffffffffffff4;
        }
        else {
          v31 = *((v1 + -0x20) as *mut *mut i64);
          v22 = *v31;
          *v31 = v22 + 1;
          if v22 < 0 {
            (*(SoftwareBreakpoint(1,0x1035ca56c) as *mut *const ()))();
            return;
          }
          v18 = -0x7ffffffffffffff5;
        }
// label_1035ca44c:
        v6 = v18;
      }
      v17 = v18 as u8;
      v8 = ((v6 as u64) >> 0x10) as [u8; 6];
      v7 = v6 as u16;
      v25 = ((v31 as u64) >> 0x10) as [u8; 6];
      v24 = SUB82(v31,0);
      v27 = ((v32 as u64) >> 0x10) as [u8; 6];
      v26 = v32 as u16;
      v29 = ((v33 as u64) >> 0x10) as [u8; 6];
      v28 = v33 as u16;
      v30 = v34;
      v12 = 4;
// label_1035ca52c:
      *a0 = v12;
      a0[1] = v17;
      memcpy(&mut a0[2],&mut v5,0x45e);
      return;
    }
  }
// label_1035ca36c:
  *a0 = 0xff;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035ca56c; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections6global
// Demangled: <acp_client::agent_connections::AgentConnections>::global
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_16AgentConnections6global(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u64; // tmp
  let mut v2: u64; // x12
  let mut v3: [u8; 32]; // stack - 0x130
  let mut v4: u64; // d1 | stack - 0x60
  let mut v5: [u8; 16]; // d1 | q0 | q1 | ram 0x107eb2cf0 | stack - 0x98 | x0
  let mut v6: i64; // stack - 0x110 | x8
  let mut v7: *mut (); // d0 | stack - 0xa0 | x0 | x20
  let mut v8: *mut i64; // x0 | x21
  let mut v9: i64; // tmp_ldxn | x8
  let mut v10: u64; // x9
  let mut v11: i64; // x10
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: u64; // d2 | x20
  let mut v15: [u8; 16]; // q0 | x1:x0
  let mut v16: i64; // stack - 0x108 | x9
  let mut v17: u64; // stack - 0x100
  let mut v18: u64; // stack - 0xf8
  let mut v19: u64; // stack - 0xf0
  let mut v20: u64; // stack - 0xe8
  let mut v21: u64; // stack - 0xe0
  let mut v22: [u8; 16]; // q0 | ram 0x1096eedd8 | stack - 0xd8
  let mut v23: [u8; 16]; // q1 | ram 0x1096eede8 | stack - 0xc8
  let mut v24: i64; // stack - 0xb8 | x0 | x8
  let mut v25: i64; // stack - 0xb0 | x1
  let mut v26: u64; // stack - 0xa8
  let mut v27: u64; // d0 | q1 | stack - 0x88
  let mut v28: u64; // d1 | stack - 0x60 | stack - 0x80
  let mut v29: u64; // q1 | stack - 0x58 | stack - 0x78
  let mut v30: [u8; 16]; // q2 | stack - 0x50 | stack - 0x70
  let mut v31: u64; // q1 | stack - 0x58
  let mut v32: [u8; 16]; // q2 | stack - 0x50
  
  if *((a1 as i64 + 0x408) as *mut i64) != 0 {
    v9 = 0;
    v10 = *((a1 as i64 + 0x3f8) as *mut u64);
    v11 = *((a1 as i64 + 0x3f0) as *mut i64);
    v15 = ZEXT816(0x7979797979797979);
    v12 = v10 & 0xf303d0a403e12357;
    v14 = *((v11 + v12) as *mut u64);
    v2 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v15,1)),-(v14 as u8 == SUB161(v15,0)))))))));
    loop {
      v2 &= 0x8080808080808080;
      while v2 != 0 {
        v1 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v13 = v11 + (v12 + ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) & v10) * -0x20;
        if *((v13 + -0x18) as *mut i64) == -0xcfc2f5bfc1edca9 && *((v13 + -0x20) as *mut i64) == 0x261fca099cabf853 {
          v14 = *((v13 + -0x10) as *mut u64);
          (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v6,v14);
          if v16 == -0xcfc2f5bfc1edca9 && v6 == 0x261fca099cabf853 {
            __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v14);
            return;
          }
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096f1ce0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v2 = v2 - 1 & v2;
      }
      if NEON_umaxv(CONCAT17(-(((v14 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v14 as u64) >> 8) as u8 == 0xff),-(v14 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v9 += 8;
      v12 = v12 + v9 & v10;
      v14 = *((v11 + v12) as *mut u64);
      v2 = CONCAT17(-(((v14 as u64) >> 0x38) as u8 == SUB161(v15,7)),CONCAT16(-(((v14 as u64) >> 0x30) as u8 == SUB161(v15,6)),CONCAT15(-(((v14 as u64) >> 0x28) as u8 == SUB161(v15,5)),CONCAT14(-(((v14 as u64) >> 0x20) as u8 == SUB161(v15,4)),CONCAT13(-(((v14 as u64) >> 0x18) as u8 == SUB161(v15,3)),CONCAT12(-(((v14 as u64) >> 0x10) as u8 == SUB161(v15,2)),CONCAT11(-(((v14 as u64) >> 8) as u8 == SUB161(v15,1)),-(v14 as u8 == SUB161(v15,0)))))))));
    }
  }
  *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCslNuI3ivjBNK_10acp_client17agent_connections16AgentConnectionsEB1a_(v3,a1 as i64 + 0x28);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v3);
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v5,v3);
  v7 = a1;
  v8 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v8[2] as *mut u8) != 0x1 { // branch-flip
    v15 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v25 = SUB168(v15,8);
    v24 = SUB168(v15,0);
    v8[1] = v25;
    *(&mut v8[2] as *mut u8) = 1;
  }
  else {
    v24 = *v8;
    v25 = v8[1];
  }
  v23._0_16_ = dat_1096eede8;
  v22._0_16_ = dat_1096eedd8;
  *v8 = v24 + 1;
  v6 = 0;
  v16 = 8;
  v17 = 0;
  v18 = 0;
  v26 = 0;
  v20 = 0;
  v21 = 0;
  v19 = 8;
  if v5._8_8_ != -1 {
    v9 = *((v5._8_8_ + 8) as *mut i64);
    *((v5._8_8_ + 8) as *mut i64) = v9 + -1;
    LORelease();
    if v9 == 1 {
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5._8_8_,0x50,8);
    }
  }
  if *((a1 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
    v27 = *((*((a1 as i64 + 0x140) as *mut i64) + *((a1 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
  }
  else {
    v27 = 0;
  }
  v28 = v4;
  v29 = v31;
  v30._0_16_ = v32._0_16_;
  v5._0_16_ = dat_107eb2cf0;
  v7 = CONCAT44(v7._4_4_,5) as *mut ();
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v7);
  __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCslNuI3ivjBNK_10acp_client17agent_connections16AgentConnectionsEB19_(&mut v7,a1 as i64 + 0x28,v3,&mut v6);
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
  __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,&mut v7);
  __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCslNuI3ivjBNK_10acp_client17agent_connections22GlobalAgentConnectionsEBU_(a1,&mut v6);
  *a0 = v7 as u64;
  a0[1] = v5._0_8_;
  a0[2] = v5._8_8_;
  a0[3] = v27;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035caa9c; symbol: __RNvMs2_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_15AgentConnection6policy
// Demangled: <acp_client::agent_connections::AgentConnection>::policy
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_15AgentConnection6policy(mut a0: *mut ()) -> u64
{
  if (*((a0 as i64 + 0x538) as *mut i64) == 10 && (s_107eb75ec._372_8_ == **((a0 as i64 + 0x530) as *mut *mut i64) && s_107eb75ec._380_2_ == *(&mut (*((a0 as i64 + 0x530) as *mut *mut i64))[1] as *mut i16))) {
    return 0x1096f5700;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_connection_agents_are_allowlistedACP_initialization_has_not_succeededACP_connection_is_closedACP_s_early_notification_buffer_overflowed_during_session_creation__initial_state_may_be_incompletea_Display_implementation_returned_an_error_unexpectedlyErrorTask::poll__downcast_type_mismatchACP_connection_store_stoppedACP_agent_connection_endedAfterFailureUpdateUpdateFailed_,0x21,0x1096ef1e8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035caafc; symbol: __RNvMs3_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_12AgentSession6cancel
// Demangled: <acp_client::agent_connections::AgentSession>::cancel
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_12AgentSession6cancel(mut a0: *mut (), mut a1: *mut ())
{
  let mut v1: [u64; 9]; // stack - 0x88
  let mut v2: u64; // d0 | stack - 0xc8
  let mut v3: i64; // stack - 0xc0 | tmp_ldxn | x8
  let mut v4: i64; // tmp_ldxn | x10 | x9
  let mut v5: *mut [u8; 16]; // stack - 0x90 | x0 | x20
  let mut v6: i64; // x8
  let mut v7: [u8; 16]; // d0 | q0
  let mut v8: u64; // d0 | stack - 0xc8
  let mut v9: i64; // stack - 0xc0 | x8
  let mut v10: [u8; 16]; // q1 | stack - 0xb8
  let mut v11: u64; // stack - 0xa8 | x9
  let mut v12: [u8; 16]; // q0 | stack - 0xa0
  let mut v13: *mut [u8; 16]; // stack - 0x90 | x0 | x20
  let mut v14: *mut i64; // stack - 0x40 | x9
  let mut v15: u64; // stack - 0x38 | x10
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
  if v5 != core::ptr::null_mut__ { // branch-flip
    v7._8_8_ = 1;
    v7._0_8_ = 1;
    *v5 = v7._0_16_;
    *(v5[1] as *mut u64) = 0xfffffffffffffffe;
    v5[3][0] = 0;
    *(&mut v5[3][8] as *mut u64) = 0;
    v5[4][8] = 0;
    *(v5[5] as *mut u64) = 0;
    v5[6][0] = 0;
    v5[6][8] = 0;
    v3 = *(*v5 as *mut i64);
    *(*v5 as *mut i64) = v3 + 1;
    if 0 <= v3 {
      v8 = *((a1 as i64 + 0x90) as *mut u64);
      v3 = *((a1 as i64 + 0x98) as *mut i64);
      if (v3 == -1 || (v4 = *((v3 + 8) as *mut i64), *((v3 + 8) as *mut i64) = v4 + 1, 0 <= v4)) {
        v10._0_16_ = *((a1 as i64 + 0xa0) as *mut [u8; 16]);
        v11 = *((a1 as i64 + 0xb0) as *mut u64);
        v12._0_16_ = *((a1 as i64 + 0xb8) as *mut [u8; 16]);
        v13 = v5;
        v6 = *((a1 as i64 + 0x88) as *mut i64);
        v14 = *((a1 as i64 + 0x78) as *mut *mut i64);
        v4 = *v14;
        *v14 = v4 + 1;
        v2 = v8;
        v9 = v3;
        if 0 <= v4 {
          v15 = *((a1 as i64 + 0x80) as *mut u64);
          v1[0] = 0xffffffffffffffff;
          __RINvMs2_NtCslNuI3ivjBNK_10acp_client7sessionINtNtB8_10connection10ConnectionNtNtB8_17agent_connections14ForegroundWorkE14cancel_sessionNCINvMs5_B1e_NtB1e_13ConnectionKey16response_channeluuNCNvMs3_B1e_NtB1e_12AgentSession6cancel0E0EB8_(a0,v6 + 0x10,v1,&mut v2);
          *((a0 as i64 + 0x28) as *mut *mut [u8; 16]) = v5;
          *((a0 as i64 + 0x38) as *mut u8) = 0;
          *((a0 as i64 + 0x58) as *mut u8) = 0;
          return;
        }
      }
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
  }
  (*(SoftwareBreakpoint(1,0x1035cac10) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035cac10; symbol: __RNvMs3_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_12AgentSession6prompt
// Demangled: <acp_client::agent_connections::AgentSession>::prompt
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_12AgentSession6prompt(mut a0: *mut i64, mut a1: *mut (), mut a2: *mut [u8; 16])
{
  let mut v1: i64; // stack - 0xd8 | x8
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0xa8 | stack - 0xb0 | stack - 0xc0 | stack - 0xc8
  let mut v3: u64; // d0 | stack - 0x118
  let mut v4: i64; // stack - 0x110 | tmp_ldxn | x8
  let mut v5: i64; // tmp_ldxn | x10 | x9
  let mut v6: *mut [u8; 16]; // stack - 0xe0 | x0 | x20
  let mut v7: i64; // x9
  let mut v8: [u8; 16]; // d0 | q0
  let mut v9: u64; // d0 | stack - 0x118
  let mut v10: i64; // stack - 0x110 | x8
  let mut v11: [u8; 16]; // q1 | stack - 0x108
  let mut v12: u64; // stack - 0xf8 | x9
  let mut v13: [u8; 16]; // q0 | stack - 0xf0
  let mut v14: *mut [u8; 16]; // stack - 0xe0 | x0 | x20
  let mut v15: i64; // stack - 0xd0 | x9
  let mut v16: u64; // d0 | stack - 0xb0 | stack - 0xc8
  let mut v17: u64; // q0 | stack - 0xa8 | stack - 0xc0
  let mut v18: i64; // stack - 0xb8 | x10
  let mut v19: i64; // stack - 0xa0 | stack - 0xb8 | x10 | x11 | x8
  let mut v20: u64; // stack - 0x98
  let mut v21: *mut i64; // stack - 0x50 | x8
  let mut v22: u64; // stack - 0x48 | x10
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut [u8; 16];
  if v6 != core::ptr::null_mut__ { // branch-flip
    v8._8_8_ = 1;
    v8._0_8_ = 1;
    *v6 = v8._0_16_;
    *(v6[1] as *mut u64) = 0xfffffffffffffffd;
    v6[6][8] = 0;
    *(v6[7] as *mut u64) = 0;
    v6[8][0] = 0;
    *(&mut v6[8][8] as *mut u64) = 0;
    v6[9][8] = 0;
    v6[10][0] = 0;
    v4 = *(*v6 as *mut i64);
    *(*v6 as *mut i64) = v4 + 1;
    if 0 <= v4 {
      v9 = *((a1 as i64 + 0x90) as *mut u64);
      v4 = *((a1 as i64 + 0x98) as *mut i64);
      if (v4 == -1 || (v5 = *((v4 + 8) as *mut i64), *((v4 + 8) as *mut i64) = v5 + 1, 0 <= v5)) {
        v11._0_16_ = *((a1 as i64 + 0xa0) as *mut [u8; 16]);
        v12 = *((a1 as i64 + 0xb0) as *mut u64);
        v13._0_16_ = *((a1 as i64 + 0xb8) as *mut [u8; 16]);
        v14 = v6;
        v7 = *((a1 as i64 + 0x88) as *mut i64);
        v21 = *((a1 as i64 + 0x78) as *mut *mut i64);
        v5 = *v21;
        *v21 = v5 + 1;
        v3 = v9;
        v10 = v4;
        if 0 <= v5 {
          v22 = *((a1 as i64 + 0x80) as *mut u64);
          v2._0_16_ = *a2;
          v19 = *(a2[1] as *mut i64);
          v20 = 0xffffffffffffffff;
          __RINvMs2_NtCslNuI3ivjBNK_10acp_client7sessionINtNtB8_10connection10ConnectionNtNtB8_17agent_connections14ForegroundWorkE15session_requestNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agent13PromptRequestNtB2c_14PromptResponseuNCINvB2_6promptNCINvMs5_B1e_NtB1e_13ConnectionKey16response_channelB3m_B3m_NCNvMs3_B1e_NtB1e_12AgentSession6prompt0E0E0NCB3L_s_0B3Y_EB8_(&mut v1,v7 + 0x10,v2,&mut v3);
          if v1 != -1 {
            v2._8_8_ = v17;
            v2._0_8_ = v16;
            v19 = v18;
          }
          *a0 = v1;
          a0[1] = v15;
          a0[2] = v2._0_8_;
          a0[3] = v2._8_8_;
          a0[4] = v19;
          a0[5] = v6 as i64;
          *(&mut a0[7] as *mut u8) = 0;
          *(&mut a0[0xc] as *mut u8) = 0;
          return;
        }
      }
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
  }
  (*(SoftwareBreakpoint(1,0x1035cad68) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035cb1e8; symbol: __RNvMs5_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_13ConnectionKey22require_authentication
// Demangled: <acp_client::agent_connections::ConnectionKey>::require_authentication
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs5_NtCslNuI3ivjBNK_10acp_client17agent_connectionsNtB5_13ConnectionKey22require_authentication(mut a0: u64, mut a1: u64) // return-dupe x2
{
  let mut v1: i32; // stack - 0x50 | stack - 0x80 | w8
  let mut v2: u64; // stack - 0x50 | w8 | w9 | x8
  let mut v3: u64; // stack - 0x60 | x0 | x20
  let mut v4: u8; // stack - 0x51 | w8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u32; // stack - 0x4c | stack - 0x7c | w9
  let mut v7: i64; // stack - 0x78 | x0
  let mut v8: *mut u8; // sp | stack - 0x48 | x10
  let mut v9: *mut u8; // stack - 0x40 | x8
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2);
  if v2 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
    v2 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECslNuI3ivjBNK_10acp_client(_entity_releasedacp_client::agent_connections::AgentConnectionsSession_creation_sequence_exhaustedunknown_,0xf,&mut v2) as *mut u64;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
    return;
  }
  v1 = v2 as i32;
  v6 = v2._4_4_;
  v7 = v8 as i64;
  v4 = 0;
  v2 = &mut v3;
  v9 = &mut v4;
  v3 = a0;
  v8 = &mut v1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v1,_acp_client::agent_connections::AgentConnectionsSession_creation_sequence_exhaustedunknown_,0x2f,&mut v2,0x1096eef58);
  if v4 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096eee50); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
  if v7 == -1 {
    return;
  }
  v5 = *((v7 + 8) as *mut i64);
  *((v7 + 8) as *mut i64) = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035cb4a4; symbol: __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids
// Demangled: acp_client::session::config_ids
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids(mut a0: *mut ())
{
  let mut v1: u64; // x2
  let mut v2: [u8; 16]; // d0 | q0 | ram 0x1096eedd8 | stack - 0x60
  let mut v3: i64; // d0 | stack - 0x40 | x0 | x9
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut i64; // x0 | x1 | x21
  let mut v6: u64; // x0
  let mut v7: *mut u64; // x22 | x8
  let mut v8: *mut u64; // x19
  let mut v9: i64; // x1 | x20
  let mut v10: [u8; 16]; // x1:x0
  let mut v11: [u8; 16]; // d1 | q1 | ram 0x1096eede8 | stack - 0x50
  let mut v12: i64; // q0 | stack - 0x38 | x1 | x10
  
  v10 = (*dat_1099fcff8)();
  v9 = SUB168(v10,8);
  v5 = SUB168(v10,0);
  if *(&mut v5[2] as *mut u8) != 0x1 { // branch-flip
    v10 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v12 = SUB168(v10,8);
    v3 = SUB168(v10,0);
    v5[1] = v12;
    *(&mut v5[2] as *mut u8) = 1;
  }
  else {
    v3 = *v5;
    v12 = v5[1];
  }
  *v5 = v3 + 1;
  v2._0_16_ = dat_1096eedd8;
  v11._0_16_ = dat_1096eede8;
  if v9 != 0 {
    v6 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agent15SessionConfigIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE0ECslNuI3ivjBNK_10acp_client(v2,v9,&mut v3,1);
    v8 = (a0 as i64 + 0xd0) as *mut u64;
    loop {
      v5 = v8[-1] as *mut i64;
      v1 = *v8;
      v4 = *v5;
      *v5 = v4 + 1;
      if v4 < 0 {
        (*(SoftwareBreakpoint(1,0x1035cb5a4) as *mut *const ()))(v6,v5,v1); // jump-as-call
        return;
      }
      v8 = &mut v8[0x1b];
      v6 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agent15SessionConfigIduNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCslNuI3ivjBNK_10acp_client(v2,v5,v1);
      v9 -= 1;
      if !(v9 != 0) {
        break;
      }
    }
  }
  *v7 = v2._0_8_;
  v7[1] = v2._8_8_;
  v7[2] = v11._0_8_;
  v7[3] = v11._8_8_;
  v7[4] = v3;
  v7[5] = v12;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035cb5a4; symbol: __RNvNtCslNuI3ivjBNK_10acp_client7session11agent_error
// Demangled: acp_client::session::agent_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client7session11agent_error(mut a0: *mut u64, mut a1: *mut u64)
{
  let mut v1: *mut u64; // x0
  let mut v2: u64; // d1
  let mut v3: u64; // q1
  let mut v4: u64; // d2
  let mut v5: u64; // q2
  let mut v6: u64; // q3
  let mut v7: u64; // d4
  let mut v8: u64; // q4
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
  if v1 != core::ptr::null_mut__ {
    v2 = a1[8];
    v3 = a1[9];
    v4 = a1[10];
    v5 = a1[0xb];
    v7 = a1[4];
    v8 = a1[5];
    v6 = a1[7];
    v1[8] = a1[6];
    v1[9] = v6;
    v1[10] = v2;
    v1[0xb] = v3;
    v1[0xc] = v4;
    v1[0xd] = v5;
    v2 = *a1;
    v3 = a1[1];
    v4 = a1[2];
    v5 = a1[3];
    *v1 = 1;
    v1[1] = 1;
    v1[2] = v2;
    v1[3] = v3;
    v1[0xe] = a1[0xc];
    v1[4] = v4;
    v1[5] = v5;
    v1[6] = v7;
    v1[7] = v8;
    *a0 = 6;
    a0[1] = v1 as u64;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035cb618; symbol: __RNvNtCslNuI3ivjBNK_10acp_client7session12resume_error
// Demangled: acp_client::session::resume_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client7session12resume_error(mut a0: *mut u64, mut a1: *mut (), mut a2: u64, mut a3: *mut u64)
{
  let mut v1: *mut u64; // x0 | x22 | x25
  let mut v2: *mut u64; // x0 | x25
  let mut v3: *mut (); // x0 | x23
  let mut v4: i64; // x1 | x24 | x9
  let mut v5: u64; // d1 | x24 | x8
  let mut v6: u64; // q1
  let mut v7: u64; // d2
  let mut v8: u64; // q2
  let mut v9: u64; // q3
  let mut v10: u64; // d4
  let mut v11: u64; // q4
  let mut v12: [u8; 16]; // x1:x0
  
  if *(&mut a3[0xc] as *mut i32) == 7 {
    if 0 <= (a2 as i64) {
      if a2 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v5 = 1;
        v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
        if v3 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1035cb650 */ panic!("kuna: unstructured goto to label_1035cb650");
        }
        memcpy(v3,a1,a2);
        v12 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,a2);
        v4 = SUB168(v12,8);
        v2 = SUB168(v12,0);
      }
      else {
        v3 = 0x1 as *mut ();
        v12 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0);
        v4 = SUB168(v12,8);
        v2 = SUB168(v12,0);
      }
      v1 = v2;
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v2) as *mut u64;
      }
      if v1 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v2,v4);
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      *v1 = 1;
      v1[1] = 1;
      memcpy(&mut v1[2],v3,a2);
      if a2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,a2,1);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
      if v2 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
      }
      v5 = a3[8];
      v6 = a3[9];
      v7 = a3[10];
      v8 = a3[0xb];
      v10 = a3[4];
      v11 = a3[5];
      v9 = a3[7];
      v2[8] = a3[6];
      v2[9] = v9;
      v2[10] = v5;
      v2[0xb] = v6;
      v2[0xc] = v7;
      v2[0xd] = v8;
      v5 = *a3;
      v6 = a3[1];
      v7 = a3[2];
      v8 = a3[3];
      *v2 = 1;
      v2[1] = 1;
      v2[2] = v5;
      v2[3] = v6;
      v2[0xe] = a3[0xc];
      v2[4] = v7;
      v2[5] = v8;
      v2[6] = v10;
      v2[7] = v11;
      a0[1] = v1 as u64;
      a0[2] = a2;
      v5 = 5;
      v4 = 0x18;
      /* kuna: unstructured goto to label_1035cb784 */ panic!("kuna: unstructured goto to label_1035cb784");
    }
    v5 = 0;
// label_1035cb650:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,a2);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
  if v2 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
  }
  v5 = a3[8];
  v6 = a3[9];
  v7 = a3[10];
  v8 = a3[0xb];
  v10 = a3[4];
  v11 = a3[5];
  v9 = a3[7];
  v2[8] = a3[6];
  v2[9] = v9;
  v2[10] = v5;
  v2[0xb] = v6;
  v2[0xc] = v7;
  v2[0xd] = v8;
  v5 = *a3;
  v6 = a3[1];
  v7 = a3[2];
  v8 = a3[3];
  *v2 = 1;
  v2[1] = 1;
  v2[2] = v5;
  v2[3] = v6;
  v2[0xe] = a3[0xc];
  v2[4] = v7;
  v2[5] = v8;
  v2[6] = v10;
  v2[7] = v11;
  v5 = 6;
  v4 = 8;
// label_1035cb784:
  *((a0 as i64 + v4) as *mut *mut u64) = v2;
  *a0 = v5;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035d8ee4; symbol: __RINvMNtCslNuI3ivjBNK_10acp_client10connectionINtB3_10ConnectionNtNtB5_17agent_connections14ForegroundWorkE7connectNcNtBZ_10Connection0EB5_
// Demangled: <acp_client::connection::Connection<acp_client::agent_connections::ForegroundWork>>::connect::<acp_client::agent_connections::ForegroundWork::Connection>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMNtCslNuI3ivjBNK_10acp_client10connectionINtB3_10ConnectionNtNtB5_17agent_connections14ForegroundWorkE7connectNcNtBZ_10Connection0EB5_(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut i64) // return-dupe
{
  let mut v1: u64; // x10
  let mut v2: *mut u64; // x9
  let mut v3: u64; // x12 | x9
  let mut v4: bool; // tmp
  let mut v5: u8; // tmp_ldwn | w8
  let mut v6: u64; // stack - 0x130 | x0 | x28
  let mut v7: u32; // stack - 0x108 | w10
  let mut v8: [u8; 16]; // q0 | stack - 0x115 | stack - 0x116 | stack - 0x118 | stack - 0x160
  let mut v9: [u8; 16]; // q0 | stack - 0x100
  let mut v10: u64; // stack - 0x128 | x19
  let mut v11: *mut [u8; 16]; // stack - 0x170 | stack - 0xa8 | stack - 0xe8 | x13 | x21 | x8
  let mut v12: [u8; 16]; // q0 | q1 | stack - 0x130 | stack - 0x170 | stack - 0x90 | x19 | x27 | x28 | x8
  let mut v13: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0x90 | x8
  let mut v14: *mut [u8; 16]; // stack - 0xa8 | x0 | x19 | x21 | x23 | x8
  let mut v15: *mut [u8; 16]; // stack - 0xc8 | x0 | x23 | x8 | x9
  let mut v16: *mut i64; // q0 | stack - 0x148 | stack - 0xb0 | stack - 0xf0 | stack - 0xf8 | x1 | x21 | x8
  let mut v17: *mut i64; // stack - 0xd8 | x0 | x22 | x28 | x8
  let mut v18: *mut [u8; 16]; // stack - 0xc0 | stack - 0xd0 | x0 | x22 | x8
  let mut v19: *mut i64; // d0 | stack - 0x100 | stack - 0x160 | stack - 0xb8 | stack - 0xe0 | x8 | x9
  let mut v20: *mut [u8; 16]; // stack - 0xc0 | stack - 0xd0 | x0 | x20 | x22 | x26 | x8
  let mut v21: *mut i64; // stack - 0x138 | stack - 0x160 | stack - 0xe0 | x19 | x8 | x9
  let mut v22: *mut [u8; 16]; // stack - 0x140 | stack - 0x170 | stack - 0xe8 | x0 | x13 | x22 | x23 | x25 | x8
  let mut v23: *mut i64; // stack - 0x148 | stack - 0xb0 | stack - 0xf0 | x1 | x21 | x22 | x24 | x27 | x8
  let mut v24: *mut i64; // stack - 0x120 | stack - 0x138 | x11 | x12 | x8
  let mut v25: *mut [u8; 16]; // stack - 0x140 | x0 | x12 | x22 | x8
  let mut v26: *mut i64; // stack - 0x148 | stack - 0xb0 | stack - 0xf0 | x1 | x10 | x21 | x8
  let mut v27: i64; // d0 | tmp_ldxn | x10 | x11 | x12 | x13 | x20 | x8 | x9
  let mut v28: i64; // q0 | tmp_ldxn | x12 | x8 | x9
  let mut v29: *mut [u8; 16]; // stack - 0x140 | stack - 0xa8 | stack - 0xe8 | x0 | x19 | x22 | x23 | x25
  let mut v30: *mut u64; // x0 | x23 | x26
  let mut v31: *mut [u8; 16]; // stack - 0xc0 | stack - 0xd0 | x0 | x20 | x22 | x26
  let mut v32: *mut u32; // x0 | x24
  let mut v33: *mut u32; // x0 | x25
  let mut v34: *mut [u8; 16]; // stack - 0x130 | x0 | x27
  let mut v35: *mut u64; // tmp_stxn | x0
  let mut v36: *mut i64; // stack - 0x130 | stack - 0x160 | stack - 0xe0 | stack - 0xf0 | x0 | x22 | x24 | x27 | x8 | x9
  let mut v37: *mut i64; // stack - 0x118 | stack - 0x120 | stack - 0xe0 | x19 | x20 | x9
  let mut v38: i64; // x12 | x9
  let mut v39: *mut i64; // stack - 0x128 | stack - 0xd8 | x11 | x28
  let mut v40: *mut i64; // d0 | stack - 0x120 | stack - 0x138 | stack - 0x160 | x12 | x8
  let mut v41: u8; // wzr
  let mut v42: [u8; 16]; // d0 | q0 | q1 | stack - 0x130 | stack - 0x170
  let mut v43: [u8; 16]; // d0 | q0
  let mut v44: [u8; 16]; // d0 | q0
  let mut v45: [u8; 16]; // d0 | q0
  let mut v46: [u8; 16]; // d0 | q0
  let mut v47: i64; // d1 | q1 | x10
  let mut v48: i64; // d2 | q1
  let mut v49: i64; // q2
  let mut v50: i64; // d3
  let mut v51: i64; // q3
  let mut v52: i64; // d0 | stack - 0x170
  let mut v53: i64; // q0 | stack - 0x168
  let mut v54: u64; // q0 | stack - 0x158
  let mut v55: *mut i64; // d0 | stack - 0x120 | stack - 0x138 | stack - 0x160 | stack - 0x80 | x12 | x20 | x8
  let mut v56: u16; // stack - 0x118 | stack - 0x98 | stack - 0xa0 | w8
  let mut v57: u8; // stack - 0x116 | stack - 0x96 | stack - 0x9e | w8
  let mut v58: [u8; 5]; // stack - 0x115
  let mut v59: u64; // stack - 0x110
  let mut v60: u32; // stack - 0x108 | w10
  let mut v61: u16; // stack - 0x118 | stack - 0x98 | stack - 0xa0 | w8
  let mut v62: u8; // stack - 0x116 | stack - 0x96 | stack - 0x9e | w8
  let mut v63: u16; // stack - 0x118 | stack - 0x98 | stack - 0xa0 | w8
  let mut v64: u8; // stack - 0x116 | stack - 0x96 | stack - 0x9e | w8
  let mut v65: *mut i64; // stack - 0x120 | stack - 0x80 | x8
  
  v26 = a2;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut [u8; 16];
  if v29 != core::ptr::null_mut__ { // branch-flip
    v42._8_8_ = 1;
    v42._0_8_ = 1;
    *v29 = v42._0_16_;
    v25 = v29;
    v7 = *(&mut a1[9] as *mut u32);
    v36 = a1[4] as *mut i64;
    v27 = *v36;
    *v36 = v27 + 1;
    if (v27 < 0 || ((v37 = a1[7] as *mut i64, v37 != core::ptr::null_mut__ && (v27 = *v37, *v37 = v27 + 1, v27 < 0)))) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    v39 = a1[5] as *mut i64;
    v27 = *v39;
    *v39 = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v40 = a1[6] as *mut i64;
    v27 = *v40;
    *v40 = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v58 = ((v37 as u64) >> 0x18) as [u8; 5];
    v57 = ((v37 as u64) >> 0x10) as u8;
    v56 = SUB82(v37,0);
    v59 = 0xffffffffffffffff;
    v12._8_8_ = v39 as u64;
    v12._0_8_ = v36 as u64;
    v27 = *v40;
    *v40 = v27 + 1;
    v55 = v40;
    v60 = v7;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v24 = v40;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client7process13ProcessHandleEBF_(v12);
    if a2 != core::ptr::null_mut__ {
      v27 = a2[5];
      loop {
        if v27 == 0x3fffffffffffffff {
          /* kuna: unstructured goto to label_1035d99a0 */ panic!("kuna: unstructured goto to label_1035d99a0");
        }
        v47 = v27 + 1;
        v28 = a2[5];
        v4 = v28 != v27;
        v27 = v28;
        if !(v4) {
          break;
        }
      }
      a2[5] = v47;
      v27 = *a2;
      *a2 = v27 + 1;
      if v27 < 0 {
        (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
        return;
      }
      v29 = v25;
    }
    v27 = *(*v29 as *mut i64);
    *(*v29 as *mut i64) = v27 + 1;
    if (v27 < 0 || (v27 = *v24, *v24 = v27 + 1, v27 < 0)) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v21 = v24;
    v23 = a2;
    v22 = v29;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
    if v30 == core::ptr::null_mut__ {
// label_1035d99d0:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
// label_1035d99dc:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
      /* kuna: unstructured goto to label_1035d99e8 */ panic!("kuna: unstructured goto to label_1035d99e8");
    }
    *v30 = 0;
    v30[2] = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut i64;
    if v36 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d99dc */ panic!("kuna: unstructured goto to label_1035d99dc");
    }
    *v36 = 1;
    v36[1] = 1;
    v36[2] = v30 as i64;
    v36[3] = v30 as i64;
    *(&mut v36[4] as *mut [u8; 16]) = dat_10774e610;
    v36[6] = 0;
    v36[8] = 0;
    v27 = *v36;
    *v36 = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v17 = v36;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut [u8; 16];
    if v29 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d99d0 */ panic!("kuna: unstructured goto to label_1035d99d0");
    }
    v43._8_8_ = 1;
    v43._0_8_ = 1;
    *v29 = v43._0_16_;
    *(v29[1] as *mut *mut i64) = v36;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4d0,8) as *mut [u8; 16];
    if v31 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d99f4 */ panic!("kuna: unstructured goto to label_1035d99f4");
    }
    v36 = v21;
    v44._8_8_ = 1;
    v44._0_8_ = 1;
    *v31 = v44._0_16_;
    *(v31[1] as *mut u64) = 0;
    *(&mut v31[1][8] as *mut u64) = 0;
    *(v31[2] as *mut u64) = 8;
    *(&mut v31[2][8] as *mut u64) = 0;
    *(v31[3] as *mut u64) = 0;
    *(&mut v31[3][8] as *mut u64) = 0;
    *(&mut v31[4][8] as *mut u64) = 0;
    *(v31[5] as *mut u64) = 0;
    *(&mut v31[5][8] as *mut u64) = 0xffffffffffffffff;
    *(v31[0x4b] as *mut u64) = 0;
    *(v31[0x4c] as *mut u64) = 0;
    *(&mut v31[0x4c][8] as *mut u16) = 0;
    v20 = v31;
    if a2 != core::ptr::null_mut__ {
      v27 = a2[5];
      loop {
        if v27 == 0x3fffffffffffffff {
          /* kuna: unstructured goto to label_1035d99a0 */ panic!("kuna: unstructured goto to label_1035d99a0");
        }
        v47 = v27 + 1;
        v28 = a2[5];
        v4 = v28 != v27;
        v27 = v28;
        if !(v4) {
          break;
        }
      }
      a2[5] = v47;
      v27 = *a2;
      *a2 = v27 + 1;
      if v27 < 0 {
        (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
        return;
      }
    }
    v27 = *(*v31 as *mut i64);
    *(*v31 as *mut i64) = v27 + 1;
    if (v27 < 0 || (v27 = *v21, *v21 = v27 + 1, v27 < 0)) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v15 = v29;
    v19 = v21;
    v18 = v31;
    v16 = a2;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v29 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut [u8; 16];
    if v29 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d99dc */ panic!("kuna: unstructured goto to label_1035d99dc");
    }
    v45._8_8_ = 1;
    v45._0_8_ = 1;
    *v29 = v45._0_16_;
    *(v29[1] as *mut u64) = 0;
    v29[2][0] = 0;
    *(&mut v29[2][8] as *mut u64) = 0;
    v29[3][8] = 0;
    *(v29[4] as *mut u16) = 0;
    v29[4][2] = 0;
    v27 = *(*v29 as *mut i64);
    *(*v29 as *mut i64) = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v14 = v29;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(5,1) as *mut u32;
    if v32 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,5);
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *(&mut v32[1] as *mut u8) = 0x61;
    *v32 = 0x746c6564;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(6,1) as *mut u32;
    if v33 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,6);
    }
    *(&mut v33[1] as *mut u16) = 0x302e;
    *v33 = 0x37312e30;
    __RNvXs0_NtCskU1X9BMGGpk_28agent_client_protocol_schema10serde_utilReINtB5_10IntoOptionNtNtCshxvaOLs88l5_5alloc6string6StringE11into_option(v12,_DeltaLocalNode::with_ensures_it_is_set_,5);
    v11 = v22;
    v37 = v55;
    v6 = v12._0_8_;
    v10 = v12._8_8_;
    v27 = *(*v22 as *mut i64);
    *(*v22 as *mut i64) = v27 + 1;
    if ((v27 < 0 || (v27 = *v36, *v36 = v27 + 1, v27 < 0)) || (v27 = *(*v31 as *mut i64), *(*v31 as *mut i64) = v27 + 1, v27 < 0)) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    if a2 != core::ptr::null_mut__ {
      v27 = a2[5];
      loop {
        if v27 == 0x3fffffffffffffff {
          /* kuna: unstructured goto to label_1035d99a0 */ panic!("kuna: unstructured goto to label_1035d99a0");
        }
        v47 = v27 + 1;
        v28 = a2[5];
        v4 = v28 != v27;
        v27 = v28;
        if !(v4) {
          break;
        }
      }
      a2[5] = v47;
      v27 = *a2;
      *a2 = v27 + 1;
      if v27 < 0 {
        (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
        return;
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut [u8; 16];
    if v34 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d9a00 */ panic!("kuna: unstructured goto to label_1035d9a00");
    }
    v46._8_8_ = 1;
    v46._0_8_ = 1;
    *v34 = v46._0_16_;
    v34[1][0] = 0;
    *(&mut v34[1][8] as *mut u64) = 0xffffffffffffffff;
    v34[4][8] = 0;
    v12._0_8_ = v34 as u64;
    v27 = *(*v34 as *mut i64);
    *(*v34 as *mut i64) = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2c0,8) as *mut u64;
    if v30 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d9a0c */ panic!("kuna: unstructured goto to label_1035d9a0c");
    }
    *v30 = 5;
    v30[1] = v32 as u64;
    *(&mut v30[2] as *mut [u8; 16]) = dat_106fed540;
    v30[4] = v33 as u64;
    v30[5] = 6;
    v30[6] = v6;
    v30[7] = v10;
    v30[8] = v37 as u64;
    v30[9] = 0xffffffffffffffff;
    v30[0x12] = 0xffffffffffffffff;
    v30[0x1b] = 0xfffffffffffffffe;
    v30[0x2d] = 0xfffffffffffffffe;
    v30[0x48] = 0xffffffffffffffff;
    *(&mut v30[0x51] as *mut u16) = 2;
    v30[0x52] = v34 as u64;
    v30[0x53] = v31 as u64;
    v30[0x54] = v36 as u64;
    v30[0x55] = v29 as u64;
    v30[0x56] = v11 as u64;
    v30[0x57] = a2 as u64;
    v27 = *(v15[1] as *mut i64);
    if v27 == 0 {
// label_1035d9634:
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNCINvMNtCslNuI3ivjBNK_10acp_client10connectionINtBH_10ConnectionNtNtBJ_17agent_connections14ForegroundWorkE12send_requestNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v25agent17InitializeRequestNCINvBG_6clientNcNtB1D_10Connection0E0E0EBJ_(v30);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30,0x2c0,8);
      v27 = *(*v34 as *mut i64);
      *(*v34 as *mut i64) = v27 + -1;
      LORelease();
      if v27 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client20request_cancellation5StateEE9drop_slowB2c_(v12);
      }
      v29 = v14;
      v14[4][2] = 1;
      LOAcquire();
      v5 = v14[2][0];
      v14[2][0] = 1;
      LORelease();
      if v5 == b'\0' {
        v27 = *(v14[1] as *mut i64);
        v6 = *(&mut v14[1][8] as *mut u64);
        *(v14[1] as *mut u64) = 0;
        v14[2][0] = v41;
        if v27 != 0 {
          (**((v27 + 0x18) as *mut *mut *const ()))(v6);
        }
      }
      LOAcquire();
      v5 = v29[3][8];
      v29[3][8] = 0x1;
      LORelease();
      if v5 == b'\0' {
        v27 = *(&mut v29[2][8] as *mut i64);
        v6 = *(v29[3] as *mut u64);
        *(&mut v29[2][8] as *mut u64) = 0;
        v29[3][8] = v41;
        if v27 != 0 {
          (**((v27 + 8) as *mut *mut *const ()))(v6);
        }
      }
      v27 = *(*v14 as *mut i64);
      *(*v14 as *mut i64) = v27 + -1;
      LORelease();
      if v27 != 1 { // branch-flip
        v27 = *(*v15 as *mut i64);
        *(*v15 as *mut i64) = v27 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InneruEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v14);
        v27 = *(*v15 as *mut i64);
        *(*v15 as *mut i64) = v27 + -1;
        LORelease();
      }
      if v27 != 1 { // branch-flip
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc15UnboundedSenderINtNtB7_5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRL0_INtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc14V2ConnectionToNtNtNtB2R_4role3acp5AgentEEEp6OutputINtNtB24_6result6ResultuNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v15error5ErrorENtNtB24_6marker4SendEL_EEE9drop_slowCslNuI3ivjBNK_10acp_client(&mut v15);
      }
      if v16 != core::ptr::null_mut__ {
        LOAcquire();
        v27 = v16[5];
        v16[5] = v27 + -1;
        LORelease();
        if v27 == 1 {
          v2 = &mut v16[4] as *mut u64;
          if (*v2 as i64) <= -1 {
            LOAcquire();
            *v2 = *v2 & 0x7fffffffffffffff;
            LORelease();
          }
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&mut v16[6]);
        }
        v27 = *v16;
        *v16 = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1G_17agent_connections14ForegroundWorkEEE9drop_slowB1G_(&mut v16);
        }
      }
      v27 = *(*v18 as *mut i64);
      *(*v18 as *mut i64) = v27 + -1;
      LORelease();
      if v27 != 1 { // branch-flip
        v27 = *v19;
        *v19 = v27 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCslNuI3ivjBNK_10acp_client7session8SessionsNtNtB2d_17agent_connections14ForegroundWorkEEE9drop_slowB2d_(&mut v18);
        v27 = *v19;
        *v19 = v27 + -1;
        LORelease();
      }
      if v27 != 1 { // branch-flip
        v27 = *(v20 as *mut i64);
        *(v20 as *mut i64) = v27 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client14connection_log8LogStateEE9drop_slowB2c_(&mut v19);
        v27 = *(*v20 as *mut i64);
        *(*v20 as *mut i64) = v27 + -1;
        LORelease();
      }
      if v27 != 1 { // branch-flip
        __RNvXsE_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_17UnboundedReceiverINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRL0_INtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc14V2ConnectionToNtNtNtB2C_4role3acp5AgentEEEp6OutputINtNtB1P_6result6ResultuNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v15error5ErrorENtNtB1P_6marker4SendEL_EENtNtB1N_4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v17);
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCslNuI3ivjBNK_10acp_client7session8SessionsNtNtB2d_17agent_connections14ForegroundWorkEEE9drop_slowB2d_(&mut v20);
        __RNvXsE_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_17UnboundedReceiverINtNtCshxvaOLs88l5_5alloc5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRL0_INtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc14V2ConnectionToNtNtNtB2C_4role3acp5AgentEEEp6OutputINtNtB1P_6result6ResultuNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v15error5ErrorENtNtB1P_6marker4SendEL_EENtNtB1N_4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v17);
      }
      if v17 != core::ptr::null_mut__ {
        v27 = *v17;
        *v17 = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerINtNtB7_5boxed3BoxDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTRL0_INtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc14V2ConnectionToNtNtNtB2Q_4role3acp5AgentEEEp6OutputINtNtB23_6result6ResultuNtNtNtCskU1X9BMGGpk_28agent_client_protocol_schema2v15error5ErrorENtNtB23_6marker4SendEL_EEE9drop_slowCslNuI3ivjBNK_10acp_client(&mut v17);
        }
      }
      v27 = *v21;
      *v21 = v27 + -1;
      LORelease();
      if v27 != 1 { // branch-flip
        v27 = *(*v22 as *mut i64);
        *(*v22 as *mut i64) = v27 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client14connection_log8LogStateEE9drop_slowB2c_(&mut v21);
        v27 = *(*v22 as *mut i64);
        *(*v22 as *mut i64) = v27 + -1;
        LORelease();
      }
      if v27 != 1 { // branch-flip
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNcNtNtNtCslNuI3ivjBNK_10acp_client17agent_connections14ForegroundWork10Connection0E9drop_slowBO_(&mut v22);
      }
      if v23 != core::ptr::null_mut__ {
        LOAcquire();
        v27 = v23[5];
        v23[5] = v27 + -1;
        LORelease();
        if v27 == 1 {
          v2 = &mut v23[4] as *mut u64;
          if (*v2 as i64) <= -1 {
            LOAcquire();
            *v2 = *v2 & 0x7fffffffffffffff;
            LORelease();
          }
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&mut v23[6]);
        }
        v27 = *v23;
        *v23 = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1G_17agent_connections14ForegroundWorkEEE9drop_slowB1G_(&mut v23);
        }
      }
      *a0 = 0;
      a0[1] = -0x7ffffffffffffff6;
      v27 = *v24;
      *v24 = v27 + -1;
      LORelease();
      if v27 != 1 { // branch-flip
        v27 = *(*v25 as *mut i64);
        *(*v25 as *mut i64) = v27 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client14connection_log8LogStateEE9drop_slowB2c_(&mut v24);
        v27 = *(*v25 as *mut i64);
        *(*v25 as *mut i64) = v27 + -1;
        LORelease();
      }
      if v27 != 1 { // branch-flip
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNcNtNtNtCslNuI3ivjBNK_10acp_client17agent_connections14ForegroundWork10Connection0E9drop_slowBO_(&mut v25);
      }
      if v26 != core::ptr::null_mut__ {
        LOAcquire();
        v27 = v26[5];
        v26[5] = v27 + -1;
        LORelease();
        if v27 == 1 {
          v2 = &mut v26[4] as *mut u64;
          if (*v2 as i64) <= -1 {
            LOAcquire();
            *v2 = *v2 & 0x7fffffffffffffff;
            LORelease();
          }
          __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&mut v26[6]);
        }
        v27 = *v26;
        *v26 = v27 + -1;
        LORelease();
        if v27 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerINtNtCslNuI3ivjBNK_10acp_client14dispatch_queue4ItemNtNtB1G_17agent_connections14ForegroundWorkEEE9drop_slowB1G_(&mut v26);
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client7process12AgentProcessEBF_(a1);
      return;
    }
    v38 = *((v27 + 0x20) as *mut u64);
    loop {
      if 0 <= v38 {
        v34 = v12._0_8_ as *mut [u8; 16];
        /* kuna: unstructured goto to label_1035d9634 */ panic!("kuna: unstructured goto to label_1035d9634");
      }
      if (v38 ^ 0xffffffffffffffff) & 0x7fffffffffffffff == 0 {
        /* kuna: unstructured goto to label_1035d99b8 */ panic!("kuna: unstructured goto to label_1035d99b8");
      }
      v1 = v38 + 1;
      v3 = *((v27 + 0x20) as *mut u64);
      v4 = v3 != v38;
      v38 = v3;
      if !(v4) {
        break;
      }
    }
    *((v27 + 0x20) as *mut u64) = v1 | 0x8000000000000000;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
    if v35 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1035d99d0 */ panic!("kuna: unstructured goto to label_1035d99d0");
    }
    *v35 = v30 as u64;
    v35[1] = 0x1096ef530;
    v35[2] = 0;
    LOAcquire();
    v28 = *((v27 + 0x10) as *mut i64);
    *((v27 + 0x10) as *mut i64) = v35 as i64;
    LORelease();
    *((v28 + 0x10) as *mut *mut u64) = v35;
    __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v27 + 0x30);
    v13._0_8_ = v12._0_8_;
    v27 = *(v12._0_8_ as *mut i64);
    *(v12._0_8_ as *mut i64) = v27 + -1;
    LORelease();
    if v27 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client20request_cancellation5StateEE9drop_slowB2c_(v13);
    }
    __RNvMs_NtNtCsyfgCmyKzsM_21agent_client_protocol4role3acpNtB4_6Client2v2(v12);
    v11 = v14;
    v31 = v20;
    v39 = v17;
    v37 = v21;
    v29 = v22;
    v36 = v23;
    if v23 != core::ptr::null_mut__ {
      v27 = v23[5];
      loop {
        if v27 == 0x3fffffffffffffff {
          /* kuna: unstructured goto to label_1035d99a0 */ panic!("kuna: unstructured goto to label_1035d99a0");
        }
        v47 = v27 + 1;
        v28 = v23[5];
        v4 = v28 != v27;
        v27 = v28;
        if !(v4) {
          break;
        }
      }
      v23[5] = v47;
      v27 = *v23;
      *v23 = v27 + 1;
      if v27 < 0 {
        (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
        return;
      }
    }
    v27 = *(*v22 as *mut i64);
    *(*v22 as *mut i64) = v27 + 1;
    if (v27 < 0 || (v27 = *(*v20 as *mut i64), *(*v20 as *mut i64) = v27 + 1, v27 < 0)) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v63 = v56;
    v64 = v57;
    v13._0_16_ = v12._0_16_;
    v65 = v55;
    if v23 != core::ptr::null_mut__ {
      v27 = v23[5];
      loop {
        if v27 == 0x3fffffffffffffff {
          /* kuna: unstructured goto to label_1035d99a0 */ panic!("kuna: unstructured goto to label_1035d99a0");
        }
        v47 = v27 + 1;
        v28 = v23[5];
        v4 = v28 != v27;
        v27 = v28;
        if !(v4) {
          break;
        }
      }
      v23[5] = v47;
      v27 = *v23;
      *v23 = v27 + 1;
      if v27 < 0 {
        (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
        return;
      }
    }
    v27 = *(*v22 as *mut i64);
    *(*v22 as *mut i64) = v27 + 1;
    if (v27 < 0 || (v27 = *(*v20 as *mut i64), *(*v20 as *mut i64) = v27 + 1, v27 < 0)) {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    v61 = v56;
    v62 = v57;
    v27 = *v21;
    *v21 = v27 + 1;
    if v27 < 0 {
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
    __RNvMs1q_NtCsyfgCmyKzsM_21agent_client_protocol7jsonrpcNtB6_7Channel6duplex(v12);
    v40 = v55;
    v42._0_16_ = v12._0_16_;
    v8._8_2_ = v56;
    v8._0_8_ = v55 as u64;
    v8[10] = v57;
    v8._11_5_ = v58;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x7d8,8) as *mut u64;
    if v30 != core::ptr::null_mut__ {
      *v30 = v13._0_8_;
      v30[1] = v13._8_8_;
      v30[2] = v65 as u64;
      v30[3] = v31 as u64;
      v30[4] = v29 as u64;
      v30[5] = v36 as u64;
      v30[6] = v31 as u64;
      v30[7] = v29 as u64;
      v30[8] = v36 as u64;
      v30[9] = v11 as u64;
      v30[10] = v39 as u64;
      v30[0xb] = 0x1096ef550;
      v30[0xc] = v31 as u64;
      v30[0xd] = v37 as u64;
      v30[0xe] = v29 as u64;
      v30[0xf] = v36 as u64;
      *(&mut v30[0x10] as *mut u16) = v63;
      *((v30 as i64 + 0x82) as *mut u8) = v64;
      v54 = SUB168(v8._0_16_,8);
      v30[0x11] = v40 as u64;
      v30[0x12] = v54;
      *(&mut v30[0xfa] as *mut u8) = 0;
      v9._8_8_ = v16 as u64;
      v9._0_8_ = v19 as u64;
      v27 = *(*v18 as *mut i64);
      *(*v18 as *mut i64) = v27 + 1;
      if 0 <= v27 {
        v27 = a1[4];
        v28 = a1[5];
        v47 = a1[7];
        v48 = a1[8];
        v49 = a1[9];
        v50 = a1[10];
        v51 = a1[0xb];
        a0[0x12] = a1[6];
        a0[0x13] = v47;
        a0[0x14] = v48;
        a0[0x15] = v49;
        a0[0x16] = v50;
        a0[0x17] = v51;
        v47 = *a1;
        v48 = a1[1];
        v49 = a1[3];
        a0[0xe] = a1[2];
        a0[0xf] = v49;
        a0[0x10] = v27;
        a0[0x11] = v28;
        a0[2] = v19 as i64;
        a0[3] = v16 as i64;
        a0[7] = v30 as i64;
        a0[8] = 0x1096f3eb0;
        *a0 = v15 as i64;
        a0[1] = v18 as i64;
        a0[4] = 0;
        a0[9] = v37 as i64;
        v52 = SUB168(v42._0_16_,0);
        v53 = SUB168(v42._0_16_,8);
        a0[10] = v52;
        a0[0xb] = v53;
        a0[0xc] = v47;
        a0[0xd] = v48;
        a0[0x18] = v18 as i64;
        a0[0x19] = v24 as i64;
        a0[0x1a] = v25 as i64;
        a0[0x1b] = v26 as i64;
        *(&mut a0[0x5a] as *mut u8) = 0;
        return;
      }
      (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
      return;
    }
  }
  else {
// label_1035d99e8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1035d99f4:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4d0);
// label_1035d9a00:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
// label_1035d9a0c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x7d8);
  (*(SoftwareBreakpoint(1,0x1035d9a28) as *mut *const ()))();
  return;
// label_1035d99a0:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_cannot_clone__Sender_____too_many_outstanding_sendersdescription___is_deprecated__use_Display_,0x35,0x1096efb58);
// label_1035d99b8:
  __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_buffer_space_exhausted__sending_this_messages_would_overflow_the_stateEventListener_was_not_inserted_into_the_linked_list__make_sure_you_re_not_polling_EventListener_listener__after_it_has_finishedConnection_finishedprompt_content_,0x46,0x1096ef8a0);
  /* kuna: unstructured goto to label_1035d99d0 */ panic!("kuna: unstructured goto to label_1035d99d0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1035e7cac; symbol: __RNvNtCslNuI3ivjBNK_10acp_client10connection18completion_details
// Demangled: acp_client::connection::completion_details
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client10connection18completion_details(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x58
  let mut v2: *mut u64; // stack - 0x40 | x8
  let mut v3: u8; // stack - 0x21
  let mut v4: *mut u8; // x0
  let mut v5: u64; // q0 | stack - 0x50
  let mut v6: u64; // stack - 0x48 | x8
  let mut v7: u64; // stack - 0x38
  let mut v8: u64; // stack - 0x30
  
  if *a1 != -1 { // branch-flip
    v1 = 0;
    v5 = 1;
    v8 = 0x60000020;
    v2 = &mut v1;
    v6 = 0;
    v7 = 0x1096ef9a8;
    if __RNvXs4_NtCslNuI3ivjBNK_10acp_client10connectionNtB5_15ConnectionErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a1,&mut v2) == 0 {
      *a0 = v1;
      a0[1] = v5;
      a0[2] = v6;
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorcannot_poll_Select_twicecannot_clone__Sender_____too_many_outstanding_sendersdescription___is_deprecated__use_Display_,0x37,&mut v3,0x1096ef808,0x1096ef9d8);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1) as *mut u8;
    if v4 != core::ptr::null_mut__ {
      v4[0xf] = b's';
      v4[0x10] = b'h';
      v4[0x11] = b'e';
      v4[0x12] = b'd';
      *(v4 as *mut u64) = s_107eb31d7._383_8_;
      *(&mut v4[8] as *mut u64) = s_107eb31d7._391_8_;
      *a0 = 0x13;
      a0[1] = v4 as u64;
      a0[2] = 0x13;
      return;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1036040e8; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client3npmNtB5_8NpmChild8shutdown
// Demangled: <acp_client::npm::NpmChild>::shutdown
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client3npmNtB5_8NpmChild8shutdown(mut a0: *mut [u8; 16]) -> *mut [u8; 16]
{
  let mut v1: *mut *const (); // pc
  let mut v2: [u8; 16]; // stack - 0x310
  let mut v3: [u8; 16]; // q1 | stack - 0x300 | stack - 0x360
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: *mut [u8; 16]; // x0 | x20
  let mut v6: u64; // stack - 0x2c0 | stack - 0x320 | x8
  let mut v7: i64; // stack - 0x2b8 | x21
  let mut v8: *mut i64; // stack - 0x280 | x22
  let mut v9: u64; // stack - 0x278 | x23
  let mut v10: u64; // d0 | stack - 0x2e0 | stack - 0x340
  let mut v11: [u8; 16]; // d0 | q0
  let mut v12: [u8; 16]; // q0 | stack - 0x2f0 | stack - 0x350
  let mut v13: u64; // q0 | stack - 0x2d8 | stack - 0x338
  let mut v14: u64; // d1 | stack - 0x2d0 | stack - 0x330
  let mut v15: [u8; 16]; // q1 | stack - 0x300 | stack - 0x360
  let mut v16: u64; // q1 | stack - 0x2c8 | stack - 0x328
  let mut v17: [u8; 16]; // q0 | stack - 0x2f0 | stack - 0x350
  let mut v18: u64; // d0 | stack - 0x2e0 | stack - 0x340
  let mut v19: u64; // q0 | stack - 0x2d8 | stack - 0x338
  let mut v20: u64; // d1 | stack - 0x2d0 | stack - 0x330
  let mut v21: u64; // q1 | stack - 0x2c8 | stack - 0x328
  let mut v22: u64; // stack - 0x2c0 | stack - 0x320 | x8
  let mut v23: i64; // stack - 0x2b8 | x21
  let mut v24: u64; // d0 | stack - 0x2b0
  let mut v25: u64; // q0 | stack - 0x2a8
  let mut v26: u64; // d1 | stack - 0x2a0
  let mut v27: u64; // q1 | stack - 0x298
  let mut v28: u64; // d0 | stack - 0x290
  let mut v29: u64; // q0 | stack - 0x288
  let mut v30: *mut i64; // stack - 0x280 | x22
  let mut v31: u64; // stack - 0x278 | x23
  let mut v32: *mut [u8; 16]; // stack - 0x270 | x0 | x20
  let mut v33: u8; // stack - 0x48
  
  v7 = *(&mut a0[5][8] as *mut i64);
  *(&mut a0[5][8] as *mut u64) = 0;
  if v7 != 0 { // branch-flip
    v10 = *(a0[2] as *mut u64);
    v13 = *(&mut a0[2][8] as *mut u64);
    v14 = *(a0[3] as *mut u64);
    v16 = *(&mut a0[3][8] as *mut u64);
    v6 = *(a0[4] as *mut u64);
    v15 = *a0;
    v12 = a0[1];
    *(*a0 as *mut u64) = 0xfffffffffffffffe;
    v8 = *(&mut a0[4][8] as *mut *mut i64);
    v4 = *v8;
    *v8 = v4 + 1;
    if v4 < 0 {
      v1 = SoftwareBreakpoint(1,0x103604230) as *mut *const (); // jump-as-call, return-dupe
      return (*v1)() as *mut [u8; 16];
    }
    v9 = *(a0[5] as *mut u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut [u8; 16];
    if v5 != core::ptr::null_mut__ {
      v11._8_8_ = 1;
      v11._0_8_ = 1;
      *v5 = v11._0_16_;
      v5[1][0] = 0xfd;
      v5[8][8] = 0;
      *(v5[9] as *mut u64) = 0;
      v5[10][0] = 0;
      *(&mut v5[10][8] as *mut u64) = 0;
      v5[0xb][8] = 0;
      v5[0xc][0] = 0;
      v4 = *(*v5 as *mut i64);
      *(*v5 as *mut i64) = v4 + 1;
      if 0 <= v4 {
        v24 = *(a0[6] as *mut u64);
        v25 = *(&mut a0[6][8] as *mut u64);
        v26 = *(a0[7] as *mut u64);
        v27 = *(&mut a0[7][8] as *mut u64);
        v28 = *(a0[8] as *mut u64);
        v29 = *(&mut a0[8][8] as *mut u64);
        v32 = v5;
        v33 = 0;
        v3._0_16_ = v15;
        v17._0_16_ = v12;
        v18 = v10;
        v19 = v13;
        v20 = v14;
        v21 = v16;
        v22 = v6;
        v23 = v7;
        v30 = v8;
        v31 = v9;
        __RINvMs_NtCshe69um9x0vu_9scheduler8executorNtB5_18BackgroundExecutor19spawn_with_priorityNCNvMs0_NtCslNuI3ivjBNK_10acp_client3npmNtB1w_8NpmChild8shutdown0EB1y_(v2,&mut a0[4][8],2,v3,0x1096f06d8);
        __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCslNuI3ivjBNK_10acp_client(v2);
        return v5;
      }
      v1 = SoftwareBreakpoint(1,0x103604230) as *mut *const ();
      return (*v1)() as *mut [u8; 16];
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107eb40e0,0x17,0x1096f06c0);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
  v1 = SoftwareBreakpoint(1,0x103604230) as *mut *const ();
  return (*v1)() as *mut [u8; 16];
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103608fd4; symbol: __RNvNtCslNuI3ivjBNK_10acp_client3npm11resolve_bin
// Demangled: acp_client::npm::resolve_bin
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client3npm11resolve_bin(mut a0: *mut u8, mut a1: *mut (), mut a2: *mut u8, mut a3: *mut i64) // return-dupe x3
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut u16; // tmp
  let mut v3: *mut u8; // stack - 0x108 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x1 | x2 | x20 | x21 | x8
  let mut v4: i64; // x28 | x8
  let mut v5: [u8; 16]; // q0 | ram 0x107eb4117 | ram 0x107eb4125 | x1:x0
  let mut v6: i64; // stack - 0xf8 | x20
  let mut v7: *mut i64; // d0 | stack - 0xa0 | w8 | x22 | x26
  let mut v8: i64; // stack - 0x110 | x20
  let mut v9: i32; // w0
  let mut v10: *mut (); // stack - 0x100 | x0 | x22 | x8 | x9
  let mut v11: *mut u64; // x0
  let mut v12: *mut (); // stack - 0x100 | x1 | x22 | x8 | x9
  let mut v13: *mut i64; // stack - 0xa0 | x10 | x22 | x25 | x26 | x8
  let mut v14: *mut u8; // x8
  let mut v15: *mut u8; // stack - 0x108 | x21 | x8
  let mut v16: u16; // w9
  let mut v17: i64; // stack - 0x110 | stack - 0x90 | stack - 0xf8 | x19 | x20
  let mut v18: *mut i64; // stack - 0xa0 | x22 | x25 | x26 | x8
  let mut v19: u64; // stack - 0x98 | x23 | x9
  let mut v20: *mut i64; // stack - 0xa0 | x10 | x21 | x22 | x25 | x26 | x8
  let mut v21: *mut i64; // x25 | x8
  let mut v22: *mut i64; // stack - 0xa0 | x10 | x22 | x26 | x8
  let mut v23: u64; // stack - 0x120 | stack - 0x98 | x2 | x23 | x27 | x9
  let mut v24: u64; // stack - 0x118 | stack - 0x98 | x23 | x9
  let mut v25: *mut u8; // d0 | stack - 0x108 | stack - 0xb0 | stack - 0xf0 | x21 | x8
  let mut v26: *mut (); // q0 | stack - 0x100 | stack - 0xa8 | stack - 0xe8 | x22 | x8 | x9
  let mut v27: *mut u8; // d0 | stack - 0xb0 | stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v28: *mut (); // q0 | stack - 0xa8 | stack - 0xe8 | x0 | x19
  let mut v29: *mut u8; // stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v30: u64; // stack - 0xd8
  let mut v31: *mut u8; // stack - 0xd0 | stack - 0xe0 | stack - 0xf0 | x1 | x20
  let mut v32: u64; // stack - 0xc8
  let mut v33: u8; // stack - 0xc0
  let mut v34: u16; // stack - 0xb8
  let mut v35: *mut u8; // d0 | stack - 0xb0 | stack - 0xf0
  let mut v36: *mut (); // q0 | stack - 0xa8 | stack - 0xe8
  let mut v37: u64; // q0 | stack - 0x98 | x23
  let mut v38: i64; // stack - 0x90 | x20 | x8
  
  if *a3 == 0 {
    v25 = SUB168(*(&mut a3[1] as *mut [u8; 16]),8);
    v8 = SUB168(*(&mut a3[1] as *mut [u8; 16]),0);
    v26 = a3[3] as *mut ();
    v17 = v8;
// label_10360914c:
    v10 = v26;
    v3 = v25;
    if v26 != core::ptr::null_mut__ {
      if 0x10 <= v26 { // branch-flip
        if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x5c,v25,v26) == 1 || (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0x3a,v3,v10) == 1)) {
          /* kuna: unstructured goto to label_10360920c */ panic!("kuna: unstructured goto to label_10360920c");
        }
      }
      else {
        v15 = v25;
        v12 = v26;
        loop {
          v14 = &mut v15[1];
          if *v15 == b'\\' {
            /* kuna: unstructured goto to label_10360920c */ panic!("kuna: unstructured goto to label_10360920c");
          }
          v12 = (v12 as i64 + -1) as *mut ();
          v15 = v14;
          if !(v12 != core::ptr::null_mut__) {
            break;
          }
        }
        v15 = v25;
        v12 = v26;
        loop {
          v14 = &mut v15[1];
          if *v15 == b':' {
            /* kuna: unstructured goto to label_10360920c */ panic!("kuna: unstructured goto to label_10360920c");
          }
          v12 = (v12 as i64 + -1) as *mut ();
          v15 = v14;
          if !(v12 != core::ptr::null_mut__) {
            break;
          }
        }
      }
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&mut v6,v3,v10);
      loop {
        __RNvXsi_NtCs82bWklYMk3w_3std4pathNtB5_10ComponentsNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(&mut v7,&mut v6);
        if v7 as u8 == 0xff {
          *(&mut a0[8] as *mut i64) = v17;
          *(&mut a0[0x10] as *mut *mut u8) = v3;
          *(&mut a0[0x18] as *mut *mut ()) = v10;
          *a0 = 0xff;
          return;
        }
        if !(6 <= (v7 as u8) && ((v7 as u8 - 6) as u8) as u64 - 1 & 0xfffffffffffffffd == 0) {
          break;
        }
      }
    }
// label_10360920c:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x36,1) as *mut u64;
    if v11 != core::ptr::null_mut__ {
      *v11 = dat_107eb40f7;
      v11[1] = dat_107eb40ff;
      *(&mut v11[2] as *mut [u8; 16]) = dat_107eb4107;
      v5._14_2_ = dat_107eb4125;
      v5._0_14_ = dat_107eb4117;
      *(&mut v11[4] as *mut [u8; 16]) = v5._0_16_;
      *((v11 as i64 + 0x2e) as *mut u64) = CONCAT62(dat_107eb4127,dat_107eb4125);
      *a0 = 0xd;
      *(&mut a0[8] as *mut u64) = 0x36;
      *(&mut a0[0x10] as *mut *mut u64) = v11;
      *(&mut a0[0x18] as *mut u64) = 0x36;
      if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v17,1);
        return;
      }
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x36); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if *a3 != 2 {
    v7 = a3[1] as *mut i64;
    v37 = a3[2];
    v38 = a3[3];
    v6 = 0;
    v30 = 0;
    v32 = 0x2f0000002f;
    v33 = 1;
    v34 = 1;
    v27 = a2;
    v28 = a1;
    v29 = a2;
    v31 = a2;
    v5._0_16_ = __RNvMsf_NtNtCs8Mbv00yxnRz_4core3str4iterINtB5_13SplitInternalcE9next_backCslNuI3ivjBNK_10acp_client(&mut v6);
    v19 = v37;
    v18 = v7;
    if SUB168(v5._0_16_,0) != core::ptr::null_mut__ {
      a1 = SUB168(v5._0_16_,0);
      a2 = SUB168(v5._0_16_,8);
    }
    if v7 != core::ptr::null_mut__ {
      v24 = v37;
      v22 = v7;
      loop {
        v16 = *((v22 as i64 + 0x21a) as *mut u16);
        v20 = &mut v22[0x1f];
        v17 = v16 as u64 * 0x18;
        v23 = 0xffffffffffffffff;
        v13 = &mut v22[1];
        loop {
          if v17 == 0 {
            v23 = v16 as u64;
            /* kuna: unstructured goto to label_1036090e4 */ panic!("kuna: unstructured goto to label_1036090e4");
          }
          v21 = &mut v13[3];
          v15 = v13[2] as *mut u8;
          v3 = a2;
          if v15 <= a2 {
            v3 = v15;
          }
          v9 = memcmp(a1,v13[1] as *mut (),v3 as u64);
          v4 = a2 as i64 - v15 as i64;
          if v9 != 0 {
            v4 = v9 as i64;
          }
          v1 = 0 < v4;
          if v4 <= -1 {
            v1 = 0xff;
          }
          v20 = &mut v20[3];
          v23 += 1;
          v17 -= 0x18;
          v13 = v21;
          if !(v1 == 0x1) {
            break;
          }
        }
        if v1 == b'\0' {
          break;
        }
// label_1036090e4:
        if v24 == 0 {
          /* kuna: unstructured goto to label_103609270 */ panic!("kuna: unstructured goto to label_103609270");
        }
        v22 = v22[v23 + 0x44] as *mut i64;
        v24 -= 1;
      }
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v20);
      v17 = v6;
      v35 = v27;
      v36 = v28;
      if v6 != -1 {
        v26 = v28;
        v25 = v27;
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v7);
        /* kuna: unstructured goto to label_10360914c */ panic!("kuna: unstructured goto to label_10360914c");
      }
      v18 = v7;
      v19 = v37;
// label_103609270:
      if (v18 != core::ptr::null_mut__ && (v38 != 0)) {
        v22 = v18;
        if v19 != 0 {
          v23 = v19;
          loop {
            v22 = v22[0x44] as *mut i64;
            v23 -= 1;
            if !(v23 != 0) {
              break;
            }
          }
        }
        v20 = v22; // branch-flip
        if *((v22 as i64 + 0x21a) as *mut i16) != 0 {
          v16 = 0;
        }
        else {
          loop {
            v22 = *v20 as *mut i64;
            if v22 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_103609444 */ panic!("kuna: unstructured goto to label_103609444");
            }
            v16 = *(&mut v20[0x43] as *mut u16);
            v20 = v22;
            if !(*((v22 as i64 + 0x21a) as *mut u16) <= v16) {
              break;
            }
          }
        }
        v20 = core::ptr::null_mut__;
        v17 = v38;
        loop {
          if v17 == 0 {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut v22[v16 as u64 * 3 + 0x22]);
            v17 = v8;
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v7);
            if v17 != -1 {
              /* kuna: unstructured goto to label_10360914c */ panic!("kuna: unstructured goto to label_10360914c");
            }
            /* kuna: unstructured goto to label_1036093b0 */ panic!("kuna: unstructured goto to label_1036093b0");
          }
          v13 = v18; // branch-flip
          if v20 != core::ptr::null_mut__ {
            v23 = v19;
            v13 = v20;
            if *((v20 as i64 + 0x21a) as *mut u16) <= v19 {
// label_10360931c:
              loop {
                v20 = *v13 as *mut i64;
                if v20 == core::ptr::null_mut__ {
                  /* kuna: unstructured goto to label_103609444 */ panic!("kuna: unstructured goto to label_103609444");
                }
                v18 = (v18 as i64 + 1) as *mut i64;
                v2 = &mut v13[0x43] as *mut u16;
                v23 = *v2 as u64;
                v13 = v20;
                if !(*((v20 as i64 + 0x21a) as *mut u16) <= *v2) {
                  break;
                }
              }
            }
          }
          else {
            while v19 != 0 {
              v19 -= 1;
              v13 = v13[0x44] as *mut i64;
            }
            v18 = core::ptr::null_mut__;
            v23 = 0;
            v20 = v13;
            if *((v13 as i64 + 0x21a) as *mut i16) == 0 {
              /* kuna: unstructured goto to label_10360931c */ panic!("kuna: unstructured goto to label_10360931c");
            }
          }
          if v18 != core::ptr::null_mut__ { // branch-flip
            v13 = &mut v20[v23 + 0x45];
            loop {
              v21 = *v13 as *mut i64;
              v13 = &mut v21[0x44];
              v18 = (v18 as i64 + -1) as *mut i64;
              if !(v18 != core::ptr::null_mut__) {
                break;
              }
            }
            v19 = 0;
            v18 = &mut v20[v23 * 3];
            v23 = v18[0x24];
            v20 = v21;
            if v23 != v22[v16 as u64 * 3 + 0x24] {
              break;
            }
          }
          else {
            v19 = v23 + 1;
            v18 = &mut v20[v23 * 3];
            v23 = v18[0x24];
            if v23 != v22[v16 as u64 * 3 + 0x24] {
              break;
            }
          }
          v17 -= 1;
          v10 = v18[0x23] as *mut ();
          v12 = v22[v16 as u64 * 3 + 0x23] as *mut ();
          v18 = core::ptr::null_mut__;
          if !(memcmp(v10,v12,v23) == 0) {
            break;
          }
        }
      }
    }
    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v7);
  }
// label_1036093b0:
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x29,1) as *mut u64;
  if v11 != core::ptr::null_mut__ {
    *v11 = dat_107eb404b;
    v11[1] = dat_107eb4053;
    v11[2] = dat_107eb405b;
    v11[3] = CONCAT71(dat_107eb4064,dat_107eb4063);
    *((v11 as i64 + 0x19) as *mut u64) = CONCAT17(dat_107eb406b,dat_107eb4064);
    *((v11 as i64 + 0x21) as *mut u64) = dat_107eb406c;
    *a0 = 0xd;
    *(&mut a0[8] as *mut u64) = 0x29;
    *(&mut a0[0x10] as *mut *mut u64) = v11;
    *(&mut a0[0x18] as *mut u64) = 0x29;
    return;
  }
  /* kuna: unstructured goto to label_103609450 */ panic!("kuna: unstructured goto to label_103609450");
// label_103609444:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096f4a40);
// label_103609450:
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x29);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x36);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103609468; symbol: __RNvNtCslNuI3ivjBNK_10acp_client3npm14output_message
// Demangled: acp_client::npm::output_message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client3npm14output_message(mut a0: *mut u64, mut a1: *mut ()) // return-dupe x2
{
  let mut v1: i64; // stack - 0xb0 | x1
  let mut v2: i64; // stack - 0x88 | x1
  let mut v3: u64; // stack - 0xc0 | x0
  let mut v4: u64; // stack - 0x98 | x0
  let mut v5: i64; // stack - 0xd8 | x20
  let mut v6: *mut u64; // stack - 0x70 | x9
  let mut v7: *mut (); // x0 | x24
  let mut v8: *mut (); // x0 | x23
  let mut v9: i64; // x1 | x22
  let mut v10: u64; // x25
  let mut v11: [u8; 16]; // x1:x0
  let mut v12: u64; // stack - 0xd0 | x21
  let mut v13: u64; // stack - 0xc8
  let mut v14: u64; // stack - 0xb8 | x1
  let mut v15: u64; // stack - 0xa8 | x20
  let mut v16: u64; // stack - 0xa0 | x1
  let mut v17: u64; // stack - 0x90 | x1
  let mut v18: u64; // stack - 0x80 | x21
  let mut v19: u64; // stack - 0x78 | x1
  let mut v20: *mut *const (); // stack - 0x68
  let mut v21: *mut u64; // stack - 0x60 | x9
  let mut v22: *mut *const (); // stack - 0x58
  
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v1,*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64));
  v11 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECslNuI3ivjBNK_10acp_client(v15,v16);
  v14 = SUB168(v11,8);
  v3 = SUB168(v11,0);
  __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v2,*((a1 as i64 + 0x20) as *mut u64),*((a1 as i64 + 0x28) as *mut u64));
  v11 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECslNuI3ivjBNK_10acp_client(v18,v19);
  v17 = SUB168(v11,8);
  v4 = SUB168(v11,0);
  v6 = &mut v3;
  v20 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCslNuI3ivjBNK_10acp_client;
  v21 = &mut v4;
  v22 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCslNuI3ivjBNK_10acp_client;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10935fa45,&mut v6);
  if 1 <= v2 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v2,1);
  }
  if 1 <= v1 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v1,1);
  }
  v11 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECslNuI3ivjBNK_10acp_client(v12,v13);
  v9 = SUB168(v11,8);
  v7 = SUB168(v11,0);
  if 0 <= v9 {
    /* kuna: unstructured goto to label_10360954c */ panic!("kuna: unstructured goto to label_10360954c");
  }
  v10 = 0;
  loop {
    v7 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v9) as *mut ();
// label_10360954c:
    if v9 == 0 {
      break;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v9,1) as *mut ();
    if v8 != core::ptr::null_mut__ {
      memcpy(v8,v7,v9);
      *a0 = v9;
      a0[1] = v8 as u64;
      a0[2] = v9;
      if v5 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v5,1); // return-dupe
      return;
    }
  }
  *a0 = 0;
  a0[1] = 1;
  a0[2] = 0;
  if v5 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v5,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1036095c8; symbol: __RNvNtCslNuI3ivjBNK_10acp_client3npm16filesystem_error
// Demangled: acp_client::npm::filesystem_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client3npm16filesystem_error(mut a0: *mut u8, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  __RNvXs_NtCsbDOmPPY3Dh7_4path8abs_pathNtB4_7AbsPathNtNtCshxvaOLs88l5_5alloc6borrow7ToOwned8to_owned(&mut a0[0x20],a3,a4);
  *(&mut a0[8] as *mut u64) = a1;
  *(&mut a0[0x10] as *mut u64) = a2;
  *(&mut a0[0x18] as *mut u64) = a5;
  *a0 = 0xb;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363ca98; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation12is_cancelled
// Demangled: <acp_client::request_cancellation::QueuedRequestCancellation>::is_cancelled
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation12is_cancelled(mut a0: *mut i64, mut a1: u64) -> u8
{
  let mut v1: *mut u8; // x20
  let mut v2: u8; // w0 | w20
  let mut v3: i64; // x19
  let mut v4: u8; // wzr
  
  v3 = *a0;
  v1 = (v3 + 0x10) as *mut u8;
  if *v1 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
    v2 = *((v3 + 0x48) as *mut u8);
    if *v1 == 0x1 {
      *v1 = v4;
      return v2;
    }
  }
  else {
    *v1 = 0x1;
    v2 = *((v3 + 0x48) as *mut u8);
    if *v1 == 0x1 {
      *v1 = v4;
      return v2;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v3 + 0x10,0);
  return v2;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363cb24; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation6cancel
// Demangled: <acp_client::request_cancellation::QueuedRequestCancellation>::cancel
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation6cancel(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: i64; // x10
  let mut v2: *mut u8; // x0
  let mut v3: *mut u64; // x8
  let mut v4: bool; // tmp
  let mut v5: u8; // stack - 0xd0 | w23
  let mut v6: i64; // d0 | stack - 0xc8 | x24 | x8
  let mut v7: i64; // stack - 0xc8 | stack - 0xf8 | x1 | x24
  let mut v8: *mut i64; // stack - 0xd8 | x20 | x8
  let mut v9: *mut i64; // stack - 0xe0 | x27 | x8
  let mut v10: i64; // stack - 0xc8 | stack - 0xf8 | tmp_ldxn | x12 | x24 | x8 | x9
  let mut v11: i64; // tmp_ldxn | x12 | x9
  let mut v12: u64; // x1
  let mut v13: i64; // x8
  let mut v14: u64; // x8 | x9
  let mut v15: *mut i64; // stack - 0xd8 | x20
  let mut v16: i64; // tmp_ldxn | x0 | x21 | x8
  let mut v17: i64; // stack - 0xc0 | stack - 0xf0 | x25
  let mut v18: *mut i64; // stack - 0xe0 | x27
  let mut v19: u8; // wzr
  let mut v20: i64; // stack - 0xc0 | stack - 0xf0 | x25
  let mut v21: u8; // stack - 0xd0 | w23
  let mut v22: i64; // q0 | stack - 0xc0 | x25
  let mut v23: i64; // d1 | stack - 0xb8 | x26
  let mut v24: i64; // q1 | stack - 0xb0
  let mut v25: [u8; 16]; // q1 | stack - 0xa8
  let mut v26: [u8; 16]; // q0 | stack - 0x98
  let mut v27: i64; // d0 | stack - 0x88
  let mut v28: i64; // q0 | stack - 0x80
  let mut v29: i64; // d1 | stack - 0x78
  let mut v30: i64; // q1 | stack - 0x70
  let mut v31: i64; // stack - 0x68 | x8
  
  v16 = *a1;
  v15 = 0x1 as *mut i64;
  if *((v16 + 0x10) as *mut u8) == b'\0' {
    *((v16 + 0x10) as *mut u8) = 0x1;
    v13 = *((v16 + 0x18) as *mut u64);
    *((v16 + 0x48) as *mut u8) = 1;
    /* kuna: unstructured goto to label_10363cb74 */ panic!("kuna: unstructured goto to label_10363cb74");
  }
  loop {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v16 + 0x10,a2,0xffffffff);
    v13 = *((v16 + 0x18) as *mut u64);
    *((v16 + 0x48) as *mut u8) = v15 as u8;
// label_10363cb74:
    if v13 == 0xffffffffffffffff {
      break;
    }
    v15 = *((v16 + 0x38) as *mut *mut i64);
    if v15 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10363cbc0 */ panic!("kuna: unstructured goto to label_10363cbc0");
    }
    v10 = v15[5];
    while v10 != 0x3fffffffffffffff {
      v1 = v10 + 1;
      v11 = v15[5];
      v4 = v11 == v10;
      v10 = v11;
      if v4 {
        v15[5] = v1;
        v10 = *v15;
        *v15 = v10 + 1;
        if v10 < 0 {
          (*(SoftwareBreakpoint(1,0x10363ce34) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v13 = *((v16 + 0x18) as *mut u64);
        /* kuna: unstructured goto to label_10363cbc0 */ panic!("kuna: unstructured goto to label_10363cbc0");
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_cannot_clone__Sender_____too_many_outstanding_sendersdescription___is_deprecated__use_Display_,0x35,0x1096efb58);
    a2 = v12;
  }
  v2 = (v16 + 0x10) as *mut u8;
  if *v2 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0);
  }
  else {
    *v2 = v19;
  }
// label_10363cdf0:
  *a0 = -1;
  return;
// label_10363cbc0:
  v5 = *((v16 + 0x40) as *mut u8);
  v14 = v13 ^ 0x8000000000000000;
  if 0 <= v13 {
    v14 = 2;
  }
  if v14 != 0 { // branch-flip
    if v14 != 1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,(v16 + 0x18) as *mut u64);
      v10 = v6;
      v17 = v22;
    }
    else {
      v10 = -0x7fffffffffffffff;
      v17 = *((v16 + 0x20) as *mut i64);
    }
  }
  else {
    v10 = -0x8000000000000000;
  }
  v18 = *((v16 + 0x30) as *mut *mut i64);
  v11 = *v18;
  *v18 = v11 + 1;
  if v11 < 0 {
    (*(SoftwareBreakpoint(1,0x10363ce34) as *mut *const ()))();
    return;
  }
  v2 = (v16 + 0x10) as *mut u8;
  if *v2 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0);
  }
  else {
    *v2 = v19;
  }
  v7 = v10;
  v20 = v17;
  v9 = v18;
  v8 = v15;
  v21 = v5;
  __RNvMs1e_NtCsyfgCmyKzsM_21agent_client_protocol7jsonrpcNtB6_25RequestCancellationHandle6cancel(&mut v6,&mut v7);
  if v6 != -1 {
    a0[8] = v27;
    a0[9] = v28;
    a0[10] = v29;
    a0[0xb] = v30;
    a0[0xc] = v31;
    *a0 = v6;
    a0[1] = v22;
    a0[2] = v23;
    a0[3] = v24;
    *(&mut a0[4] as *mut [u8; 16]) = v25._0_16_;
    *(&mut a0[6] as *mut [u8; 16]) = v26._0_16_;
    if v15 != core::ptr::null_mut__ {
      LOAcquire();
      v16 = v15[5];
      v15[5] = v16 + -1;
      LORelease();
      if v16 == 1 {
        v3 = &mut v15[4] as *mut u64;
        if (*v3 as i64) <= -1 {
          LOAcquire();
          *v3 = *v3 & 0x7fffffffffffffff;
          LORelease();
        }
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&mut v15[6]);
      }
      v16 = *v8;
      *v8 = v16 + -1;
      LORelease();
      if v16 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc15OutgoingMessageEE9drop_slowB1F_(&mut v8);
      }
    }
    if (-0x7ffffffffffffffe <= v7 && (v7 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
    }
    v16 = *v9;
    *v9 = v16 + -1;
    LORelease();
    if v16 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v9);
    return;
  }
  if v15 != core::ptr::null_mut__ {
    LOAcquire();
    v16 = v15[5];
    v15[5] = v16 + -1;
    LORelease();
    if v16 == 1 {
      v3 = &mut v15[4] as *mut u64;
      if (*v3 as i64) <= -1 {
        LOAcquire();
        *v3 = *v3 & 0x7fffffffffffffff;
        LORelease();
      }
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(&mut v15[6]);
    }
    v16 = *v8;
    *v8 = v16 + -1;
    LORelease();
    if v16 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc15OutgoingMessageEE9drop_slowB1F_(&mut v8);
    }
  }
  if (-0x7ffffffffffffffe <= v7 && (v7 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v7,1);
  }
  v16 = *v9;
  *v9 = v16 + -1;
  LORelease();
  if v16 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v9);
  }
  /* kuna: unstructured goto to label_10363cdf0 */ panic!("kuna: unstructured goto to label_10363cdf0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363ce34; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation7publish
// Demangled: <acp_client::request_cancellation::QueuedRequestCancellation>::publish
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client20request_cancellationNtB2_25QueuedRequestCancellation7publish(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut u64) // return-dupe
{
  let mut v1: *mut u64; // x9
  let mut v2: *mut u8; // x0
  let mut v3: bool; // tmp
  let mut v4: u8; // w23 | w24
  let mut v5: u8; // w23
  let mut v6: i64; // d0 | stack - 0xc8 | x28 | x8
  let mut v7: i64; // stack - 0xc8 | stack - 0xe0 | tmp_ldxn | x12 | x28 | x8 | x9
  let mut v8: i64; // tmp_ldxn | x1 | x12 | x8 | x9
  let mut v9: i64; // tmp_ldxn | x10 | x9
  let mut v10: *mut u64; // x1
  let mut v11: *mut u64; // x1 | x19 | x20 | x21
  let mut v12: u64; // x1 | x8 | x9
  let mut v13: *mut u64; // x21
  let mut v14: *mut i64; // x23 | x8
  let mut v15: i64; // tmp_ldxn | x0 | x23 | x25 | x8 | x9
  let mut v16: *mut i64; // x26
  let mut v17: *mut i64; // x27
  let mut v18: u8; // wzr
  let mut v19: i64; // stack - 0xb8 | stack - 0xd8 | x8
  let mut v20: u64; // stack - 0xc0 | stack - 0xd0 | x8 | x9
  let mut v21: u64; // q0 | stack - 0xc0 | x9
  let mut v22: i64; // d1 | stack - 0xb8 | x8
  let mut v23: i64; // q1 | stack - 0xb0
  let mut v24: [u8; 16]; // q1 | stack - 0xa8
  let mut v25: [u8; 16]; // q0 | stack - 0x98
  let mut v26: i64; // d0 | stack - 0x88
  let mut v27: i64; // q0 | stack - 0x80
  let mut v28: i64; // d1 | stack - 0x78
  let mut v29: i64; // q1 | stack - 0x70
  let mut v30: i64; // stack - 0x68 | x8
  
  v15 = *a1;
  v11 = a2; // branch-flip
  if *((v15 + 0x10) as *mut u8) != b'\0' {
    loop {
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v15 + 0x10,v11,0xffffffff);
      v16 = a2[4] as *mut i64;
      if v16 == core::ptr::null_mut__ {
        break;
      }
// label_10363ce84:
      v7 = v16[5];
      while v7 != 0x3fffffffffffffff {
        v9 = v7 + 1;
        v8 = v16[5];
        v3 = v8 == v7;
        v7 = v8;
        if v3 {
          v16[5] = v9;
          v7 = *v16;
          *v16 = v7 + 1;
          if 0 <= v7 {
            /* kuna: unstructured goto to label_10363cec0 */ panic!("kuna: unstructured goto to label_10363cec0");
          }
          (*(SoftwareBreakpoint(1,0x10363d1bc) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_cannot_clone__Sender_____too_many_outstanding_sendersdescription___is_deprecated__use_Display_,0x35,0x1096efb58);
      v11 = v10;
    }
  }
  else {
    *((v15 + 0x10) as *mut u8) = 0x1;
    v16 = a2[4] as *mut i64;
    if v16 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10363ce84 */ panic!("kuna: unstructured goto to label_10363ce84");
    }
  }
// label_10363cec0:
  v11 = &mut a2[4];
  v4 = *(&mut a2[5] as *mut u8);
  v12 = *a2 ^ 0x8000000000000000;
  if 0 <= (*a2 as i64) {
    v12 = 2;
  }
  if v12 != 0 { // branch-flip
    if v12 != 1 { // branch-flip
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a2);
      v19 = v22;
      v20 = v21;
      v7 = v6;
    }
    else {
      v20 = a2[1];
      v7 = -0x7fffffffffffffff;
    }
  }
  else {
    v7 = -0x8000000000000000;
  }
  v13 = &mut a2[3];
  v17 = *v13 as *mut i64;
  v8 = *v17;
  *v17 = v8 + 1;
  if v8 < 0 {
    (*(SoftwareBreakpoint(1,0x10363d1bc) as *mut *const ()))();
    return;
  }
  if *((v15 + 0x18) as *mut i64) != -1 {
    v14 = (v15 + 0x38) as *mut i64;
    v8 = *v14;
    if v8 != 0 {
      LOAcquire();
      v9 = *((v8 + 0x28) as *mut i64);
      *((v8 + 0x28) as *mut i64) = v9 + -1;
      LORelease();
      if v9 == 1 {
        v1 = (v8 + 0x20) as *mut u64;
        if (*v1 as i64) <= -1 {
          LOAcquire();
          *v1 = *v1 & 0x7fffffffffffffff;
          LORelease();
        }
        __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v8 + 0x30);
      }
      v8 = *(*v14 as *mut i64);
      *(*v14 as *mut i64) = v8 + -1;
      LORelease();
      if v8 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc15OutgoingMessageEE9drop_slowB1F_(v14);
      }
    }
    v8 = *((v15 + 0x18) as *mut i64);
    if -0x7ffffffffffffffe <= v8 && v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v15 + 0x20) as *mut u64),v8,1);
    }
    v14 = *(((v15 + 0x30) as *mut u64) as *mut *mut i64);
    v8 = *v14;
    *v14 = v8 + -1;
    LORelease();
    if v8 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol((v15 + 0x30) as *mut u64);
    }
  }
  *((v15 + 0x18) as *mut i64) = v7;
  *((v15 + 0x20) as *mut u64) = v20;
  *((v15 + 0x28) as *mut i64) = v19;
  *((v15 + 0x30) as *mut *mut i64) = v17;
  *((v15 + 0x38) as *mut *mut i64) = v16;
  *((v15 + 0x40) as *mut u8) = v4;
  v5 = *((v15 + 0x48) as *mut u8);
  v2 = (v15 + 0x10) as *mut u8;
  if *v2 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0);
    if v5 & 1 == 0 {
      /* kuna: unstructured goto to label_10363d100 */ panic!("kuna: unstructured goto to label_10363d100");
    }
// label_10363d030:
    __RNvMs1e_NtCsyfgCmyKzsM_21agent_client_protocol7jsonrpcNtB6_25RequestCancellationHandle6cancel(&mut v6,a2);
    if v6 == -1 {
      /* kuna: unstructured goto to label_10363d100 */ panic!("kuna: unstructured goto to label_10363d100");
    }
    a0[8] = v26;
    a0[9] = v27;
    a0[10] = v28;
    a0[0xb] = v29;
    a0[0xc] = v30;
    *a0 = v6;
    a0[1] = v21;
    a0[2] = v22;
    a0[3] = v23;
    *(&mut a0[4] as *mut [u8; 16]) = v24._0_16_;
    *(&mut a0[6] as *mut [u8; 16]) = v25._0_16_;
    v12 = *v11;
    if v12 == 0 {
      /* kuna: unstructured goto to label_10363d15c */ panic!("kuna: unstructured goto to label_10363d15c");
    }
    LOAcquire();
    v15 = *((v12 + 0x28) as *mut i64);
    *((v12 + 0x28) as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      v1 = (v12 + 0x20) as *mut u64;
      if (*v1 as i64) <= -1 {
        LOAcquire();
        *v1 = *v1 & 0x7fffffffffffffff;
        LORelease();
      }
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v12 + 0x30);
    }
    v15 = *(*v11 as *mut i64);
    *(*v11 as *mut i64) = v15 + -1;
    LORelease();
  }
  else {
    *v2 = v18;
    if v5 & 1 != 0 {
      /* kuna: unstructured goto to label_10363d030 */ panic!("kuna: unstructured goto to label_10363d030");
    }
// label_10363d100:
    *a0 = -1;
    v12 = *v11;
    if v12 == 0 {
      /* kuna: unstructured goto to label_10363d15c */ panic!("kuna: unstructured goto to label_10363d15c");
    }
    LOAcquire();
    v15 = *((v12 + 0x28) as *mut i64);
    *((v12 + 0x28) as *mut i64) = v15 + -1;
    LORelease();
    if v15 == 1 {
      v1 = (v12 + 0x20) as *mut u64;
      if (*v1 as i64) <= -1 {
        LOAcquire();
        *v1 = *v1 & 0x7fffffffffffffff;
        LORelease();
      }
      __RNvMNtNtNtCs80okVMYuViv_12futures_core4task10___internal12atomic_wakerNtB2_11AtomicWaker4wake(v12 + 0x30);
    }
    v15 = *(*v11 as *mut i64);
    *(*v11 as *mut i64) = v15 + -1;
    LORelease();
  }
  if v15 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel4mpsc14UnboundedInnerNtNtCsyfgCmyKzsM_21agent_client_protocol7jsonrpc15OutgoingMessageEE9drop_slowB1F_(v11);
  }
// label_10363d15c:
  v12 = *a2;
  if (-0x7ffffffffffffffe <= (v12 as i64) && (v12 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],v12,1);
  }
  v15 = *(*v13 as *mut i64);
  *(*v13 as *mut i64) = v15 + -1;
  LORelease();
  if v15 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtNtCs8Mbv00yxnRz_4core4sync6atomic6AtomicbEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(v13);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363d58c; symbol: __RNvMs3_NtCslNuI3ivjBNK_10acp_client7processNtB5_11StderrLines4push
// Demangled: <acp_client::process::StderrLines>::push
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCslNuI3ivjBNK_10acp_client7processNtB5_11StderrLines4push(mut a0: *mut u64, mut a1: *mut u8, mut a2: i64) // return-dupe x2
{
  let mut v1: u8; // w26
  let mut v2: i64; // x1
  let mut v3: u64; // stack - 0x78 | stack - 0xa0 | x22 | x23 | x24
  let mut v4: u32; // stack - 0x80 | w8
  let mut v5: u64; // stack - 0xa8 | x22 | x8
  let mut v6: *mut u32; // stack - 0x90 | x8
  let mut v7: u64; // x2
  let mut v8: *mut u8; // x19
  let mut v9: *mut u8; // x1 | x19
  let mut v10: u64; // stack - 0x68 | stack - 0xa8 | x22 | x8
  let mut v11: u64; // x23
  let mut v12: u64; // stack - 0xa0 | x24
  let mut v13: u64; // stack - 0x98
  let mut v14: *mut *const (); // stack - 0x88
  let mut v15: u32; // stack - 0x7c
  let mut v16: u64; // stack - 0x78 | x22
  let mut v17: u8; // stack - 0x70 | w9
  let mut v18: [u8; 7]; // stack - 0x6f
  let mut v19: u64; // stack - 0x68 | x22
  
  if a2 == 0 {
    return;
  }
  v10 = a0[2];
  v9 = a1;
  loop {
    loop {
      v8 = &mut v9[1];
      v1 = *v9;
      v9 = v8;
      if v1 != b'\n' {
        break;
      }
      if (v10 != 0 && (*((a0[1] + v10 + -1) as *mut u8) == b'\r')) {
        v10 -= 1;
        a0[2] = v10;
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,a0[1],v10);
      v3 = v16;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&mut a0[3],v16,CONCAT71(v18,v17));
      if 1 <= CONCAT44(v15,v4) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,CONCAT44(v15,v4),1);
      }
      v10 = 0;
      a0[2] = 0;
      if v8 == &mut a1[a2] {
        return;
      }
    }
    if v10 != 0x10000 { // branch-flip
// label_10363d780:
      if v10 == *a0 {
        /* kuna: unstructured goto to label_10363d78c */ panic!("kuna: unstructured goto to label_10363d78c");
      }
    }
    else {
      v5 = a0[1];
      v12 = 0x10000;
      __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&mut v4,&mut v5);
      if CONCAT44(v15,v4) != 0 { // branch-flip
        loop {
          v10 = v19;
          v3 = CONCAT71(v18,v17);
          __RNvXs2_NtNtCs8Mbv00yxnRz_4core3str5lossyNtB5_10Utf8ChunksNtNtNtNtB9_4iter6traits8iterator8Iterator4next(&mut v4,&mut v5);
          if !(CONCAT44(v15,v4) != 0) {
            break;
          }
        }
        __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v4,v3,v10);
        if v4 & (v17 ^ 1) == 0 {
          v10 = 0;
        }
        v7 = a0[2];
        v11 = v7 - v10;
        if v7 < v10 {
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11,v7,0x1096f1f28);
          __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v11 = a0[2];
      }
      __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,a0[1],v11);
      v6 = &mut v4;
      v14 = __RNvXsb_NtCshxvaOLs88l5_5alloc6borrowINtB5_3CoweENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCslNuI3ivjBNK_10acp_client;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x1093b064d,&mut v6);
      v2 = CONCAT44(v15,v4);
      if (v2 != -1 && (v2 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v2,1);
      }
      v3 = v12;
      v10 = v5;
      __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(&mut a0[3],v12,v13);
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v10,1);
      }
      v7 = a0[2];
      v10 = v7 - v11;
      if v7 < v11 {
        __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,v11);
      }
      a0[2] = 0;
      if v11 != 0 { // branch-flip
        if v7 == v11 {
// label_10363d77c:
          v10 = 0;
          /* kuna: unstructured goto to label_10363d780 */ panic!("kuna: unstructured goto to label_10363d780");
        }
        memmove(a0[1] as *mut (),((a0[1] as *mut ()) as i64 + v11) as *mut (),v10);
      }
      else if v7 == 0 {
        /* kuna: unstructured goto to label_10363d77c */ panic!("kuna: unstructured goto to label_10363d77c");
      }
      a0[2] = v10;
      if v10 == *a0 {
// label_10363d78c:
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVechE8grow_oneB7_(a0);
      }
    }
    *((a0[1] + v10) as *mut u8) = v1;
    v10 += 1;
    a0[2] = v10;
    if v8 == &mut a1[a2] {
      return;
    }
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363dcfc; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client20request_cancellationNtB4_19CancelRequestOnDrop6disarm
// Demangled: <acp_client::request_cancellation::CancelRequestOnDrop>::disarm
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client20request_cancellationNtB4_19CancelRequestOnDrop6disarm(mut a0: *mut u64)
{
  let mut v1: i64; // tmp_ldxn | x8
  let mut v2: *mut i64; // x8
  
  v2 = *a0 as *mut i64;
  if v2 != core::ptr::null_mut__ {
    v1 = *v2;
    *v2 = v1 + -1;
    LORelease();
    if v1 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexNtNtCslNuI3ivjBNK_10acp_client20request_cancellation5StateEE9drop_slowB2c_();
    }
  }
  *a0 = 0;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363dd40; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client7processNtB4_13ProcessHandle16request_shutdown
// Demangled: <acp_client::process::ProcessHandle>::request_shutdown
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client7processNtB4_13ProcessHandle16request_shutdown(mut a0: *mut i64, mut a1: u64) // return-dupe
{
  let mut v1: *mut u8; // x0
  let mut v2: u8; // tmp_ldwn | w8
  let mut v3: [u8; 16]; // q0 | ram 0x107eb5115 | ram 0x107eb511b
  let mut v4: *mut i64; // stack - 0x48 | x21 | x8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: i64; // x20
  let mut v7: *mut i64; // stack - 0x48 | x21
  let mut v8: u8; // wzr
  let mut v9: *mut u64; // stack - 0x40 | x0
  let mut v10: u64; // stack - 0x38
  
  v6 = *a0;
  if *((v6 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v6 + 0x10,a1,0xffffffff);
    v7 = *((v6 + 0x18) as *mut *mut i64);
    *((v6 + 0x18) as *mut u64) = 0;
  }
  else {
    *((v6 + 0x10) as *mut u8) = 0x1;
    v7 = *((v6 + 0x18) as *mut *mut i64);
    *((v6 + 0x18) as *mut u64) = 0;
  }
  if v7 == core::ptr::null_mut__ {
    v1 = (v6 + 0x10) as *mut u8;
    if *v1 == 0x1 {
      *v1 = v8;
      return;
    }
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0); // tail-call
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1a,1) as *mut u64;
  if v9 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1a); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v9 = dat_107eb510b;
  v9[1] = CONCAT62(dat_107eb5115,dat_107eb5113);
  v3._6_10_ = dat_107eb511b;
  v3._0_6_ = dat_107eb5115;
  *((v9 as i64 + 10) as *mut [u8; 16]) = v3._0_16_;
  v4 = 0x1a as *mut i64;
  v10 = 0x1a;
  __RINvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_13ConnectionLog9push_textNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(&mut a0[2],5,&mut v4);
  *((v7 as i64 + 0x42) as *mut u8) = 1;
  LOAcquire();
  v2 = *(&mut v7[4] as *mut u8);
  *(&mut v7[4] as *mut u8) = 0x1;
  LORelease();
  v4 = v7;
  if v2 == b'\0' {
    v5 = v7[2];
    v7[2] = 0;
    *(&mut v7[4] as *mut u8) = v8;
    if v5 != 0 {
      (**((v5 + 8) as *mut *mut *const ()))(v7[3]);
    }
  }
  LOAcquire();
  v2 = *(&mut v7[7] as *mut u8);
  *(&mut v7[7] as *mut u8) = 0x1;
  LORelease();
  if v2 != b'\0' { // branch-flip
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  else {
    v5 = v7[5];
    v7[5] = 0;
    if v5 != 0 {
      (**((v5 + 0x18) as *mut *mut *const ()))(v7[6]);
    }
    *(&mut v7[7] as *mut u8) = v8;
    v5 = *v4;
    *v4 = v5 + -1;
    LORelease();
  }
  if v5 != 1 { // branch-flip
    v2 = *((v6 + 0x10) as *mut u8);
    if v2 == 0x1 {
      *((v6 + 0x10) as *mut u8) = v8;
    }
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InneruEE9drop_slowCsyfgCmyKzsM_21agent_client_protocol(&mut v4);
    v2 = *((v6 + 0x10) as *mut u8);
    if v2 == 0x1 {
      *((v6 + 0x10) as *mut u8) = v8;
    }
  }
  if v2 == 0x1 {
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v6 + 0x10,0);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10363defc; symbol: __RNvNtCslNuI3ivjBNK_10acp_client7process11stderr_tail
// Demangled: acp_client::process::stderr_tail
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client7process11stderr_tail(mut a0: *mut u64, mut a1: *mut i64, mut a2: u64) // return-dupe
{
  let mut v1: *mut u8; // x0
  let mut v2: i64; // stack - 0x80 | x21
  let mut v3: *mut (); // q0 | stack - 0x70 | x24
  let mut v4: u64; // d0 | stack - 0x78 | x8
  let mut v5: bool; // cy | tmpcy
  let mut v6: *mut (); // x0 | x23
  let mut v7: u64; // stack - 0x68 | x1 | x19 | x22 | x8
  let mut v8: *mut u8; // x8
  let mut v9: u64; // x11 | x19 | x8 | x9
  let mut v10: *mut u8; // x10 | x8
  let mut v11: *mut u8; // x8
  let mut v12: u64; // x24 | x8 | x9
  let mut v13: i64; // x20 | x9
  let mut v14: *mut u64; // x10 | x9
  let mut v15: u64; // x10 | x11 | x12 | x8
  let mut v16: *mut u64; // x10 | x9
  let mut v17: *mut u8; // x10
  let mut v18: *mut u64; // x10 | x11
  let mut v19: *mut u64; // x10 | x11
  let mut v20: u64; // x11 | x8
  let mut v21: i64; // x0 | x21
  let mut v22: *mut u64; // x22
  let mut v23: i64; // x23
  let mut v24: i64; // x25
  let mut v25: u64; // d1 | x25
  let mut v26: *mut u64; // x19 | x22 | x26 | x8
  let mut v27: *mut u64; // x19 | x22 | x26 | x27 | x8
  let mut v28: *mut u64; // x19 | x22 | x26 | x27 | x8
  let mut v29: i64; // x10 | x28 | x9
  let mut v30: u8; // wzr
  let mut v31: u64; // q1
  let mut v32: u64; // d2
  let mut v33: u64; // q2
  let mut v34: u64; // d3
  let mut v35: u64; // q3
  let mut v36: *mut (); // q0 | stack - 0x70 | x24
  let mut v37: u64; // stack - 0x68
  
  v23 = *a1;
  if *((v23 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v23 + 0x10,a2,0xffffffff);
    v7 = *((v23 + 0x30) as *mut u64);
    if v7 != 0 {
      /* kuna: unstructured goto to label_10363df44 */ panic!("kuna: unstructured goto to label_10363df44");
    }
// label_10363df84:
    v29 = 0;
    v9 = 0;
    v12 = 0;
  }
  else {
    *((v23 + 0x10) as *mut u8) = 0x1;
    v7 = *((v23 + 0x30) as *mut u64);
    if v7 == 0 {
      /* kuna: unstructured goto to label_10363df84 */ panic!("kuna: unstructured goto to label_10363df84");
    }
// label_10363df44:
    v12 = *((v23 + 0x18) as *mut u64);
    v9 = 0;
    if v12 <= *((v23 + 0x28) as *mut u64) {
      v9 = v12;
    }
    v29 = *((v23 + 0x28) as *mut u64) - v9;
    v15 = v12 - v29;
    v20 = v7 - v15;
    v9 = v29 + v7;
    if v15 <= v7 && v20 != 0 {
      v9 = v12;
    }
    v12 = 0;
    if v15 <= v7 && v20 != 0 {
      v12 = v20;
    }
  }
  v24 = *((v23 + 0x20) as *mut i64);
  v27 = (v24 * 2 + v12 + v9) as *mut u64;
  v13 = v24 + v29;
  v28 = (v13 + v24) as *mut u64;
  v2 = v27 as i64 - v28 as i64;
  if 0 <= v2 {
    /* kuna: unstructured goto to label_10363dfc4 */ panic!("kuna: unstructured goto to label_10363dfc4");
  }
  v22 = core::ptr::null_mut__;
  v26 = v27;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v22,v2);
    a0 = v22;
    v27 = v26;
// label_10363dfc4:
    if v27 == v28 {
      v21 = 1;
      v7 = v9 - v29;
      if v7 != 0 {
        /* kuna: unstructured goto to label_10363e014 */ panic!("kuna: unstructured goto to label_10363e014");
      }
      /* kuna: unstructured goto to label_10363e0c8 */ panic!("kuna: unstructured goto to label_10363e0c8");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v22 = 0x1 as *mut u64;
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v2,1);
    v26 = a0;
    v28 = v27;
    if !(v21 == 0) {
      break;
    }
  }
  v28 = (v13 + v24) as *mut u64;
  v7 = v9 - v29;
  if v7 != 0 {
// label_10363e014:
    v20 = 0;
    if (8 <= v7 && (0x40 <= ((v21 - v13) as u64))) {
      if 0x40 <= v7 { // branch-flip
        v20 = v7 & 0xffffffffffffffc0;
        v15 = v7 & 0xffffffffffffffc0;
        v14 = (v29 + v24 + 0x20) as *mut u64;
        v18 = (v21 + 0x20) as *mut u64;
        loop {
          v25 = v14[-2];
          v31 = v14[-1];
          v16 = &mut v14[8];
          v32 = *v14;
          v33 = v14[1];
          v34 = v14[2];
          v35 = v14[3];
          *(&mut v18[-4] as *mut [u8; 16]) = *(&mut v14[-4] as *mut [u8; 16]);
          v18[-2] = v25;
          v18[-1] = v31;
          v19 = &mut v18[8];
          *v18 = v32;
          v18[1] = v33;
          v18[2] = v34;
          v18[3] = v35;
          v15 -= 0x40;
          v14 = v16;
          v18 = v19;
          if !(v15 != 0) {
            break;
          }
        }
        if v7 == v20 {
          /* kuna: unstructured goto to label_10363e0c8 */ panic!("kuna: unstructured goto to label_10363e0c8");
        }
        v15 = v20;
        if v7 & 0x38 == 0 {
          /* kuna: unstructured goto to label_10363e0a8 */ panic!("kuna: unstructured goto to label_10363e0a8");
        }
      }
      else {
        v15 = 0;
      }
      v20 = v7 & 0xfffffffffffffff8;
      v13 = v15 - v20;
      v14 = (v21 + v15) as *mut u64;
      v18 = (v24 + v29 + v15) as *mut u64;
      loop {
        v19 = &mut v18[1];
        v16 = &mut v14[1];
        *v14 = *v18;
        v13 += 8;
        v14 = v16;
        v18 = v19;
        if !(v13 != 0) {
          break;
        }
      }
      if v7 == v20 {
        /* kuna: unstructured goto to label_10363e0c8 */ panic!("kuna: unstructured goto to label_10363e0c8");
      }
    }
// label_10363e0a8:
    v13 = (v20 + v29) - v9;
    v11 = (v21 + v20) as *mut u8;
    v10 = (v24 + v20 + v29) as *mut u8;
    loop {
      v17 = &mut v10[1];
      v8 = &mut v11[1];
      *v11 = *v10;
      v5 = v13 != -1;
      v13 += 1;
      v11 = v8;
      v10 = v17;
      if !(v5) {
        break;
      }
    }
  }
// label_10363e0c8:
  if v12 != 0 {
    if (0x40 <= v12 && (v29 = v7 + v21, 0x40 <= ((v29 - v24) as u64))) {
      v9 = v12 & 0xffffffffffffffc0;
      v7 += v9;
      v20 = v12 & 0xffffffffffffffc0;
      v14 = (v24 + 0x20) as *mut u64;
      v18 = (v29 + 0x20) as *mut u64;
      loop {
        v25 = v14[-2];
        v31 = v14[-1];
        v16 = &mut v14[8];
        v32 = *v14;
        v33 = v14[1];
        v34 = v14[2];
        v35 = v14[3];
        *(&mut v18[-4] as *mut [u8; 16]) = *(&mut v14[-4] as *mut [u8; 16]);
        v18[-2] = v25;
        v18[-1] = v31;
        v19 = &mut v18[8];
        *v18 = v32;
        v18[1] = v33;
        v18[2] = v34;
        v18[3] = v35;
        v20 -= 0x40;
        v14 = v16;
        v18 = v19;
        if !(v20 != 0) {
          break;
        }
      }
      if v12 == v9 {
        /* kuna: unstructured goto to label_10363e104 */ panic!("kuna: unstructured goto to label_10363e104");
      }
    }
    else {
      v9 = 0;
    }
    v29 = v12 - v9;
    v11 = (v24 + v9) as *mut u8;
    loop {
      v10 = &mut v11[1];
      *((v21 + v7) as *mut u8) = *v11;
      v7 += 1;
      v29 -= 1;
      v11 = v10;
      if !(v29 != 0) {
        break;
      }
    }
  }
// label_10363e104:
  v1 = (v23 + 0x10) as *mut u8;
  if *v1 != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,v21,v7);
    v7 = v37;
  }
  else {
    *v1 = v30;
    __RNvMNtCshxvaOLs88l5_5alloc6stringNtB2_6String15from_utf8_lossy(&mut v4,v21,v7);
    v7 = v37;
  }
  if v4 != 0xffffffffffffffff { // branch-flip
    *a0 = v4;
    a0[1] = v36 as u64;
    a0[2] = v7;
  }
  else {
    if 0 <= (v7 as i64) {
      /* kuna: unstructured goto to label_10363e1e4 */ panic!("kuna: unstructured goto to label_10363e1e4");
    }
    v25 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v25,v7);
// label_10363e1e4:
      v3 = v36;
      if v7 == 0 {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
        if v27 == v28 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v2,1); // tail-call, return-dupe
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v25 = 1;
      v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1) as *mut ();
      if !(v6 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v6,v3,v7);
    *a0 = v7;
    a0[1] = v6 as u64;
    a0[2] = v7;
  }
  if v27 == v28 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v2,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103649504; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client18agent_installationNtB2_14AgentInstaller3new
// Demangled: <acp_client::agent_installation::AgentInstaller>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client18agent_installationNtB2_14AgentInstaller3new(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut i64, mut a4: u64, mut a5: *mut i64, mut a6: u64, mut a7: *mut u64)
{
  let mut v1: u64; // d0 | stack - 0xa0
  let mut v2: i64; // tmp_ldxn | x0 | x28 | x8
  let mut v3: *mut i64; // x0 | x24
  let mut v4: *mut u64; // x0
  let mut v5: i64; // x1 | x27
  let mut v6: u64; // d1
  let mut v7: u64; // q1
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: u64; // q0 | stack - 0x98
  let mut v10: u64; // stack - 0x90 | x8
  let mut v11: [u8; 7]; // stack - 0x87
  let mut v12: u8; // stack - 0x80
  let mut v13: u64; // q0 | stack - 0x7f
  let mut v14: [u8; 7]; // stack - 0x77
  let mut v15: u8; // stack - 0x70
  let mut v16: [u8; 7]; // stack - 0x6f
  let mut v17: u8; // stack - 0x68
  let mut v18: [u8; 7]; // stack - 0x67
  
  v2 = *a3;
  *a3 = v2 + 1;
  if (0 <= v2 && (v2 = *a5, *a5 = v2 + 1, 0 <= v2)) {
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v1,a7[1],a7[2],_registry_jsonmacos_,0xd);
    v3 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v3[2] as *mut u8) != 0x1 { // branch-flip
      v8 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v5 = SUB168(v8,8);
      v2 = SUB168(v8,0);
      v3[1] = v5;
      *(&mut v3[2] as *mut u8) = 1;
    }
    else {
      v2 = *v3;
      v5 = v3[1];
    }
    *v3 = v2 + 1;
    v14 = SUB167(dat_1096f24c8,9);
    v13 = SUB168(dat_1096f24c8,1);
    v12 = SUB161(dat_1096f24c8,0);
    v18 = SUB167(dat_1096f24d8,9);
    v17 = SUB161(dat_1096f24d8,8);
    v16 = SUB167(dat_1096f24d8,1);
    v15 = SUB161(dat_1096f24d8,0);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc0,8) as *mut u64;
    if v4 != core::ptr::null_mut__ {
      v6 = *a7;
      v7 = a7[1];
      *v4 = 1;
      v4[1] = 1;
      v4[2] = v6;
      v4[3] = v7;
      *((v4 as i64 + 0x49) as *mut u64) = CONCAT17(v12,v11);
      *((v4 as i64 + 0x51) as *mut u64) = v13;
      v4[4] = a7[2];
      v4[5] = a3 as u64;
      v4[6] = a4;
      v4[7] = a5 as u64;
      v4[8] = a6;
      *(&mut v4[9] as *mut u8) = 0;
      *((v4 as i64 + 0x59) as *mut u64) = CONCAT17(v15,v14);
      *((v4 as i64 + 0x61) as *mut u64) = CONCAT17(v17,v16);
      v4[0xd] = CONCAT71(v18,v17);
      v4[0xe] = v2;
      v4[0x10] = 0;
      v4[0x11] = 0;
      v4[0xf] = v5;
      *(&mut v4[0x12] as *mut u8) = 0;
      v4[0x13] = 0;
      v4[0x14] = 8;
      v4[0x16] = 0;
      v4[0x17] = 0;
      v4[0x15] = 0;
      a0[2] = 0;
      *(&mut a0[3] as *mut u8) = 0;
      a0[4] = 0;
      a0[5] = 8;
      a0[7] = 0;
      a0[8] = 0;
      a0[6] = 0;
      a0[9] = v1;
      a0[10] = v9;
      a0[0xb] = v10;
      a0[0xc] = 0xffffffffffffffff;
      *(&mut a0[0x18] as *mut u32) = 0xffffffff;
      a0[0x19] = a1;
      a0[0x1a] = a2;
      a0[0x1b] = a3 as u64;
      a0[0x1c] = a4;
      a0[0x1d] = a5 as u64;
      a0[0x1e] = a6;
      a0[0x1f] = 0;
      *a0 = v4 as u64;
      a0[1] = 0;
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc0);
  }
  (*(SoftwareBreakpoint(1,0x1036496b0) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1036496b0; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5agent
// Demangled: <acp_client::registry::RegistryIndex>::agent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5agent(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i64, mut a3: u64)
{
  let mut v1: *mut (); // x0 | x22
  let mut v2: i64; // x8
  let mut v3: i64; // x9
  let mut v4: *mut i64; // x0 | x10
  let mut v5: u64; // x23
  
  if a3 != 10 { // branch-flip
    if 0 <= (a3 as i64) {
      if a3 == 0 {
        v1 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_103649724 */ panic!("kuna: unstructured goto to label_103649724");
      }
      /* kuna: unstructured goto to label_1036496fc */ panic!("kuna: unstructured goto to label_1036496fc");
    }
    v5 = 0;
  }
  else {
    if s_107eb75ec._372_8_ == *a2 && s_107eb75ec._380_2_ == *(&mut a2[1] as *mut i16) {
      /* kuna: unstructured goto to label_10364975c */ panic!("kuna: unstructured goto to label_10364975c");
    }
// label_1036496fc:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v5 = 1;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,a2,a3);
// label_103649724:
      *a0 = 0x8000000000000006;
      a0[1] = a3;
      a0[2] = v1 as u64;
      a0[3] = a3;
      return;
    }
  }
  a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v5,a3) as *mut ();
// label_10364975c:
  if *((a1 as i64 + 0x28) as *mut i64) != 0 {
    v2 = *((a1 as i64 + 0x20) as *mut i64);
    v3 = *((a1 as i64 + 0x28) as *mut i64) * 0x168;
    loop {
      if ((*((v2 + 0x138) as *mut *mut i64))[1] == 10 && (v4 = **((v2 + 0x138) as *mut *mut i64) as *mut i64, *v4 == *a2 && *(&mut v4[1] as *mut i16) == *(&mut a2[1] as *mut i16))) {
        *a0 = 0xffffffffffffffff;
        a0[1] = v2;
        return;
      }
      v2 += 0x168;
      v3 -= 0x168;
      if !(v3 != 0) {
        break;
      }
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(10,1) as *mut i64;
  if v4 != core::ptr::null_mut__ {
    *v4 = *a2;
    *(&mut v4[1] as *mut u16) = *(&mut a2[1] as *mut u16);
    *a0 = dat_107e228c0;
    a0[1] = dat_107e228c8;
    a0[2] = v4 as u64;
    a0[3] = 10;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103649830; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5parse
// Demangled: <acp_client::registry::RegistryIndex>::parse
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5parse(mut a0: *mut i64, mut a1: i64, mut a2: *mut i64) // return-dupe x4
{
  let mut v1: u8; // w8 | w9
  let mut v2: *mut i64; // x25 | x8
  let mut v3: *mut u64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x9
  let mut v4: u64; // x19 | x2 | x23 | x8
  let mut v5: u16; // tmp
  let mut v6: i64; // x20 | x8
  let mut v7: [u8; 16]; // q0 | stack - 0x540 | stack - 0x548
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x308 | stack - 0x310 | stack - 0x498 | stack - 0x4b8 | stack - 0x4c0
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x308 | stack - 0x360 | x1:x0
  let mut v10: [u8; 16]; // q0 | stack - 0x4e0 | x1
  let mut v11: *mut u64; // stack - 0x578 | stack - 0x80 | x24 | x8
  let mut v12: *mut i64; // stack - 0x318 | x20 | x21 | x8
  let mut v13: u32; // stack - 0xa0 | w8
  let mut v14: i64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x21 | x22 | x26 | x27 | x8 | x9
  let mut v15: *mut i64; // d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x370 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x20 | x23 | x27 | x8 | x9
  let mut v16: *mut i64; // d0 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26
  let mut v17: [u8; 16]; // q0 | ram 0x1096f24c8 | stack - 0x530 | x19 | x21 | x22 | x9
  let mut v18: i64; // stack - 0x4a8
  let mut v19: [u8; 280]; // stack - 0x1b8
  let mut v20: u64; // d0 | stack - 0x2d0
  let mut v21: i64; // stack - 0x548 | x8
  let mut v22: i32; // w0
  let mut v23: *mut i64; // x0 | x20 | x22 | x28
  let mut v24: *mut i64; // stack - 0x598 | stack - 0x98 | x0 | x21 | x9
  let mut v25: u64; // stack - 0x528 | x19 | x2
  let mut v26: u64; // stack - 0x560 | x19 | x20 | x24 | x8
  let mut v27: *mut i64; // stack - 0x2f8 | x21 | x25 | x8
  let mut v28: u64; // x19 | x9
  let mut v29: *mut i64; // x21
  let mut v30: *mut i64; // stack - 0x78 | x19 | x21 | x22
  let mut v31: *mut i64; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x22 | x23 | x27
  let mut v32: *mut u64; // stack - 0x568 | stack - 0x578 | stack - 0x80 | x21 | x24 | x8
  let mut v33: *mut u64; // stack - 0x568 | x21 | x24
  let mut v34: i64; // stack - 0x538 | x19 | x24
  let mut v35: *mut i64; // d0 | stack - 0x4d8 | stack - 0x500 | stack - 0x98 | x0 | x19 | x26 | x8
  let mut v36: i64; // q0 | stack - 0x4e0 | stack - 0x4f8 | stack - 0x90 | x1 | x27
  let mut v37: i64; // d0 | q1 | ram 0x1096f24e0 | stack - 0x518 | stack - 0x580 | x1 | x20 | x8 | x9
  let mut v38: i64; // d0 | stack - 0x518 | stack - 0x5a0 | stack - 0x90 | x1 | x10 | x20 | x8
  let mut v39: i64; // d0 | stack - 0x588 | stack - 0x88 | x8
  let mut v40: i64; // stack - 0x540 | x8
  let mut v41: i64; // stack - 0x538 | x19 | x8
  let mut v42: u64; // d1 | ram 0x1096f24d8 | stack - 0x520
  let mut v43: i64; // q1 | ram 0x1096f24e0 | stack - 0x518 | x20
  let mut v44: i64; // stack - 0x510 | x0 | x8
  let mut v45: i64; // stack - 0x508 | x1
  let mut v46: i64; // q0 | stack - 0x4f8 | stack - 0x90 | x27
  let mut v47: i64; // stack - 0x4f0 | stack - 0x88 | x8
  let mut v48: i64; // stack - 0x4d0 | stack - 0x90 | x8 | x9
  let mut v49: i64; // d0 | stack - 0x310 | stack - 0x4c0
  let mut v50: i64; // q0 | stack - 0x308 | stack - 0x4b8
  let mut v51: i64; // stack - 0x4b0 | x8
  let mut v52: *mut i64; // stack - 0x318 | stack - 0x4a0 | x20 | x8
  let mut v53: i64; // stack - 0x488 | stack - 0x4b0 | x8
  let mut v54: *mut i64; // stack - 0x2f8 | stack - 0x480 | x21
  let mut v55: i64; // d0 | stack - 0x2f0 | stack - 0x478
  let mut v56: i64; // q0 | stack - 0x2e8 | stack - 0x470
  let mut v57: i64; // d1 | stack - 0x2e0 | stack - 0x468
  let mut v58: i64; // q1 | stack - 0x2d8 | stack - 0x460
  let mut v59: u64; // d0 | stack - 0x2d0 | stack - 0x458
  let mut v60: u64; // q0 | stack - 0x2c8 | stack - 0x450
  let mut v61: u64; // d1 | stack - 0x2c0 | stack - 0x448
  let mut v62: u64; // q1 | stack - 0x2b8 | stack - 0x440
  let mut v63: [u8; 16]; // q1 | stack - 0x2b0 | stack - 0x438
  let mut v64: [u8; 16]; // q0 | stack - 0x2a0 | stack - 0x428
  let mut v65: u64; // d1 | stack - 0x290 | stack - 0x418
  let mut v66: u64; // q1 | stack - 0x288 | stack - 0x410
  let mut v67: u64; // d0 | stack - 0x280 | stack - 0x408
  let mut v68: u64; // q0 | stack - 0x278 | stack - 0x400
  let mut v69: u64; // d0 | stack - 0x270 | stack - 0x3f8
  let mut v70: u64; // q0 | stack - 0x268 | stack - 0x3f0
  let mut v71: u64; // d1 | stack - 0x260 | stack - 0x3e8
  let mut v72: u64; // q1 | stack - 0x258 | stack - 0x3e0
  let mut v73: u64; // d1 | stack - 0x250 | stack - 0x3d8
  let mut v74: u64; // q1 | stack - 0x248 | stack - 0x3d0
  let mut v75: u64; // d0 | stack - 0x240 | stack - 0x3c8
  let mut v76: u64; // q0 | stack - 0x238 | stack - 0x3c0
  let mut v77: u64; // d0 | stack - 0x230 | stack - 0x3b8
  let mut v78: u64; // q0 | stack - 0x228 | stack - 0x3b0
  let mut v79: u64; // d1 | stack - 0x220 | stack - 0x3a8
  let mut v80: u64; // q1 | stack - 0x218 | stack - 0x3a0
  let mut v81: u64; // d1 | stack - 0x210 | stack - 0x398
  let mut v82: u64; // q1 | stack - 0x208 | stack - 0x390
  let mut v83: u64; // d0 | stack - 0x200 | stack - 0x388
  let mut v84: u64; // q0 | stack - 0x1f8 | stack - 0x380
  let mut v85: u64; // stack - 0x1f0 | stack - 0x378 | x8
  let mut v86: *mut i64; // d1 | stack - 0x318 | stack - 0x370
  let mut v87: i64; // q1 | stack - 0x310 | stack - 0x368
  let mut v88: i64; // d0 | stack - 0x308 | stack - 0x360
  let mut v89: i64; // q0 | stack - 0x358
  let mut v90: *mut i64; // d0 | d1 | stack - 0x2f8 | stack - 0x350
  let mut v91: i64; // q0 | q1 | stack - 0x2f0 | stack - 0x348
  let mut v92: i64; // d1 | d2 | stack - 0x2e8 | stack - 0x340
  let mut v93: i64; // q1 | q2 | stack - 0x2e0 | stack - 0x338
  let mut v94: i64; // stack - 0x2d8 | stack - 0x330 | x8 | x9
  let mut v95: i64; // d0 | q1 | stack - 0x310 | stack - 0x368
  let mut v96: i64; // d0 | q0 | stack - 0x308 | stack - 0x360
  let mut v97: i64; // q0 | stack - 0x300 | stack - 0x320 | stack - 0x358 | stack - 0x550 | stack - 0x80 | stack - 0xa0 | x22 | x26 | x8 | x9
  let mut v98: *mut i64; // d0 | d1 | stack - 0x2f8 | stack - 0x318 | stack - 0x350 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x1 | x10 | x21 | x23 | x27 | x9
  let mut v99: i64; // d0 | q0 | q1 | stack - 0x2f0 | stack - 0x348
  let mut v100: i64; // d1 | d2 | q0 | stack - 0x2e8 | stack - 0x340
  let mut v101: i64; // d1 | q1 | q2 | stack - 0x2e0 | stack - 0x338
  let mut v102: i64; // q1 | stack - 0x2d8 | stack - 0x330 | x8
  let mut v103: u64; // q0 | stack - 0x2c8
  let mut v104: u64; // d1 | stack - 0x2c0
  let mut v105: u64; // q1 | stack - 0x2b8
  let mut v106: [u8; 16]; // q1 | stack - 0x2b0
  let mut v107: [u8; 16]; // q0 | stack - 0x2a0
  let mut v108: u64; // d1 | stack - 0x290
  let mut v109: u64; // q1 | stack - 0x288
  let mut v110: u64; // d0 | stack - 0x280
  let mut v111: u64; // q0 | stack - 0x278
  let mut v112: u64; // d0 | stack - 0x270
  let mut v113: u64; // q0 | stack - 0x268
  let mut v114: u64; // d1 | stack - 0x260
  let mut v115: u64; // q1 | stack - 0x258
  let mut v116: u64; // d1 | stack - 0x250
  let mut v117: u64; // q1 | stack - 0x248
  let mut v118: u64; // d0 | stack - 0x240
  let mut v119: u64; // q0 | stack - 0x238
  let mut v120: u64; // d0 | stack - 0x230
  let mut v121: u64; // q0 | stack - 0x228
  let mut v122: u64; // d1 | stack - 0x220
  let mut v123: u64; // q1 | stack - 0x218
  let mut v124: u64; // d1 | stack - 0x210
  let mut v125: u64; // q1 | stack - 0x208
  let mut v126: u64; // d0 | stack - 0x200
  let mut v127: u64; // q0 | stack - 0x1f8
  let mut v128: u64; // stack - 0x1f0 | x8
  let mut v129: u32; // stack - 0x9c
  let mut v130: *mut i64; // d0 | stack - 0x2f8 | stack - 0x318 | stack - 0x4d8 | stack - 0x500 | stack - 0x558 | stack - 0x598 | stack - 0x78 | stack - 0x98 | x0 | x10 | x19 | x23 | x26 | x27 | x9
  let mut v131: i64; // q0 | stack - 0x4f8 | stack - 0x5a0 | stack - 0x90 | x10 | x27 | x8
  let mut v132: i64; // stack - 0x588 | stack - 0x88 | x8
  let mut v133: *mut u64; // stack - 0x300 | stack - 0x320 | stack - 0x550 | stack - 0x578 | stack - 0x80 | stack - 0xa0 | x22 | x24 | x26 | x8 | x9
  let mut v134: *mut i64; // stack - 0x2f8 | stack - 0x318 | stack - 0x558 | stack - 0x78 | stack - 0x98 | x10 | x19 | x23 | x27
  
  v96 = 0;
  v95 = 0;
  v14 = a1 as *mut u64;
  v15 = a2;
  v97 = a1 as *mut u64;
  v98 = a2;
  __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNvMNtCslNuI3ivjBNK_10acp_client8registryNtB18_13RegistryIndex5parse8RawIndexEB1a_(&mut v13,&mut v14);
  v24 = v130;
  v37 = CONCAT44(v129,v13);
  if v37 == -1 {
    *a0 = -0x7ffffffffffffffb;
    a0[1] = v130 as i64;
    return;
  }
  v30 = v134;
  v11 = v133;
  v39 = v132;
  v38 = v131;
  v21 = 0;
  v40 = 8;
  v41 = 0;
  v23 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v23[2] as *mut u8) != 0x1 { // branch-flip
    v9._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v45 = SUB168(v9._0_16_,8);
    v44 = SUB168(v9._0_16_,0);
    v23[1] = v45;
    *(&mut v23[2] as *mut u8) = 1;
  }
  else {
    v44 = *v23;
    v45 = v23[1];
  }
  *v23 = v44 + 1;
  v17._0_16_ = dat_1096f24c8;
  v42 = dat_1096f24d8;
  v43 = dat_1096f24e0;
  if v30 != core::ptr::null_mut__ {
    v26 = v30 as i64 * 0x10;
    v23 = &mut v11[3];
    v32 = v11;
    loop {
      v26 -= 0x10;
      v33 = &mut v32[2];
      v3 = *v32 as *mut u64;
      v31 = v32[1] as *mut i64;
      v95 = 0;
      v96 = 0;
      v14 = v3;
      v15 = v31;
      v97 = v3;
      v98 = v31;
      __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadINtNtNtNtCshxvaOLs88l5_5alloc11collections5btree3map8BTreeMapNtNtB1c_6string6StringRNtNtB4_3raw8RawValueEECslNuI3ivjBNK_10acp_client(&mut v13,&mut v14);
      if v13 & 1 != 0 { // branch-flip
        v35 = v130;
        if *v130 != 1 { // branch-flip
          if (*v130 == 0 && (v130[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
          }
        }
        else {
          v28 = v130[1] & 3;
          if 2 <= v28 - 2 && v28 != 0 {
            v15 = (v130[1] - 1) as *mut i64;
            v14 = CONCAT71(v14._1_7_,3) as i64;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v15);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,0x28,8);
      }
      else {
        v16 = v130;
        v46 = v131;
        v47 = v132;
        if v130 != core::ptr::null_mut__ {
          v35 = v130;
          v36 = v131;
          loop {
            v5 = *((v35 as i64 + 0x1c2) as *mut u16);
            v34 = v5 as u64 * 0x18;
            v28 = 0xffffffffffffffff;
            v27 = &mut v35[0x17];
            v12 = &mut v35[-1];
            loop {
              v29 = v12;
              v4 = v5 as u64;
              if v34 == 0 {
                /* kuna: unstructured goto to label_103649a60 */ panic!("kuna: unstructured goto to label_103649a60");
              }
              v2 = &mut v27[3];
              v4 = v27[2];
              v6 = 2 - v4;
              if 3 <= v4 || v6 == 0 {
                v4 = 2;
              }
              v22 = memcmp(_idNpmDistributionpackageargsenv_,v27[1] as *mut (),v4);
              if v22 != 0 {
                v6 = v22 as i64;
              }
              v1 = 0 < v6;
              if v6 <= -1 {
                v1 = 0xff;
              }
              v12 = &mut v29[2];
              v28 += 1;
              v34 -= 0x18;
              v27 = v2;
              if !(v1 == 0x1) {
                break;
              }
            }
            v4 = v28;
            if v1 == b'\0' {
              break;
            }
// label_103649a60:
            if v36 == 0 {
              /* kuna: unstructured goto to label_103649b98 */ panic!("kuna: unstructured goto to label_103649b98");
            }
            v35 = v35[v4 + 0x39] as *mut i64;
            v36 -= 1;
          }
          v14 = v29[1] as i64;
          v15 = *v12 as *mut i64;
          v95 = 0;
          v96 = 0;
          v97 = v14;
          v98 = v15;
          __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCshxvaOLs88l5_5alloc6string6StringECslNuI3ivjBNK_10acp_client(&mut v13,&mut v14);
          v35 = v130;
          if CONCAT44(v129,v13) != -1 { // branch-flip
            v36 = CONCAT44(v129,v13);
            v10._8_8_ = v130 as u64;
            v10._0_8_ = v36;
            v48 = v131;
            if (v131 == 10 && (s_107eb75ec._372_8_ == *v130 && s_107eb75ec._380_2_ == *(&mut v130[1] as *mut i16))) {
              __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,v10);
              if __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE6insertCslNuI3ivjBNK_10acp_client(v17,&mut v14) & 1 != 0 { // branch-flip
                *(&mut a0[1] as *mut [u8; 16]) = v10._0_16_;
                a0[3] = v48;
                *a0 = -0x7ffffffffffffff5;
              }
              else {
                v129 = ((v3 as u64) >> 0x20) as u32;
                v13 = v3 as u32;
                v131 = 0;
                v132 = 0;
                v130 = v31;
                v133 = v3;
                v134 = v31;
                __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read7StrReadNtNtCslNuI3ivjBNK_10acp_client8registry13RegistryAgentEB17_(&mut v14,&mut v13);
                v36 = v14 as i64;
                if v14 != 0xffffffffffffffff as *mut u64 { // branch-flip
                  v27 = v98;
                  v12 = v15;
                  v49 = v95;
                  v50 = v96;
                  v51 = v97 as i64;
                  v55 = v99;
                  v56 = v100;
                  v57 = v101;
                  v58 = v102;
                  v65 = v108;
                  v66 = v109;
                  v67 = v110;
                  v68 = v111;
                  v73 = v116;
                  v74 = v117;
                  v75 = v118;
                  v76 = v119;
                  v69 = v112;
                  v70 = v113;
                  v71 = v114;
                  v72 = v115;
                  v85 = v128;
                  v81 = v124;
                  v82 = v125;
                  v83 = v126;
                  v84 = v127;
                  v77 = v120;
                  v78 = v121;
                  v79 = v122;
                  v80 = v123;
                  v59 = v20;
                  v60 = v103;
                  v61 = v104;
                  v62 = v105;
                  v63._0_16_ = v106._0_16_;
                  v64._0_16_ = v107._0_16_;
                  if v10._0_8_ != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v10._0_8_,1);
                  }
                  v8._8_8_ = v50;
                  v8._0_8_ = v49;
                  v53 = v51;
                  v18 = v36;
                  v52 = v12;
                  v54 = v27;
                  __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(&mut v14,&mut v18);
                  v36 = v14 as i64;
                  v90 = v98;
                  v91 = v99;
                  v92 = v100;
                  v93 = v101;
                  v94 = v102;
                  v86 = v15;
                  v87 = v95;
                  v88 = v96;
                  v89 = v97 as i64;
                  if v14 != 0xffffffffffffffff as *mut u64 {
                    memcpy(v19,&mut v20,0x118);
                    v34 = v41;
                    if v41 == v21 {
                      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionE8grow_oneBQ_(&mut v21);
                    }
                    v35 = (v40 + v34 * 0x168) as *mut i64;
                    *v35 = v36;
                    v35[3] = v88;
                    v35[4] = v89;
                    v35[5] = v90 as i64;
                    v35[6] = v91;
                    v35[7] = v92;
                    v35[8] = v93;
                    v35[9] = v94;
                    v35[1] = v86 as i64;
                    v35[2] = v87;
                    memcpy(&mut v35[10],v19,0x118);
                    v41 = v34 + 1;
                    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v16);
                    /* kuna: unstructured goto to label_103649d68 */ panic!("kuna: unstructured goto to label_103649d68");
                  }
                  a0[4] = v98 as i64;
                  a0[5] = v99;
                  a0[6] = v100;
                  a0[7] = v101;
                  a0[8] = v102;
                  v9._8_8_ = v97 as u64;
                  v9._0_8_ = v96;
                  *a0 = v15 as i64;
                  a0[1] = v95;
                  *(&mut a0[2] as *mut [u8; 16]) = v9._0_16_;
                }
                else {
                  *(&mut a0[1] as *mut [u8; 16]) = v10._0_16_;
                  *a0 = -0x7ffffffffffffff8;
                  a0[3] = v48;
                  a0[4] = v15 as i64;
                }
              }
              __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v16);
              if v31 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v31,1);
              }
              if &mut v11[v30 as i64 * 2] != v33 {
                v26 >>= 4;
                loop {
                  if *v23 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[-1],*v23,1);
                  }
                  v23 = &mut v23[2];
                  v26 -= 1;
                  if !(v26 != 0) {
                    break;
                  }
                }
              }
              if v39 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v39 << 4,8);
              }
              v25 = v17._8_8_;
              if v17._8_8_ != 0 {
                if v43 != 0 {
                  v23 = (v17._0_8_ + 8) as *mut i64;
                  v38 = *(v17._0_8_ as *mut i64);
                  v26 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
                  v30 = v17._0_8_ as *mut i64;
                  v38 = v43;
                  loop {
                    while v26 == 0 {
                      v31 = &mut v23[1];
                      v39 = *v23;
                      v30 = &mut v30[-0x18];
                      v26 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
                      v23 = v31;
                    }
                    v28 = (v26 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v26 >> 7 & 0xff00ff00ff00ff) << 8;
                    v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
                    v22 = ((LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3) as i32;
                    if v30[-v22 as i64 * 3 + -3] != 0 {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v30[-v22 as i64 * 3 + -2],v30[-v22 as i64 * 3 + -3],1);
                    }
                    v26 = v26 - 1 & v26;
                    v38 -= 1;
                    if !(v38 != 0) {
                      break;
                    }
                  }
                }
                v38 = v25 * 0x19 + 0x21;
                if v38 != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17._0_8_ + v25 * -0x18 + -0x18,v38,8);
                }
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCslNuI3ivjBNK_10acp_client9allowlist15AgentDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropBJ_(&mut v21);
              if v21 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v21 * 0x168,8);
              }
              if v37 == 0 {
                return;
              }
              v25 = 1;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v37,v25); // return-dupe
              return;
            }
            if v36 == 0 {
              /* kuna: unstructured goto to label_103649b98 */ panic!("kuna: unstructured goto to label_103649b98");
            }
            v25 = 1;
          }
          else {
            if *v130 != 1 { // branch-flip
              if (*v130 == 0 && (v130[2] != 0)) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130[1],v130[2],1);
              }
            }
            else {
              v28 = v130[1] & 3;
              if 2 <= v28 - 2 && v28 != 0 {
                v15 = (v130[1] - 1) as *mut i64;
                v14 = CONCAT71(v14._1_7_,3) as i64;
                __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v15);
              }
            }
            v36 = 0x28;
            v25 = 8;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v36,v25);
        }
// label_103649b98:
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringRNtNtCsiplOEWqr4uH_10serde_json3raw8RawValueENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v16);
      }
// label_103649d68:
      if v31 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v31,1);
      }
      v23 = &mut v23[2];
      v32 = v33;
      if !(v33 != &mut v11[v30 as i64 * 2]) {
        break;
      }
    }
  }
  if v39 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v39 << 4,8);
  }
  v7._8_8_ = v40;
  v7._0_8_ = v21;
  *(&mut a0[4] as *mut [u8; 16]) = v7._0_16_;
  a0[6] = v41;
  a0[2] = v24 as i64;
  a0[3] = v38;
  *a0 = -1;
  a0[1] = v37;
  v25 = v17._8_8_;
  if v17._8_8_ == 0 {
    return;
  }
  if v43 != 0 {
    v30 = (v17._0_8_ + 8) as *mut i64;
    v37 = *(v17._0_8_ as *mut i64);
    v26 = CONCAT17(-(0 <= v37),CONCAT16(-(b'\0' <= (((v37 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v37 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v37 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v37 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v37 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v37 as u64) >> 8) as u8)),-(b'\0' <= (v37 as u8))))))))) & 0x8080808080808080;
    v24 = v17._0_8_ as *mut i64;
    v37 = v43;
    loop {
      while v26 == 0 {
        v23 = &mut v30[1];
        v38 = *v30;
        v24 = &mut v24[-0x18];
        v26 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
        v30 = v23;
      }
      v28 = (v26 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v26 >> 7 & 0xff00ff00ff00ff) << 8;
      v28 = (v28 & 0xffff0000ffff0000) >> 0x10 | (v28 & 0xffff0000ffff) << 0x10;
      v22 = ((LZCOUNT(v28 >> 0x20 | v28 << 0x20) as u64) >> 3) as i32;
      if v24[-v22 as i64 * 3 + -3] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24[-v22 as i64 * 3 + -2],v24[-v22 as i64 * 3 + -3],1);
      }
      v26 = v26 - 1 & v26;
      v37 -= 1;
      if !(v37 != 0) {
        break;
      }
    }
  }
  v37 = v25 * 0x19 + 0x21;
  if v37 == 0 {
    return;
  }
  v24 = (v17._0_8_ + v25 * -0x18 + -0x18) as *mut i64;
  v25 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v37,v25);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364a07c; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_13Installations13finish_update
// Demangled: <acp_client::agent_installation::Installations>::finish_update
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_13Installations13finish_update(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut (), mut a4: u64, mut a5: u64) // return-dupe x2
{
  let mut v1: *mut *mut i64; // x0 | x24
  let mut v2: *mut i64; // q1 | stack - 0x320 | stack - 0x348 | stack - 0x458 | x25 | x8 | x9
  let mut v3: u64; // x9
  let mut v4: u8; // tmp
  let mut v5: [u8; 16]; // d0 | q0 | stack - 0x558 | stack - 0x560
  let mut v6: [u8; 16]; // d1 | q1 | q2 | stack - 0x548 | stack - 0x550
  let mut v7: [u8; 16]; // d1 | q1 | stack - 0x538 | stack - 0x540
  let mut v8: [u8; 16]; // d1 | q1 | q3 | stack - 0x508 | stack - 0x510
  let mut v9: [u8; 16]; // q0 | stack - 0x470
  let mut v10: [u8; 16]; // d0 | d1 | q0 | stack - 0x330 | stack - 0x338 | stack - 0x5b0 | stack - 0x5b8 | stack - 0x6d8 | stack - 0x6e0
  let mut v11: [u8; 16]; // q0 | stack - 0x80 | stack - 0x88 | x1:x0
  let mut v12: i64; // d0 | d1 | ram 0x1096f24c8 | stack - 0x298 | stack - 0x678 | stack - 0x6e0 | stack - 0xb8 | x9
  let mut v13: i64; // q0 | q1 | ram 0x1096f24d0 | stack - 0x290 | stack - 0x670 | stack - 0x6e8 | stack - 0xb0 | x8
  let mut v14: *mut *mut i64; // stack - 0x2c0 | x24
  let mut v15: u64; // stack - 0x288 | stack - 0x6f0 | stack - 0xa8 | x8
  let mut v16: *mut i64; // d0 | stack - 0x360 | stack - 0x460 | stack - 0x658 | x21 | x22 | x24 | x26
  let mut v17: *mut i64; // d0 | stack - 0x360 | stack - 0x460 | stack - 0x658 | w8 | x22
  let mut v18: i64; // d0 | stack - 0x260 | x0
  let mut v19: i64; // d0 | stack - 0x168
  let mut v20: *mut i64; // d1 | q1 | stack - 0x348 | stack - 0x448 | x0 | x21 | x25
  let mut v21: i64; // q1 | stack - 0x150
  let mut v22: i64; // d1 | q0 | q2 | stack - 0x330 | stack - 0x430 | stack - 0x5b0 | stack - 0x6d8
  let mut v23: i64; // d1 | q1 | stack - 0x2d0 | stack - 0x3d0
  let mut v24: i64; // d2 | q1 | stack - 0x2c8 | stack - 0x3c8
  let mut v25: i64; // d0 | q1 | stack - 0x2a8 | stack - 0x3a8
  let mut v26: i64; // d0 | q0 | stack - 0x2a0 | stack - 0x3a0
  let mut v27: i64; // d1 | stack - 0x138
  let mut v28: i64; // d1 | q0 | stack - 0x318 | stack - 0x418
  let mut v29: i64; // q2 | stack - 0x120
  let mut v30: i64; // d0 | q2 | stack - 0x300 | stack - 0x400
  let mut v31: i64; // q2 | stack - 0x5c8
  let mut v32: i64; // d0 | stack - 0x5c0
  let mut v33: u64; // d0 | stack - 0x88 | stack - 0xa0
  let mut v34: *mut i64; // d1 | q1 | stack - 0x348 | stack - 0x448
  let mut v35: i64; // d0 | d3 | q0 | stack - 0x2b8 | stack - 0x338 | stack - 0x5b8 | stack - 0x6e0 | stack - 0x718 | stack - 0xd8 | tmp_ldxn | x0 | x1 | x26 | x8 | x9
  let mut v36: *mut i64; // stack - 0x358 | x0 | x22 | x25 | x27 | x8
  let mut v37: *mut (); // x0
  let mut v38: i64; // d0 | d1 | q1 | ram 0x1096f24d8 | stack - 0x1d0 | stack - 0x668 | stack - 0x6f8 | stack - 0xf0 | x0 | x9
  let mut v39: i64; // d2 | q0 | q1 | ram 0x1096f24e0 | stack - 0x1c8 | stack - 0x660 | stack - 0x700 | stack - 0xe8 | x0 | x8
  let mut v40: u64; // stack - 0x708 | stack - 0xc8 | x0 | x9
  let mut v41: u64; // stack - 0x710 | stack - 0xc0 | x0 | x8
  let mut v42: *mut i64; // d1 | stack - 0x348 | x0 | x21
  let mut v43: *mut i64; // q1 | stack - 0x340 | x0 | x23
  let mut v44: *mut *mut i64; // stack - 0x2c0 | stack - 0x2e0 | x0 | x24
  let mut v45: *mut u64; // x0 | x21
  let mut v46: i64; // d1 | q0 | q3 | stack - 0x2b0 | stack - 0x330 | stack - 0x5b0 | stack - 0x6d8 | stack - 0x720 | stack - 0xd0 | x1 | x27 | x8
  let mut v47: u64; // d0 | x10
  let mut v48: u64; // d0 | x11 | x12
  let mut v49: *mut i64; // d0 | stack - 0x108 | stack - 0x268 | stack - 0x2d8 | stack - 0x360 | stack - 0x460 | stack - 0x658 | stack - 0xf8 | x22 | x23 | x24 | x26
  let mut v50: *mut i64; // q1 | stack - 0x108 | stack - 0x268 | stack - 0x2d8 | stack - 0x350 | stack - 0x368 | stack - 0xf8 | x19 | x22 | x23
  let mut v51: u64; // x27
  let mut v52: i64; // d0 | x27
  let mut v53: *mut i64; // x28
  let mut v54: u8; // wzr
  let mut v55: i64; // d0 | stack - 0x100 | x0 | x11 | x26
  let mut v56: *mut i64; // d1 | q0 | q1 | stack - 0x328 | stack - 0x358 | stack - 0x360 | stack - 0x5a8 | x21 | x25 | x26 | x27
  let mut v57: [u8; 12]; // w1:x0
  let mut v58: i64; // d0 | stack - 0x6c8
  let mut v59: i64; // q0 | stack - 0x6c0
  let mut v60: i64; // d1 | stack - 0x6b8
  let mut v61: i64; // q1 | stack - 0x6b0
  let mut v62: i64; // d1 | stack - 0x6a8
  let mut v63: i64; // q1 | stack - 0x6a0
  let mut v64: i64; // d0 | stack - 0x698
  let mut v65: i64; // q0 | stack - 0x690
  let mut v66: i64; // d0 | stack - 0x688
  let mut v67: i64; // q0 | stack - 0x680
  let mut v68: i64; // d0 | q0 | stack - 0x338 | stack - 0x5b8 | stack - 0x6e0
  let mut v69: i64; // d1 | q0 | stack - 0x330 | stack - 0x5b0 | stack - 0x6d8
  let mut v70: *mut i64; // d1 | q1 | stack - 0x328 | stack - 0x5a8 | x26
  let mut v71: i64; // d3 | stack - 0x5a0
  let mut v72: i64; // q3 | stack - 0x598
  let mut v73: i64; // d2 | stack - 0x590
  let mut v74: i64; // q2 | stack - 0x588
  let mut v75: i64; // d0 | stack - 0x580
  let mut v76: i64; // q0 | stack - 0x578
  let mut v77: i64; // d1 | stack - 0x570
  let mut v78: i64; // q1 | stack - 0x568
  let mut v79: i64; // d0 | stack - 0x560
  let mut v80: i64; // q0 | stack - 0x558
  let mut v81: i64; // d1 | stack - 0x550
  let mut v82: i64; // q1 | stack - 0x548
  let mut v83: i64; // d1 | stack - 0x540
  let mut v84: i64; // q1 | stack - 0x538
  let mut v85: *mut i64; // d0 | stack - 0x530
  let mut v86: *mut i64; // q0 | stack - 0x528
  let mut v87: *mut i64; // d0 | stack - 0x520
  let mut v88: *mut i64; // q0 | stack - 0x518
  let mut v89: i64; // d1 | stack - 0x510
  let mut v90: i64; // q1 | stack - 0x508
  let mut v91: *mut i64; // d1 | d2 | stack - 0x500
  let mut v92: *mut i64; // q1 | q2 | stack - 0x4f8
  let mut v93: *mut i64; // d0 | stack - 0x4f0
  let mut v94: *mut i64; // q0 | stack - 0x4e8
  let mut v95: *mut i64; // d0 | stack - 0x4e0
  let mut v96: *mut i64; // q0 | stack - 0x4d8
  let mut v97: *mut i64; // d1 | d3 | stack - 0x4d0
  let mut v98: *mut i64; // q1 | q3 | stack - 0x4c8
  let mut v99: *mut i64; // d1 | stack - 0x4c0
  let mut v100: *mut i64; // q1 | stack - 0x4b8
  let mut v101: *mut i64; // d0 | stack - 0x4b0
  let mut v102: *mut i64; // q0 | stack - 0x4a8
  let mut v103: *mut i64; // d0 | stack - 0x4a0
  let mut v104: *mut i64; // q0 | stack - 0x498
  let mut v105: *mut i64; // d1 | d2 | stack - 0x490
  let mut v106: *mut i64; // q1 | q2 | stack - 0x488
  let mut v107: *mut i64; // d0 | stack - 0x480
  let mut v108: *mut i64; // q0 | stack - 0x478
  let mut v109: *mut i64; // d0 | q0 | stack - 0x358 | stack - 0x458 | x0 | x21 | x9
  let mut v110: *mut i64; // d1 | q0 | stack - 0x350 | stack - 0x450
  let mut v111: *mut i64; // q1 | stack - 0x340 | stack - 0x440
  let mut v112: i64; // d2 | stack - 0x338 | stack - 0x438
  let mut v113: i64; // q2 | stack - 0x330 | stack - 0x430
  let mut v114: *mut i64; // d0 | stack - 0x328 | stack - 0x428
  let mut v115: *mut i64; // d0 | q0 | stack - 0x320 | stack - 0x420
  let mut v116: i64; // d1 | q0 | stack - 0x318 | stack - 0x418
  let mut v117: i64; // d1 | q1 | stack - 0x310 | stack - 0x410
  let mut v118: i64; // d2 | q1 | stack - 0x308 | stack - 0x408
  let mut v119: i64; // d0 | q2 | stack - 0x300 | stack - 0x400
  let mut v120: i64; // d3 | q0 | stack - 0x2f8 | stack - 0x3f8
  let mut v121: i64; // d1 | q3 | stack - 0x2f0 | stack - 0x3f0
  let mut v122: i64; // d0 | q1 | stack - 0x2e8 | stack - 0x3e8
  let mut v123: *mut *mut i64; // d0 | q0 | stack - 0x2e0 | stack - 0x3e0
  let mut v124: *mut i64; // d1 | q0 | stack - 0x2d8 | stack - 0x3d8
  let mut v125: i64; // d1 | q1 | stack - 0x2d0 | stack - 0x3d0
  let mut v126: i64; // d2 | q1 | stack - 0x2c8 | stack - 0x3c8
  let mut v127: *mut *mut i64; // d0 | q2 | stack - 0x2c0 | stack - 0x3c0
  let mut v128: i64; // d3 | q0 | stack - 0x2b8 | stack - 0x3b8
  let mut v129: i64; // d1 | q3 | stack - 0x2b0 | stack - 0x3b0
  let mut v130: i64; // d0 | q1 | stack - 0x2a8 | stack - 0x3a8
  let mut v131: i64; // d0 | q0 | stack - 0x2a0 | stack - 0x3a0
  let mut v132: i64; // d1 | q0 | stack - 0x298 | stack - 0x398
  let mut v133: i64; // d1 | q1 | stack - 0x290 | stack - 0x390
  let mut v134: [u8; 16]; // d0 | q1 | q2 | stack - 0x388
  let mut v135: [u8; 16]; // d1 | q0 | q3 | stack - 0x378
  let mut v136: *mut i64; // q1 | stack - 0x108 | stack - 0x268 | stack - 0x2d8 | stack - 0x368 | stack - 0xf8 | x22 | x23
  let mut v137: *mut i64; // d0 | q0 | stack - 0x358 | stack - 0x458 | x25 | x27
  let mut v138: *mut i64; // d1 | q0 | stack - 0x350 | stack - 0x450 | x19 | x8
  let mut v139: *mut i64; // q1 | stack - 0x340 | stack - 0x440 | x0 | x23
  let mut v140: i64; // d0 | d2 | q0 | stack - 0x338 | stack - 0x438 | stack - 0x5b8 | stack - 0x6e0
  let mut v141: *mut i64; // d0 | d1 | q1 | stack - 0x328 | stack - 0x428 | stack - 0x5a8 | x26
  let mut v142: *mut i64; // d0 | q0 | q1 | stack - 0x320 | stack - 0x420 | stack - 0x458 | x8 | x9
  let mut v143: i64; // d1 | q1 | stack - 0x310 | stack - 0x410
  let mut v144: i64; // d2 | q1 | stack - 0x308 | stack - 0x408
  let mut v145: i64; // d3 | q0 | stack - 0x2f8 | stack - 0x3f8
  let mut v146: i64; // d1 | q3 | stack - 0x2f0 | stack - 0x3f0
  let mut v147: i64; // d0 | q1 | stack - 0x2e8 | stack - 0x3e8
  let mut v148: *mut *mut i64; // d0 | q0 | stack - 0x2e0 | stack - 0x3e0 | x0 | x24
  let mut v149: *mut i64; // d1 | q0 | stack - 0x108 | stack - 0x2d8 | stack - 0x3d8 | stack - 0xf8 | x22 | x23
  let mut v150: *mut *mut i64; // d0 | q2 | stack - 0x2c0 | stack - 0x3c0 | x24
  let mut v151: i64; // d3 | q0 | stack - 0x2b8 | stack - 0x3b8 | stack - 0x718 | stack - 0xd8 | x26 | x9
  let mut v152: i64; // d1 | q3 | stack - 0x2b0 | stack - 0x3b0 | stack - 0x720 | stack - 0xd0 | x27 | x8
  let mut v153: i64; // d1 | q0 | stack - 0x298 | stack - 0x398 | stack - 0x6e0 | stack - 0xb8 | x9
  let mut v154: i64; // d1 | q1 | stack - 0x290 | stack - 0x390 | stack - 0x6e8 | stack - 0xb0 | x8
  let mut v155: u64; // q1 | stack - 0x288 | stack - 0x388 | stack - 0x6f0 | stack - 0xa8 | x8
  let mut v156: i64; // d0 | stack - 0x280 | stack - 0x380 | x1
  let mut v157: u64; // q0 | stack - 0x278 | stack - 0x378
  let mut v158: i64; // d1 | stack - 0x270 | stack - 0x370 | x8
  let mut v159: *mut i64; // q1 | stack - 0x268 | stack - 0x368 | x22 | x23
  let mut v160: u32; // stack - 0x258 | w1
  let mut v161: u32; // stack - 0x254
  let mut v162: i64; // d0 | stack - 0x250
  let mut v163: i64; // d0 | q0 | stack - 0x168 | stack - 0x248
  let mut v164: i64; // d0 | q0 | stack - 0x160 | stack - 0x240
  let mut v165: i64; // d1 | q0 | stack - 0x158 | stack - 0x238
  let mut v166: i64; // d0 | q1 | stack - 0x150 | stack - 0x230
  let mut v167: i64; // d0 | q0 | stack - 0x148 | stack - 0x228
  let mut v168: i64; // d0 | q0 | stack - 0x140 | stack - 0x220
  let mut v169: i64; // d1 | q0 | stack - 0x138 | stack - 0x218
  let mut v170: i64; // d0 | q1 | stack - 0x130 | stack - 0x210
  let mut v171: i64; // d2 | q0 | stack - 0x128 | stack - 0x208
  let mut v172: i64; // d0 | q2 | stack - 0x120 | stack - 0x200
  let mut v173: i64; // d3 | q0 | stack - 0x118 | stack - 0x1f8
  let mut v174: i64; // d0 | q3 | stack - 0x110 | stack - 0x1f0
  let mut v175: *mut i64; // d0 | q0 | stack - 0x108 | stack - 0x1e8 | stack - 0x2d8 | stack - 0xf8 | x22 | x23
  let mut v176: i64; // d0 | q0 | stack - 0x100 | stack - 0x1e0 | x0 | x26
  let mut v177: *mut i64; // d1 | q0 | stack - 0x108 | stack - 0x1d8 | stack - 0x2d8 | stack - 0xf8 | x22 | x23
  let mut v178: i64; // d0 | q1 | stack - 0x1d0 | stack - 0x6f8 | stack - 0xf0 | x0 | x9
  let mut v179: i64; // d2 | q0 | stack - 0x1c8 | stack - 0x700 | stack - 0xe8 | x0 | x8
  let mut v180: *mut *mut i64; // d0 | q2 | stack - 0x1c0 | stack - 0x2c0 | stack - 0xe0 | x24
  let mut v181: i64; // d3 | q0 | stack - 0x1b8 | stack - 0x2b8 | stack - 0x718 | stack - 0xd8 | x26 | x9
  let mut v182: i64; // d0 | q3 | stack - 0x1b0 | stack - 0x2b0 | stack - 0x720 | stack - 0xd0 | x27 | x8
  let mut v183: [u8; 16]; // d0 | q0 | stack - 0x1a8 | stack - 0x708 | stack - 0x710 | stack - 0xc0 | stack - 0xc8 | x0 | x8 | x9
  let mut v184: [u8; 16]; // d0 | q0 | q1 | stack - 0x198 | stack - 0x290 | stack - 0x298 | stack - 0x6e0 | stack - 0x6e8 | stack - 0xb0 | stack - 0xb8 | x8 | x9
  let mut v185: [u8; 16]; // d0 | q0 | q2 | stack - 0x188 | stack - 0x288 | stack - 0x6f0 | stack - 0x88 | stack - 0xa0 | stack - 0xa8 | x8
  let mut v186: [u8; 16]; // q0 | q3 | stack - 0x178 | stack - 0x78 | stack - 0x80 | stack - 0x90 | stack - 0x98 | x8
  let mut v187: i64; // q0 | stack - 0x160
  let mut v188: i64; // d1 | stack - 0x158
  let mut v189: i64; // d0 | stack - 0x148
  let mut v190: i64; // q0 | stack - 0x140
  let mut v191: i64; // q1 | stack - 0x130
  let mut v192: i64; // d2 | stack - 0x128
  let mut v193: i64; // d3 | stack - 0x118
  let mut v194: i64; // q3 | stack - 0x110
  let mut v195: *mut i64; // d0 | stack - 0x108 | stack - 0x2d8 | stack - 0xf8 | x22 | x23
  let mut v196: i64; // q0 | stack - 0x100 | x0 | x26
  let mut v197: *mut i64; // d1 | stack - 0x108 | stack - 0x2d8 | stack - 0xf8 | x22 | x23
  let mut v198: i64; // q1 | stack - 0x1d0 | stack - 0x6f8 | stack - 0xf0 | x0 | x9
  let mut v199: i64; // d2 | stack - 0x1c8 | stack - 0x700 | stack - 0xe8 | x0 | x8
  let mut v200: *mut *mut i64; // q2 | stack - 0x1c0 | stack - 0x2c0 | stack - 0xe0 | x24
  let mut v201: i64; // d3 | stack - 0x2b8 | stack - 0x718 | stack - 0xd8 | x26 | x9
  let mut v202: i64; // q3 | stack - 0x2b0 | stack - 0x720 | stack - 0xd0 | x27 | x8
  let mut v203: u64; // stack - 0x708 | stack - 0xc8 | x0 | x9
  let mut v204: u64; // stack - 0x710 | stack - 0xc0 | x0 | x8
  let mut v205: i64; // stack - 0x298 | stack - 0x6e0 | stack - 0xb8 | x9
  let mut v206: i64; // stack - 0x290 | stack - 0x6e8 | stack - 0xb0 | x8
  let mut v207: u64; // stack - 0x288 | stack - 0x6f0 | stack - 0xa8 | x8
  let mut v208: u64; // d0 | stack - 0x88 | stack - 0xa0
  let mut v209: u64; // q0 | stack - 0x80 | stack - 0x98
  let mut v210: u64; // stack - 0x78 | stack - 0x90 | x8
  let mut v211: u64; // q0 | stack - 0x80 | stack - 0x98
  let mut v212: u64; // stack - 0x78 | stack - 0x90 | x8
  
  v53 = *a0 as *mut i64;
  if *(&mut v53[9] as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v53[9],a1,0xffffffff);
  }
  else {
    *(&mut v53[9] as *mut u8) = 0x1;
  }
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapReNtNtCslNuI3ivjBNK_10acp_client18agent_installation18AgentInstallationsNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB15_(&mut v16,&mut v53[10],a1,a2);
  v49 = v16;
  if v16 != core::ptr::null_mut__ { // branch-flip
    v2 = v20;
    v50 = v138;
    v56 = v137;
    v36 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v36[2] as *mut u8) != 0x1 { // branch-flip
      v11._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v46 = SUB168(v11._0_16_,8);
      v35 = SUB168(v11._0_16_,0);
      v36[1] = v46;
      *(&mut v36[2] as *mut u8) = 1;
    }
    else {
      v35 = *v36;
      v46 = v36[1];
    }
    *v36 = v35 + 1;
    v39 = dat_1096f24e0;
    v38 = dat_1096f24d8;
    v13 = dat_1096f24d0;
    v12 = dat_1096f24c8;
    v36 = *v50 as *mut i64;
    v3 = v50[1];
    v47 = v3 & v2 as u64;
    v55 = *((v36 as i64 + v47) as *mut i64);
    v48 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
    if v48 == 0 {
      v55 = 8;
      loop {
        v47 = v47 + v55 & v3;
        v52 = *((v36 as i64 + v47) as *mut i64);
        v48 = CONCAT17(-(v52 < 0),CONCAT16(-((((v52 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v52 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v52 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v52 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v52 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v52 as u64) >> 8) as u8) < b'\0'),-((v52 as u8) < b'\0'))))))));
        v55 += 8;
        if !(v48 == 0) {
          break;
        }
      }
    }
    v48 = (v48 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v48 & 0x5555555555555555) << 1;
    v48 = (v48 & 0xcccccccccccccccc) >> 2 | (v48 & 0x3333333333333333) << 2;
    v48 = (v48 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v48 & 0xf0f0f0f0f0f0f0f) << 4;
    v48 = (v48 & 0xff00ff00ff00ff00) >> 8 | (v48 & 0xff00ff00ff00ff) << 8;
    v48 = (v48 & 0xffff0000ffff0000) >> 0x10 | (v48 & 0xffff0000ffff) << 0x10;
    v47 = v47 + ((LZCOUNT(v48 >> 0x20 | v48 << 0x20) as u64) >> 3) & v3;
    v48 = *((v36 as i64 + v47) as *mut u8) as u64;
    if b'\0' <= *((v36 as i64 + v47) as *mut u8) {
      v55 = *v36;
      v47 = CONCAT17(-(v55 < 0),CONCAT16(-((((v55 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v55 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v55 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v55 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v55 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v55 as u64) >> 8) as u8) < b'\0'),-((v55 as u8) < b'\0'))))))));
      v47 = (v47 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v47 & 0x5555555555555555) << 1;
      v47 = (v47 & 0xcccccccccccccccc) >> 2 | (v47 & 0x3333333333333333) << 2;
      v47 = (v47 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v47 & 0xf0f0f0f0f0f0f0f) << 4;
      v47 = (v47 & 0xff00ff00ff00ff00) >> 8 | (v47 & 0xff00ff00ff00ff) << 8;
      v47 = (v47 & 0xffff0000ffff0000) >> 0x10 | (v47 & 0xffff0000ffff) << 0x10;
      v47 = (LZCOUNT(v47 >> 0x20 | v47 << 0x20) as u64) >> 3;
      v48 = *((v36 as i64 + v47) as *mut u8) as u64;
    }
    v4 = ((v2 as u64) >> 0x38) as u8;
    *((v36 as i64 + v47) as *mut u8) = v4 >> 1;
    *((v36 as i64 + (v47 - 8 & v3) + 8) as *mut u8) = v4 >> 1;
    v50[2] = v50[2] - (v48 & 1);
    v36 = &mut v36[v47 * -99];
    v36[-99] = v49 as i64;
    v36[-0x62] = v56 as i64;
    v36[-0x61] = -1;
    v36[-0x42] = -1;
    v36[-0x23] = -1;
    v36[-0x1a] = -1;
    v36[-0x11] = -1;
    v36[-8] = v66;
    v36[-7] = v67;
    v36[-6] = v12;
    v36[-5] = v13;
    v36[-4] = v38;
    v36[-3] = v39;
    v36[-0x10] = v58;
    v36[-0xf] = v59;
    v36[-0xe] = v60;
    v36[-0xd] = v61;
    v36[-0xc] = v62;
    v36[-0xb] = v63;
    v36[-10] = v64;
    v36[-9] = v65;
    v36[-2] = v35;
    v36[-1] = v46;
    v50[3] = v50[3] + 1;
  }
  else {
    v36 = v137;
  }
  v49 = v36[-0x42] as *mut i64;
  if v49 != 0xffffffffffffffff as *mut i64 && v36[-0x40] == a4 { // branch-flip
    v56 = &mut v36[-0x41];
    v37 = *v56 as *mut ();
    if memcmp(v37,a3,a4) != 0 { // branch-flip
      v49 = 0xfffffffffffffffe as *mut i64;
      if *(&mut v53[9] as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_10364a9d0 */ panic!("kuna: unstructured goto to label_10364a9d0");
      }
      *(&mut v53[9] as *mut u8) = v54;
    }
    else {
      v44 = &mut v17;
      v50 = &mut v36[-0x61];
      v103 = v36[-0x29] as *mut i64;
      v104 = v36[-0x28] as *mut i64;
      v105 = v36[-0x27] as *mut i64;
      v106 = v36[-0x26] as *mut i64;
      v107 = v36[-0x25] as *mut i64;
      v108 = v36[-0x24] as *mut i64;
      v95 = v36[-0x31] as *mut i64;
      v96 = v36[-0x30] as *mut i64;
      v97 = v36[-0x2f] as *mut i64;
      v98 = v36[-0x2e] as *mut i64;
      v99 = v36[-0x2d] as *mut i64;
      v100 = v36[-0x2c] as *mut i64;
      v101 = v36[-0x2b] as *mut i64;
      v102 = v36[-0x2a] as *mut i64;
      v87 = v36[-0x39] as *mut i64;
      v88 = v36[-0x38] as *mut i64;
      v89 = v36[-0x37];
      v90 = v36[-0x36];
      v91 = v36[-0x35] as *mut i64;
      v92 = v36[-0x34] as *mut i64;
      v93 = v36[-0x33] as *mut i64;
      v94 = v36[-0x32] as *mut i64;
      v79 = *v56;
      v80 = v36[-0x40];
      v81 = v36[-0x3f];
      v82 = v36[-0x3e];
      v83 = v36[-0x3d];
      v84 = v36[-0x3c];
      v85 = v36[-0x3b] as *mut i64;
      v86 = v36[-0x3a] as *mut i64;
      v36[-0x42] = -1;
      v32 = v36[-0x2f];
      v68 = v36[-0x2e];
      v69 = v36[-0x2d];
      v70 = v36[-0x2c] as *mut i64;
      v31 = v36[-0x30];
      v75 = v36[-0x27];
      v76 = v36[-0x26];
      v77 = v36[-0x25];
      v78 = v36[-0x24];
      v71 = v36[-0x2b];
      v72 = v36[-0x2a];
      v73 = v36[-0x29];
      v74 = v36[-0x28];
      if a5 & 1 != 0 {
        v109 = *v56 as *mut i64;
        v110 = v36[-0x40] as *mut i64;
        v34 = v36[-0x3f] as *mut i64;
        v111 = v36[-0x3e] as *mut i64;
        v112 = v36[-0x3d];
        v113 = v36[-0x3c];
        v114 = v36[-0x3b] as *mut i64;
        v115 = v36[-0x3a] as *mut i64;
        v116 = v36[-0x39];
        v117 = v36[-0x38];
        v118 = v36[-0x37];
        v119 = v36[-0x36];
        v120 = v36[-0x35];
        v121 = v36[-0x34];
        v122 = v36[-0x33];
        v123 = v36[-0x32] as *mut *mut i64;
        v124 = v36[-0x31] as *mut i64;
        v125 = v36[-0x30];
        v126 = v36[-0x2f];
        v127 = v36[-0x2e] as *mut *mut i64;
        v128 = v36[-0x2d];
        v129 = v36[-0x2c];
        v130 = v36[-0x2b];
        v131 = v36[-0x2a];
        v132 = v36[-0x29];
        v133 = v36[-0x28];
        v134._0_16_ = *(&mut v36[-0x27] as *mut [u8; 16]);
        v135._0_16_ = *(&mut v36[-0x25] as *mut [u8; 16]);
        v155 = v134._0_8_;
        v156 = v134._8_8_;
        v157 = v135._0_8_;
        v158 = v135._8_8_;
        v17 = v49;
        v136 = v50;
        v16 = v49;
        v137 = v109;
        v138 = v110;
        v20 = v34;
        v139 = v111;
        v140 = v112;
        v22 = v113;
        v141 = v114;
        v142 = v115;
        v28 = v116;
        v143 = v117;
        v144 = v118;
        v30 = v119;
        v145 = v120;
        v146 = v121;
        v147 = v122;
        v148 = v123;
        v149 = v124;
        v23 = v125;
        v24 = v126;
        v150 = v127;
        v151 = v128;
        v152 = v129;
        v25 = v130;
        v26 = v131;
        v153 = v132;
        v154 = v133;
        v159 = v50;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,&mut v16);
        v49 = &mut v19;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v19,&mut v20);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut v22);
        v46 = v152;
        v35 = v151;
        v14 = v150;
        v38 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v23);
        v39 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24);
        v15 = v155;
        v13 = v154;
        v12 = v153;
        v40 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25);
        v41 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v27,&mut v28);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,&mut v30);
        v50 = v149;
        v36 = (v149 as i64 * 0x18) as *mut i64;
        if v149 <= (0x555555555555555 as *mut i64) {
          v44 = v148;
          if v36 != core::ptr::null_mut__ { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v51 = 8;
            v55 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v36,8);
            if v55 == 0 {
              /* kuna: unstructured goto to label_10364a498 */ panic!("kuna: unstructured goto to label_10364a498");
            }
            if v50 != core::ptr::null_mut__ {
              v52 = 0;
              v49 = v50;
              loop {
                if v36 as i64 - v52 == 0 {
                  break;
                }
                v49 = (v49 as i64 + -1) as *mut i64;
                v1 = &mut v44[3];
                __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v33,v44);
                v11._8_8_ = v211;
                v11._0_8_ = v33;
                *((v55 + v52) as *mut [u8; 16]) = v11._0_16_;
                *(((v55 + v52) as *mut [u8; 16])[1] as *mut u64) = v212;
                v52 += 0x18;
                v44 = v1;
                if !(v49 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            v196 = v55;
            if v158 == 0 {
              /* kuna: unstructured goto to label_10364a7f4 */ panic!("kuna: unstructured goto to label_10364a7f4");
            }
// label_10364a5f4:
            v195 = v50;
            v197 = v195;
            if v156 == 0 {
              __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1096f4b78);
              (*(SoftwareBreakpoint(1,0x10364aa68) as *mut *const ()))(); // jump-as-call, return-dupe
              return;
            }
            __RINvNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB8_8BTreeMappppENtNtCs8Mbv00yxnRz_4core5clone5Clone5clone13clone_subtreeNtNtBe_6string6StringB28_NtNtBe_5alloc6GlobalECslNuI3ivjBNK_10acp_client(&mut v33,v156,v157);
          }
          else {
            v196 = 8;
            if v158 != 0 {
              /* kuna: unstructured goto to label_10364a5f4 */ panic!("kuna: unstructured goto to label_10364a5f4");
            }
// label_10364a7f4:
            v195 = v50;
            v33 = 0;
            v212 = 0;
            v197 = v195;
          }
          v49 = v159;
          v180 = v14;
          v198 = v38;
          v199 = v39;
          v201 = v35;
          v202 = v46;
          v203 = v40;
          v204 = v41;
          v205 = v12;
          v206 = v13;
          v207 = v15;
          v208 = v33;
          v209 = v211;
          v210 = v212;
          v165 = v188;
          v166 = v21;
          v163 = v19;
          v164 = v187;
          v173 = v193;
          v174 = v194;
          v171 = v192;
          v172 = v29;
          v169 = v27;
          v170 = v191;
          v167 = v189;
          v168 = v190;
          v181 = v35;
          v182 = v46;
          v179 = v39;
          v177 = v197;
          v178 = v38;
          v175 = v195;
          v176 = v196;
          v183._8_8_ = v41;
          v183._0_8_ = v40;
          v184._8_8_ = v13;
          v184._0_8_ = v12;
          v185._8_8_ = v33;
          v185._0_8_ = v15;
          v186._8_8_ = v212;
          v186._0_8_ = v211;
          v35 = *v159;
          v200 = v180;
          if v35 != -1 {
            if v35 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v159[1],v35,1);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut v49[3]);
          }
          v49 = v16;
          v159[0x18] = v183._8_8_;
          v159[0x19] = v184._0_8_;
          v159[0x1a] = v184._8_8_;
          v159[0x1b] = v185._0_8_;
          v159[0x1c] = v185._8_8_;
          v159[0x1d] = v186._0_8_;
          v159[0x1e] = v186._8_8_;
          v159[0x10] = v176;
          v159[0x11] = v177 as i64;
          v159[0x12] = v178;
          v159[0x13] = v179;
          v159[0x14] = v180 as i64;
          v159[0x15] = v181;
          v159[0x16] = v182;
          v159[0x17] = v183._0_8_;
          v159[8] = v168;
          v159[9] = v169;
          v159[10] = v170;
          v159[0xb] = v171;
          v159[0xc] = v172;
          v159[0xd] = v173;
          v159[0xe] = v174;
          v159[0xf] = v175 as i64;
          *v159 = v18;
          v159[1] = CONCAT44(v161,v160);
          v159[2] = v162;
          v159[3] = v163;
          v159[4] = v164;
          v159[5] = v165;
          v159[6] = v166;
          v159[7] = v167;
          v9._8_8_ = v138 as u64;
          v9._0_8_ = v137 as u64;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut v20);
          if *(&mut v53[9] as *mut u8) != 0x1 {
            /* kuna: unstructured goto to label_10364a9d0 */ panic!("kuna: unstructured goto to label_10364a9d0");
          }
          *(&mut v53[9] as *mut u8) = v54;
          /* kuna: unstructured goto to label_10364a704 */ panic!("kuna: unstructured goto to label_10364a704");
        }
        v51 = 0;
        v44 = v14;
// label_10364a498:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v51,v36);
      }
      v56 = v70;
      v46 = v69;
      v35 = v68;
      if *v50 != -1 { // branch-flip
        v42 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31) as *mut i64;
        v43 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v32) as *mut i64;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,&mut v36[-0x61]);
        v57 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
        v160 = SUB124(v57,8);
        v18 = SUB128(v57,0);
        __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(&mut v17,&mut v18,0,0);
        v2 = core::ptr::null_mut__;
        if v17 as i32 == 0 {
          v2 = v109;
        }
        v20 = v42;
        v139 = v43;
        v50 = &mut v36[-0x61];
        v140 = v35;
        v22 = v46;
        v141 = v56;
        v142 = v2;
        *v44 = v137;
        v44[1] = v138;
        v44[2] = v42;
        v44[3] = v43;
        v10._8_8_ = v46;
        v10._0_8_ = v35;
        *(&mut v44[4] as *mut [u8; 16]) = v10._0_16_;
        v44[6] = v56;
        v44[7] = v2;
        v35 = v36[-0x1a];
        v56 = v16;
      }
      else {
        v35 = v36[-0x1a];
        v56 = 0xffffffffffffffff as *mut i64;
      }
      if v35 != -1 {
        __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v36[-0x17]);
        __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v36[-0x16]);
        if v36[-0x1a] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36[-0x19],v36[-0x1a],1);
        }
      }
      v36[-0x1a] = v56 as i64;
      v56 = v44[1];
      v36[-0x19] = *v44 as i64;
      v36[-0x18] = v56 as i64;
      v56 = v44[3];
      v36[-0x17] = v44[2] as i64;
      v36[-0x16] = v56 as i64;
      v56 = v44[5];
      v36[-0x15] = v44[4] as i64;
      v36[-0x14] = v56 as i64;
      v56 = v44[7];
      v36[-0x13] = v44[6] as i64;
      v36[-0x12] = v56 as i64;
      v44[0x17] = v101;
      v44[0x18] = v102;
      v44[0x19] = v103;
      v44[0x1a] = v104;
      v44[0x1b] = v105;
      v44[0x1c] = v106;
      v44[0x1d] = v107;
      v44[0x1e] = v108;
      v44[0xf] = v93;
      v44[0x10] = v94;
      v44[0x11] = v95;
      v44[0x12] = v96;
      v44[0x13] = v97;
      v44[0x14] = v98;
      v44[0x15] = v99;
      v44[0x16] = v100;
      v7._8_8_ = v84;
      v7._0_8_ = v83;
      v44[7] = v85;
      v44[8] = v86;
      v8._8_8_ = v90;
      v8._0_8_ = v89;
      v44[9] = v87;
      v44[10] = v88;
      *(&mut v44[0xb] as *mut [u8; 16]) = v8._0_16_;
      v44[0xd] = v91;
      v44[0xe] = v92;
      v5._8_8_ = v80;
      v5._0_8_ = v79;
      v6._8_8_ = v82;
      v6._0_8_ = v81;
      *(&mut v44[1] as *mut [u8; 16]) = v5._0_16_;
      *(&mut v44[3] as *mut [u8; 16]) = v6._0_16_;
      *(&mut v44[5] as *mut [u8; 16]) = v7._0_16_;
      v17 = v49;
      v136 = v50;
      if v49 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,v49,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut v34);
      v49 = 0xffffffffffffffff as *mut i64;
      if *(&mut v53[9] as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_10364a9d0 */ panic!("kuna: unstructured goto to label_10364a9d0");
      }
      *(&mut v53[9] as *mut u8) = v54;
    }
// label_10364a704:
    if v49 == 0xfffffffffffffffe as *mut i64 {
      return;
    }
  }
  else {
    v49 = 0xfffffffffffffffe as *mut i64;
    if *(&mut v53[9] as *mut u8) == 0x1 {
      *(&mut v53[9] as *mut u8) = v54;
      /* kuna: unstructured goto to label_10364a704 */ panic!("kuna: unstructured goto to label_10364a704");
    }
// label_10364a9d0:
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v53[9],0);
    if v49 == 0xfffffffffffffffe as *mut i64 {
      return;
    }
  }
  v35 = *v53;
  *v53 = v35 + 1;
  if 0 <= v35 {
    __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor22schedule_with_priority(&mut v16,&mut v53[7],2);
    v57 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v45 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2a0,8) as *mut u64;
    if v45 == core::ptr::null_mut__ {
      __RNvNtCsjoeLmEi3xZd_10async_task5utils5abort(); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v45 = 0x1096f1508;
    v45[1] = 0x111;
    v45[2] = 0;
    *(&mut v45[4] as *mut u8) = 0;
    v45[5] = 0x1096f2798;
    v45[6] = SUB128(v57,0);
    *(&mut v45[7] as *mut i32) = SUB124(v57,8);
    v45[8] = v16 as u64;
    v45[9] = v137 as u64;
    v45[10] = v138 as u64;
    v45[0xb] = v49 as u64;
    *(&mut v45[0xc] as *mut [u8; 16]) = v9._0_16_;
    v45[0xe] = v53 as u64;
    v45[0xf] = a1;
    v45[0x10] = a2;
    *(&mut v45[0x12] as *mut u8) = 0;
    __RINvNtCsjoeLmEi3xZd_10async_task3raw8scheduleNCNvMs_NtCshe69um9x0vu_9scheduler8executorNtBO_18BackgroundExecutor22schedule_with_priority0NtBQ_12RunnableMetaECslNuI3ivjBNK_10acp_client(v45,0);
    v17 = CONCAT71(v17._1_7_,1) as *mut i64;
    v109 = v45;
    __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCslNuI3ivjBNK_10acp_client(&mut v17);
    return;
  }
  (*(SoftwareBreakpoint(1,0x10364aa68) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364aa6c; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_13Installations5lease
// Demangled: <acp_client::agent_installation::Installations>::lease
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_13Installations5lease(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: *mut (), mut a4: u64)
{
  let mut v1: u64; // x13 | x9
  let mut v2: u8; // tmp
  let mut v3: i64; // d0 | d1 | ram 0x1096f24c8 | stack - 0xc8
  let mut v4: i64; // q0 | q1 | ram 0x1096f24d0 | stack - 0xc0
  let mut v5: i64; // d0 | d1 | ram 0x1096f24d8 | stack - 0xb8
  let mut v6: i64; // q0 | q1 | ram 0x1096f24e0 | stack - 0xb0
  let mut v7: *mut i64; // stack - 0x88 | x27
  let mut v8: *mut i64; // stack - 0x80 | x24
  let mut v9: *mut i64; // stack - 0x78 | x28
  let mut v10: i64; // stack - 0x90 | x10 | x26
  let mut v11: u64; // stack - 0x98 | stack - 0xa8 | x19 | x4
  let mut v12: *mut i64; // stack - 0x88 | x0 | x11 | x23 | x27 | x28 | x8
  let mut v13: *mut (); // stack - 0xa0 | x0 | x23
  let mut v14: *mut u64; // x0
  let mut v15: i64; // x1
  let mut v16: u64; // x1
  let mut v17: u64; // d0 | x10 | x15
  let mut v18: u64; // d0 | x11 | x12 | x16
  let mut v19: u64; // x1 | x21 | x24
  let mut v20: *mut i64; // x25
  let mut v21: u8; // wzr
  let mut v22: i64; // d0 | x11
  let mut v23: i64; // d0 | stack - 0x90 | tmp_ldxn | x14 | x26 | x8
  let mut v24: [u8; 16]; // d0 | q0 | x1:x0
  let mut v25: i64; // d0
  let mut v26: i64; // d0 | x0
  let mut v27: i64; // d0 | stack - 0x118
  let mut v28: i64; // q0 | stack - 0x110
  let mut v29: i64; // d1 | stack - 0x108
  let mut v30: i64; // q1 | stack - 0x100
  let mut v31: i64; // d1 | stack - 0xf8
  let mut v32: i64; // q1 | stack - 0xf0
  let mut v33: [u8; 16]; // q0 | stack - 0xe8
  let mut v34: i64; // d0 | stack - 0xd8
  let mut v35: i64; // q0 | stack - 0xd0
  let mut v36: *mut (); // stack - 0xa0 | x0 | x23
  let mut v37: u64; // stack - 0x98 | stack - 0xa8 | x19 | x4
  let mut v38: *mut i64; // stack - 0x88 | x27 | x8
  let mut v39: *mut i64; // stack - 0x80 | x14 | x24
  let mut v40: *mut i64; // stack - 0x78 | x28 | x9
  let mut v41: u64; // stack - 0x70 | x12
  
  v20 = *a0 as *mut i64;
  v19 = a1;
  if *(&mut v20[9] as *mut u8) == b'\0' {
    *(&mut v20[9] as *mut u8) = 0x1;
    /* kuna: unstructured goto to label_10364aab8 */ panic!("kuna: unstructured goto to label_10364aab8");
  }
// label_10364ada0:
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(&mut v20[9],v19,0xffffffff);
// label_10364aab8:
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapReNtNtCslNuI3ivjBNK_10acp_client18agent_installation18AgentInstallationsNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB15_(&mut v10,&mut v20[10],a1,a2);
  v7 = v38;
  v23 = v10;
  v12 = v38;
  if v10 != 0 {
    v9 = v40;
    v8 = v39;
    v12 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v12[2] as *mut u8) != 0x1 { // branch-flip
      v24._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v15 = SUB168(v24._0_16_,8);
      v26 = SUB168(v24._0_16_,0);
      v12[1] = v15;
      *(&mut v12[2] as *mut u8) = 1;
    }
    else {
      v26 = *v12;
      v15 = v12[1];
    }
    *v12 = v26 + 1;
    v6 = dat_1096f24e0;
    v5 = dat_1096f24d8;
    v4 = dat_1096f24d0;
    v3 = dat_1096f24c8;
    v12 = *v8 as *mut i64;
    v1 = v8[1];
    v17 = v1 & v9 as u64;
    v22 = *((v12 as i64 + v17) as *mut i64);
    v18 = CONCAT17(-(v22 < 0),CONCAT16(-((((v22 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v22 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v22 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v22 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v22 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v22 as u64) >> 8) as u8) < b'\0'),-((v22 as u8) < b'\0'))))))));
    if v18 == 0 {
      v22 = 8;
      loop {
        v17 = v17 + v22 & v1;
        v25 = *((v12 as i64 + v17) as *mut i64);
        v18 = CONCAT17(-(v25 < 0),CONCAT16(-((((v25 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v25 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v25 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v25 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v25 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v25 as u64) >> 8) as u8) < b'\0'),-((v25 as u8) < b'\0'))))))));
        v22 += 8;
        if !(v18 == 0) {
          break;
        }
      }
    }
    v18 = (v18 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v18 & 0x5555555555555555) << 1;
    v18 = (v18 & 0xcccccccccccccccc) >> 2 | (v18 & 0x3333333333333333) << 2;
    v18 = (v18 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v18 & 0xf0f0f0f0f0f0f0f) << 4;
    v18 = (v18 & 0xff00ff00ff00ff00) >> 8 | (v18 & 0xff00ff00ff00ff) << 8;
    v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
    v17 = v17 + ((LZCOUNT(v18 >> 0x20 | v18 << 0x20) as u64) >> 3) & v1;
    v18 = *((v12 as i64 + v17) as *mut u8) as u64;
    if b'\0' <= *((v12 as i64 + v17) as *mut u8) {
      v22 = *v12;
      v17 = CONCAT17(-(v22 < 0),CONCAT16(-((((v22 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v22 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v22 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v22 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v22 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v22 as u64) >> 8) as u8) < b'\0'),-((v22 as u8) < b'\0'))))))));
      v17 = (v17 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v17 & 0x5555555555555555) << 1;
      v17 = (v17 & 0xcccccccccccccccc) >> 2 | (v17 & 0x3333333333333333) << 2;
      v17 = (v17 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v17 & 0xf0f0f0f0f0f0f0f) << 4;
      v17 = (v17 & 0xff00ff00ff00ff00) >> 8 | (v17 & 0xff00ff00ff00ff) << 8;
      v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
      v17 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
      v18 = *((v12 as i64 + v17) as *mut u8) as u64;
    }
    v2 = ((v9 as u64) >> 0x38) as u8;
    *((v12 as i64 + v17) as *mut u8) = v2 >> 1;
    *((v12 as i64 + (v17 - 8 & v1) + 8) as *mut u8) = v2 >> 1;
    v8[2] = v8[2] - (v18 & 1);
    v12 = &mut v12[v17 * -99];
    v12[-99] = v23;
    v12[-0x62] = v7 as i64;
    v12[-0x61] = -1;
    v12[-0x42] = -1;
    v12[-0x23] = -1;
    v12[-0x1a] = -1;
    v12[-0x11] = -1;
    v12[-8] = v34;
    v12[-7] = v35;
    v12[-6] = v3;
    v12[-5] = v4;
    v12[-4] = v5;
    v12[-3] = v6;
    v12[-0x10] = v27;
    v12[-0xf] = v28;
    v12[-0xe] = v29;
    v12[-0xd] = v30;
    v12[-0xc] = v31;
    v12[-0xb] = v32;
    *(&mut v12[-10] as *mut [u8; 16]) = v33._0_16_;
    v12[-2] = v26;
    v12[-1] = v15;
    v8[3] = v8[3] + 1;
  }
  loop {
    if 0 <= (a4 as i64) { // branch-flip
      if a4 == 0 {
        v13 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_10364ac40 */ panic!("kuna: unstructured goto to label_10364ac40");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = 1;
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut ();
      if v13 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10364ac28 */ panic!("kuna: unstructured goto to label_10364ac28");
      }
    }
    else {
      v19 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v19,a4);
    v12 = v38;
  }
// label_10364ac28:
  memcpy(v13,a3,a4);
// label_10364ac40:
  v11 = a4;
  v36 = v13;
  v37 = a4;
  __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringjNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryCslNuI3ivjBNK_10acp_client(&mut v10,&mut v12[-6],&mut v11);
  v12 = v38;
  if v10 != -1 {
    v12 = *v40 as *mut i64;
    v1 = v40[1];
    v17 = v1 & v41;
    v23 = *((v12 as i64 + v17) as *mut i64);
    v18 = CONCAT17(-(v23 < 0),CONCAT16(-((((v23 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v23 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v23 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v23 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v23 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v23 as u64) >> 8) as u8) < b'\0'),-((v23 as u8) < b'\0'))))))));
    if v18 == 0 {
      v23 = 8;
      loop {
        v17 = v17 + v23 & v1;
        v26 = *((v12 as i64 + v17) as *mut i64);
        v18 = CONCAT17(-(v26 < 0),CONCAT16(-((((v26 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v26 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v26 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v26 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v26 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v26 as u64) >> 8) as u8) < b'\0'),-((v26 as u8) < b'\0'))))))));
        v23 += 8;
        if !(v18 == 0) {
          break;
        }
      }
    }
    v18 = (v18 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v18 & 0x5555555555555555) << 1;
    v18 = (v18 & 0xcccccccccccccccc) >> 2 | (v18 & 0x3333333333333333) << 2;
    v18 = (v18 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v18 & 0xf0f0f0f0f0f0f0f) << 4;
    v18 = (v18 & 0xff00ff00ff00ff00) >> 8 | (v18 & 0xff00ff00ff00ff) << 8;
    v18 = (v18 & 0xffff0000ffff0000) >> 0x10 | (v18 & 0xffff0000ffff) << 0x10;
    v18 = v17 + ((LZCOUNT(v18 >> 0x20 | v18 << 0x20) as u64) >> 3) & v1;
    v17 = *((v12 as i64 + v18) as *mut u8) as u64;
    if b'\0' <= *((v12 as i64 + v18) as *mut u8) {
      v23 = *v12;
      v17 = CONCAT17(-(v23 < 0),CONCAT16(-((((v23 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v23 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v23 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v23 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v23 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v23 as u64) >> 8) as u8) < b'\0'),-((v23 as u8) < b'\0'))))))));
      v17 = (v17 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v17 & 0x5555555555555555) << 1;
      v17 = (v17 & 0xcccccccccccccccc) >> 2 | (v17 & 0x3333333333333333) << 2;
      v17 = (v17 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v17 & 0xf0f0f0f0f0f0f0f) << 4;
      v17 = (v17 & 0xff00ff00ff00ff00) >> 8 | (v17 & 0xff00ff00ff00ff) << 8;
      v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
      v18 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
      v17 = *((v12 as i64 + v18) as *mut u8) as u64;
    }
    v2 = (v41 >> 0x38) as u8;
    *((v12 as i64 + v18) as *mut u8) = v2 >> 1;
    *((v12 as i64 + (v18 - 8 & v1) + 8) as *mut u8) = v2 >> 1;
    v12 = &mut v12[v18 * -4];
    v12[-4] = v10;
    v12[-3] = v38 as i64;
    v12[-2] = v39 as i64;
    v12[-1] = 0;
    v24._0_8_ = v40[2] - (v17 & 1);
    v24._8_8_ = v40[3] + 1;
    *(&mut v40[2] as *mut [u8; 16]) = v24._0_16_;
  }
  v12[-1] = v12[-1] + 1;
  if *(&mut v20[9] as *mut u8) != 0x1 { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(&mut v20[9],0);
    v23 = *v20;
    *v20 = v23 + 1;
  }
  else {
    *(&mut v20[9] as *mut u8) = v21;
    v23 = *v20;
    *v20 = v23 + 1;
  }
  if v23 < 0 {
    (*(SoftwareBreakpoint(1,0x10364ae24) as *mut *const ()))(); // jump-as-call
    return;
  }
  if a4 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a4,1) as *mut ();
    if v13 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,a4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    memcpy(v13,a3,a4);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
  }
  else {
    v13 = 0x1 as *mut ();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
  }
  if v14 != core::ptr::null_mut__ {
    *v14 = 1;
    v14[1] = 1;
    v14[2] = a4;
    v14[3] = v13 as u64;
    v14[4] = a4;
    v14[5] = v20 as u64;
    v14[6] = a1;
    v14[7] = a2;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  v19 = v16;
  /* kuna: unstructured goto to label_10364ada0 */ panic!("kuna: unstructured goto to label_10364ada0");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364ae74; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient13begin_refresh
// Demangled: <acp_client::registry::RegistryClient>::begin_refresh
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient13begin_refresh(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: i64; // stack - 0x38 | x8
  let mut v2: i64; // stack - 0x38 | tmp_ldxn | x8
  let mut v3: i64; // x9
  let mut v4: [u8; 16]; // q0 | stack - 0x60
  let mut v5: [u8; 16]; // q1 | stack - 0x70
  let mut v6: [u8; 12]; // w1:x0
  let mut v7: i64; // d0 | stack - 0x30 | stack - 0x50
  let mut v8: i64; // q0 | stack - 0x28 | stack - 0x48
  let mut v9: i64; // d0 | stack - 0x30
  let mut v10: i64; // q0 | stack - 0x28
  
  v6 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now(a1 as i64 + 0xa0);
  *((a1 as i64 + 0x70) as *mut i64) = SUB128(v6,0);
  *((a1 as i64 + 0x78) as *mut i32) = SUB124(v6,8);
  v2 = **((a1 as i64 + 0x80) as *mut *mut i64);
  **((a1 as i64 + 0x80) as *mut *mut i64) = v2 + 1;
  if 0 <= v2 {
    v4 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
    v2 = **((a1 as i64 + 0xa0) as *mut *mut i64);
    **((a1 as i64 + 0xa0) as *mut *mut i64) = v2 + 1;
    if 0 <= v2 {
      v5 = *((a1 as i64 + 0xa0) as *mut [u8; 16]);
      v2 = *((a1 as i64 + 0x18) as *mut i64);
      if *((a1 as i64 + 0x18) as *mut i64) != -1 {
        v2 = *((a1 as i64 + 0x48) as *mut i64);
        if v2 != -1 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v1,(a1 as i64 + 0x48) as *mut i64);
          v7 = v9;
          v8 = v10;
          v2 = v1;
        }
      }
      v3 = *((a1 as i64 + 0xb0) as *mut i64);
      *(&mut a0[3] as *mut [u8; 16]) = v4;
      *(&mut a0[5] as *mut [u8; 16]) = v5;
      *a0 = v2;
      a0[1] = v7;
      a0[2] = v8;
      a0[7] = v3;
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x10364af2c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364af2c; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient22begin_refresh_if_stale
// Demangled: <acp_client::registry::RegistryClient>::begin_refresh_if_stale
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client8registryNtB5_14RegistryClient22begin_refresh_if_stale(mut a0: *mut i64, mut a1: *mut ())
{
  let mut v1: i32; // w21
  let mut v2: i64; // stack - 0x48 | x8
  let mut v3: i64; // stack - 0x48 | tmp_ldxn | x8
  let mut v4: i64; // x9
  let mut v5: u64; // x22
  let mut v6: [u8; 16]; // q1 | stack - 0x70
  let mut v7: [u8; 16]; // q2 | stack - 0x80
  let mut v8: [u8; 12]; // w1:x0
  let mut v9: i64; // d0 | stack - 0x40 | stack - 0x60
  let mut v10: i64; // q0 | stack - 0x38 | stack - 0x58
  let mut v11: i64; // d0 | stack - 0x40
  let mut v12: i64; // q0 | stack - 0x38
  
  v1 = *((a1 as i64 + 0x78) as *mut i32);
  if v1 != -1 {
    v5 = *((a1 as i64 + 0x70) as *mut u64);
    v8 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now(a1 as i64 + 0xa0);
    if (__RNvXs3_NtCs82bWklYMk3w_3std4timeNtB5_7InstantNtNtNtCs8Mbv00yxnRz_4core3ops5arith3Sub3sub(SUB128(v8,0),SUB124(v8,8),v5,v1) as u64) <= 0xe0f {
      *a0 = -2;
      return;
    }
  }
  v8 = __RNvMs_NtCshe69um9x0vu_9scheduler8executorNtB4_18BackgroundExecutor3now(a1 as i64 + 0xa0);
  *((a1 as i64 + 0x70) as *mut i64) = SUB128(v8,0);
  *((a1 as i64 + 0x78) as *mut i32) = SUB124(v8,8);
  v3 = **((a1 as i64 + 0x80) as *mut *mut i64);
  **((a1 as i64 + 0x80) as *mut *mut i64) = v3 + 1;
  if 0 <= v3 {
    v6 = *((a1 as i64 + 0x80) as *mut [u8; 16]);
    v3 = **((a1 as i64 + 0xa0) as *mut *mut i64);
    **((a1 as i64 + 0xa0) as *mut *mut i64) = v3 + 1;
    if 0 <= v3 {
      v7 = *((a1 as i64 + 0xa0) as *mut [u8; 16]);
      v3 = *((a1 as i64 + 0x18) as *mut i64);
      if *((a1 as i64 + 0x18) as *mut i64) != -1 {
        v3 = *((a1 as i64 + 0x48) as *mut i64);
        if v3 != -1 {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,(a1 as i64 + 0x48) as *mut i64);
          v9 = v11;
          v10 = v12;
          v3 = v2;
        }
      }
      v4 = *((a1 as i64 + 0xb0) as *mut i64);
      *a0 = v3;
      a0[1] = v9;
      a0[2] = v10;
      *(&mut a0[3] as *mut [u8; 16]) = v6;
      *(&mut a0[5] as *mut [u8; 16]) = v7;
      a0[7] = v4;
      return;
    }
  }
  (*(SoftwareBreakpoint(1,0x10364b034) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364b034; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations11begin_check
// Demangled: <acp_client::agent_installation::AgentInstallations>::begin_check
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations11begin_check(mut a0: *mut i64, mut a1: *mut i64, mut a2: *mut (), mut a3: u64, mut a4: u32) // return-dupe x4
{
  let mut v1: i64; // q1 | stack - 0x100 | stack - 0x130 | stack - 0x178 | x25 | x9
  let mut v2: i64; // d0 | stack - 0x120 | stack - 0x1b0 | x1
  let mut v3: [i32; 2]; // stack - 0x78 | w8
  let mut v4: u64; // stack - 0x88 | x2 | x22
  let mut v5: [u8; 16]; // d2 | q0 | q1 | stack - 0x100 | stack - 0x108 | stack - 0x118 | stack - 0x120 | stack - 0x198
  let mut v6: i64; // d1 | stack - 0x168
  let mut v7: u64; // stack - 0x120 | x0 | x24
  let mut v8: u64; // stack - 0x118 | x0
  let mut v9: u64; // stack - 0x120 | x0 | x24
  let mut v10: *mut (); // x0
  let mut v11: i64; // q0 | stack - 0x150 | x0 | x20
  let mut v12: i64; // d0 | stack - 0x148 | x0 | x21
  let mut v13: u64; // x2
  let mut v14: i64; // d0 | d1 | q0 | stack - 0x110 | stack - 0x140 | stack - 0x188 | stack - 0x1c0 | x25 | x8 | x9
  let mut v15: i64; // q2 | stack - 0x98 | x10
  let mut v16: *mut i64; // x0 | x20 | x24
  let mut v17: i64; // d1 | q0 | q1 | stack - 0x100 | stack - 0x108 | stack - 0x138 | stack - 0x180 | stack - 0x1b8 | x26 | x27 | x9
  let mut v18: i64; // d0 | q1 | stack - 0xc8
  let mut v19: i64; // d0 | q2 | stack - 0xb8
  let mut v20: i64; // d2 | q0 | stack - 0xc0
  let mut v21: i64; // d3 | q0 | stack - 0xb0
  let mut v22: i64; // d1 | q0 | stack - 0xd8
  let mut v23: i64; // d1 | q1 | stack - 0xd0
  let mut v24: i64; // d2 | q3 | stack - 0xa8
  let mut v25: i64; // d2 | q2 | stack - 0xa0
  let mut v26: *mut (); // q0 | stack - 0x118 | stack - 0x1a8
  let mut v27: u64; // d1 | stack - 0x110 | stack - 0x1a0 | x8
  let mut v28: i64; // d0 | d1 | q0 | q2 | stack - 0x110 | stack - 0x140 | stack - 0x188 | stack - 0x1c0 | stack - 0xf8 | x9
  let mut v29: i64; // d1 | d3 | q0 | q1 | stack - 0x108 | stack - 0x138 | stack - 0x180 | stack - 0x1b8 | stack - 0xf0 | x9
  let mut v30: i64; // q1 | q3 | stack - 0x100 | stack - 0x130 | stack - 0x178 | stack - 0xe8 | x25 | x9
  let mut v31: u64; // d0 | stack - 0x170 | stack - 0x70 | stack - 0xe0 | x8 | x9
  let mut v32: i64; // q1 | stack - 0x160
  let mut v33: i64; // d0 | stack - 0x158
  let mut v34: i64; // d1 | stack - 0x110 | stack - 0x188 | x25 | x9
  let mut v35: i64; // q1 | stack - 0x108 | stack - 0x180 | x26 | x27 | x9
  let mut v36: i64; // stack - 0x100 | stack - 0x178 | x27 | x9
  let mut v37: u32; // stack - 0x80 | w21 | w3
  let mut v38: u64; // stack - 0x70 | x9
  
  v16 = &mut a1[0x1f];
  if a1[0x1f] == -1 {
    v14 = *a1;
    v16 = a1;
    if v14 == -1 {
      /* kuna: unstructured goto to label_10364b0e0 */ panic!("kuna: unstructured goto to label_10364b0e0");
    }
  }
  v14 = *((a2 as i64 + 0x10) as *mut i64);
  if v16[0x19] != v14 { // branch-flip
    v35 = *((a2 as i64 + 0x18) as *mut i64);
  }
  else {
    v17 = v16[0x1a];
    v35 = *((a2 as i64 + 0x18) as *mut i64);
    if (((v17 == *((a2 as i64 + 0x18) as *mut i64) && (v35 = v17, v16[0x1b] == *((a2 as i64 + 0x20) as *mut i64))) && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v16[0x17],a2) != 0)) && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v16[0x18],a2 as i64 + 8) != 0)) {
      v14 = -1;
// label_10364b0e0:
      *a0 = v14;
      return;
    }
  }
  v17 = *((a2 as i64 + 0x20) as *mut i64);
  v9 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a2);
  v8 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a2 as i64 + 8);
  v7 = v9;
  v34 = v14;
  v36 = v17;
  if *a1 == -1 {
    *a0 = -1;
    __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
    __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
    return;
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,a1);
  v4 = a3;
  v37 = a4;
  __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(v3,&mut v4,0,0);
  v31 = 0;
  if v3[0] == 0 {
    v31 = v38;
  }
  v5._8_8_ = v8;
  v5._0_8_ = v7;
  v28 = v34;
  v29 = v35;
  v30 = v36;
  if (((((a1[0x3e] == -1 || (a1[0x43] != v34)) || ((a1[0x44] != v35 || ((a1[0x45] != v36 || (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a1[0x41],v5) == 0)))))) || (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a1[0x42],&mut v5[8]) == 0)) || ((((v13 = a1[0x40], v13 != v27 || (v10 = a1[0x3f] as *mut (), memcmp(v10,v26,v13) != 0)) || (v31 < (a1[0x46] as u64))) || (0x2a3 <= v31 - a1[0x46] >> 7)))) && ((((a1[0x47] == -1 || (a1[0x4c] != v28)) || ((a1[0x4d] != v29 || ((a1[0x4e] != v30 || (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a1[0x4a],v5) == 0)))))) || ((__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a1[0x4b],&mut v5[8]) == 0 || ((v13 = a1[0x49], v13 != v27 || (v10 = a1[0x48] as *mut (), memcmp(v10,v26,v13) != 0)))))))) {
    v1 = v30;
    v17 = v29;
    v14 = v28;
    v11 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5);
    v12 = __RNvXs_NtCsc1a2TbFOje5_6semver10identifierNtB4_10IdentifierNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5[8]);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,&mut v2);
    v22 = a1[0x3e];
    v23 = a1[0x3f];
    v18 = a1[0x40];
    v20 = a1[0x41];
    v19 = a1[0x42];
    v21 = a1[0x43];
    v24 = a1[0x44];
    v25 = a1[0x45];
    v15 = a1[0x46];
    a1[0x42] = v12;
    a1[0x43] = v14;
    a1[0x44] = v17;
    a1[0x45] = v1;
    a1[0x46] = v31;
    a1[0x3e] = v6;
    a1[0x3f] = v32;
    a1[0x40] = v33;
    a1[0x41] = v11;
    a0[4] = v5._8_8_;
    a0[5] = v28;
    a0[6] = v29;
    a0[7] = v30;
    *a0 = v2;
    a0[1] = v26 as i64;
    a0[2] = v27;
    a0[3] = v5._0_8_;
    a0[0xe] = v21;
    a0[0xf] = v24;
    a0[0x10] = v25;
    a0[0x11] = v15;
    a0[10] = v23;
    a0[0xb] = v18;
    a0[0xc] = v20;
    a0[0xd] = v19;
    a0[8] = v31;
    a0[9] = v22;
    return;
  }
  *a0 = -1;
  __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
  __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5[8]);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26,v2,1);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364b3cc; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations13abandon_check
// Demangled: <acp_client::agent_installation::AgentInstallations>::abandon_check
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations13abandon_check(mut a0: *mut (), mut a1: *mut (), mut a2: *mut i64) // return-dupe x2
{
  let mut v1: *mut i64; // x21
  let mut v2: *mut (); // x0
  let mut v3: *mut (); // x1
  let mut v4: u64; // x2
  let mut v5: i64; // d0 | q0
  let mut v6: i64; // d1 | q0
  let mut v7: i64; // q1
  
  if (((((*((a0 as i64 + 0x1f0) as *mut i64) != -1 && (*((a0 as i64 + 0x230) as *mut i64) == *((a1 as i64 + 0x40) as *mut i64))) && (*((a0 as i64 + 0x218) as *mut i64) == *((a1 as i64 + 0x28) as *mut i64))) && ((*((a0 as i64 + 0x220) as *mut i64) == *((a1 as i64 + 0x30) as *mut i64) && (*((a0 as i64 + 0x228) as *mut i64) == *((a1 as i64 + 0x38) as *mut i64))))) && ((__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 0x208,a1 as i64 + 0x18) != 0 && ((__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 0x210,a1 as i64 + 0x20) != 0 && (v4 = *((a0 as i64 + 0x200) as *mut u64), v4 == *((a1 as i64 + 0x10) as *mut u64))))))) && (v3 = *((a1 as i64 + 8) as *mut *mut ()), v2 = *((a0 as i64 + 0x1f8) as *mut *mut ()), memcmp(v2,v3,v4) == 0)) {
    v1 = (a0 as i64 + 0x1f0) as *mut i64;
    if *v1 != -1 {
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0 as i64 + 0x208);
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0 as i64 + 0x210);
      if *v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x1f8) as *mut u64),*v1,1);
      }
    }
    v5 = a2[5];
    v6 = a2[6];
    v7 = a2[7];
    *((a0 as i64 + 0x210) as *mut i64) = a2[4];
    *((a0 as i64 + 0x218) as *mut i64) = v5;
    *((a0 as i64 + 0x220) as *mut i64) = v6;
    *((a0 as i64 + 0x228) as *mut i64) = v7;
    *((a0 as i64 + 0x230) as *mut i64) = a2[8];
    v7 = a2[1];
    v5 = a2[2];
    v6 = a2[3];
    *v1 = *a2;
    *((a0 as i64 + 0x1f8) as *mut i64) = v7;
    *((a0 as i64 + 0x200) as *mut i64) = v5;
    *((a0 as i64 + 0x208) as *mut i64) = v6;
    return;
  }
  if *a2 == -1 {
    return;
  }
  __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a2[3]);
  __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a2[4]);
  if *a2 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a2[1],*a2,1); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364b514; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations23discard_stale_candidate
// Demangled: <acp_client::agent_installation::AgentInstallations>::discard_stale_candidate
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations23discard_stale_candidate(mut a0: *mut (), mut a1: *mut ()) -> u64
{
  let mut v1: u64; // q1 | stack - 0x118
  let mut v2: *mut i64; // x20
  let mut v3: i64; // d0 | stack - 0x130 | x1
  let mut v4: [u8; 16]; // q0 | stack - 0x110
  let mut v5: [u8; 16]; // q1 | stack - 0x100
  let mut v6: u64; // d0 | stack - 0xf0
  let mut v7: u64; // q0 | stack - 0xe8
  let mut v8: u64; // d1 | stack - 0xe0
  let mut v9: u64; // q1 | stack - 0xd8
  let mut v10: u64; // d0 | stack - 0xd0
  let mut v11: u64; // q0 | stack - 0xc8
  let mut v12: u64; // d1 | stack - 0xc0
  let mut v13: u64; // q1 | stack - 0xb8
  let mut v14: u64; // d0 | stack - 0xb0
  let mut v15: u64; // q0 | stack - 0xa8
  let mut v16: u64; // d1 | stack - 0xa0
  let mut v17: u64; // q1 | stack - 0x98
  let mut v18: u64; // d0 | stack - 0x90
  let mut v19: u64; // q0 | stack - 0x88
  let mut v20: u64; // d1 | stack - 0x80
  let mut v21: u64; // q1 | stack - 0x78
  let mut v22: u64; // d0 | stack - 0x70
  let mut v23: u64; // q0 | stack - 0x68
  let mut v24: u64; // d1 | stack - 0x60
  let mut v25: u64; // q1 | stack - 0x58
  let mut v26: u64; // d0 | stack - 0x50
  let mut v27: u64; // q0 | stack - 0x48
  let mut v28: u64; // stack - 0x40 | x8
  
  v2 = (a0 as i64 + 0xf8) as *mut i64;
  if (*v2 != -1 && ((((a1 == core::ptr::null_mut__ || (*((a0 as i64 + 0x198) as *mut i64) != *((a1 as i64 + 0x10) as *mut i64))) || (*((a0 as i64 + 0x1a0) as *mut i64) != *((a1 as i64 + 0x18) as *mut i64))) || (((*((a0 as i64 + 0x1a8) as *mut i64) != *((a1 as i64 + 0x20) as *mut i64) || (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 0x188) == 0)) || (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(a0 as i64 + 400,a1 as i64 + 8) & 1 == 0)))))) {
    v22 = *((a0 as i64 + 0x1b8) as *mut u64);
    v23 = *((a0 as i64 + 0x1c0) as *mut u64);
    v24 = *((a0 as i64 + 0x1c8) as *mut u64);
    v25 = *((a0 as i64 + 0x1d0) as *mut u64);
    v26 = *((a0 as i64 + 0x1d8) as *mut u64);
    v27 = *((a0 as i64 + 0x1e0) as *mut u64);
    v28 = *((a0 as i64 + 0x1e8) as *mut u64);
    v14 = *((a0 as i64 + 0x178) as *mut u64);
    v15 = *((a0 as i64 + 0x180) as *mut u64);
    v16 = *((a0 as i64 + 0x188) as *mut u64);
    v17 = *((a0 as i64 + 400) as *mut u64);
    v18 = *((a0 as i64 + 0x198) as *mut u64);
    v19 = *((a0 as i64 + 0x1a0) as *mut u64);
    v20 = *((a0 as i64 + 0x1a8) as *mut u64);
    v21 = *((a0 as i64 + 0x1b0) as *mut u64);
    v6 = *((a0 as i64 + 0x138) as *mut u64);
    v7 = *((a0 as i64 + 0x140) as *mut u64);
    v8 = *((a0 as i64 + 0x148) as *mut u64);
    v9 = *((a0 as i64 + 0x150) as *mut u64);
    v10 = *((a0 as i64 + 0x158) as *mut u64);
    v11 = *((a0 as i64 + 0x160) as *mut u64);
    v12 = *((a0 as i64 + 0x168) as *mut u64);
    v13 = *((a0 as i64 + 0x170) as *mut u64);
    v3 = *v2;
    v1 = *((a0 as i64 + 0x110) as *mut u64);
    v4._0_16_ = *((a0 as i64 + 0x118) as *mut [u8; 16]);
    v5._0_16_ = *((a0 as i64 + 0x128) as *mut [u8; 16]);
    *v2 = -1;
    if v3 != -1 {
      if v3 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x100) as *mut u64),v3,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut v1);
      return 1;
    }
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364b638; symbol: __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations5offer
// Demangled: <acp_client::agent_installation::AgentInstallations>::offer
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_18AgentInstallations5offer(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: *mut (); // x20
  let mut v2: u64; // x21
  let mut v3: *mut (); // x0
  let mut v4: i64; // x8
  let mut v5: *mut i64; // x22
  let mut v6: i64; // d0 | stack - 0x140
  let mut v7: i64; // q0 | stack - 0x138
  let mut v8: i64; // d1 | stack - 0x130
  let mut v9: i64; // q1 | stack - 0x128
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x120
  let mut v11: [u8; 16]; // d1 | q1 | stack - 0x110
  let mut v12: i64; // d0 | stack - 0x100
  let mut v13: i64; // q0 | stack - 0xf8
  let mut v14: i64; // d1 | stack - 0xf0
  let mut v15: i64; // q1 | stack - 0xe8
  let mut v16: i64; // d0 | stack - 0xe0
  let mut v17: i64; // q0 | stack - 0xd8
  let mut v18: i64; // d1 | stack - 0xd0
  let mut v19: i64; // q1 | stack - 0xc8
  let mut v20: i64; // d0 | stack - 0xc0
  let mut v21: i64; // q0 | stack - 0xb8
  let mut v22: i64; // d1 | stack - 0xb0
  let mut v23: i64; // q1 | stack - 0xa8
  let mut v24: i64; // d0 | stack - 0xa0
  let mut v25: i64; // q0 | stack - 0x98
  let mut v26: i64; // d1 | stack - 0x90
  let mut v27: i64; // q1 | stack - 0x88
  let mut v28: i64; // d0 | stack - 0x80
  let mut v29: i64; // q0 | stack - 0x78
  let mut v30: i64; // d1 | stack - 0x70
  let mut v31: i64; // q1 | stack - 0x68
  let mut v32: i64; // d0 | stack - 0x60
  let mut v33: i64; // q0 | stack - 0x58
  let mut v34: i64; // stack - 0x50 | x8 | x9
  
  if (((*a0 != -1 && (a0[0x19] == a1[0x19])) && (a0[0x1a] == a1[0x1a])) && (a0[0x1b] == a1[0x1b])) {
    v1 = a1[10] as *mut ();
    v2 = a1[0xb];
    if ((__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x17],&mut a1[0x17]) != 0 && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x18],&mut a1[0x18]) != 0)) && ((a0[0xb] == v2 && (v3 = a0[10] as *mut (), memcmp(v3,v1,v2) == 0)))) {
      v4 = a0[0x1f];
      if v4 != -1 {
        if v4 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[0x20],v4,1);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut a0[0x22]);
      }
      a0[0x1f] = -1;
      /* kuna: unstructured goto to label_10364b8c8 */ panic!("kuna: unstructured goto to label_10364b8c8");
    }
  }
  v5 = &mut a0[0x1f];
  if *v5 != -1 { // branch-flip
    if ((a0[0x38] == a1[0x19] && (a0[0x39] == a1[0x1a])) && (a0[0x3a] == a1[0x1b])) {
      v1 = a1[10] as *mut ();
      v2 = a1[0xb];
      if (((__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x36],&mut a1[0x17]) != 0 && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a0[0x37],&mut a1[0x18]) != 0)) && (a0[0x2a] == v2)) && (v3 = a0[0x29] as *mut (), memcmp(v3,v1,v2) == 0)) {
// label_10364b8c8:
        if *a1 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1,1);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut a1[3]); // tail-call
        return;
      }
    }
    v4 = *v5;
    v28 = a1[0x18];
    v29 = a1[0x19];
    v30 = a1[0x1a];
    v31 = a1[0x1b];
    v32 = a1[0x1c];
    v33 = a1[0x1d];
    v34 = a1[0x1e];
    v20 = a1[0x10];
    v21 = a1[0x11];
    v22 = a1[0x12];
    v23 = a1[0x13];
    v24 = a1[0x14];
    v25 = a1[0x15];
    v26 = a1[0x16];
    v27 = a1[0x17];
    v12 = a1[8];
    v13 = a1[9];
    v14 = a1[10];
    v15 = a1[0xb];
    v16 = a1[0xc];
    v17 = a1[0xd];
    v18 = a1[0xe];
    v19 = a1[0xf];
    v6 = *a1;
    v7 = a1[1];
    v8 = a1[2];
    v9 = a1[3];
    v10._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
    v11._0_16_ = *(&mut a1[6] as *mut [u8; 16]);
    if v4 != -1 {
      if v4 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[0x20],v4,1);
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut a0[0x22]);
    }
  }
  else {
    v28 = a1[0x18];
    v29 = a1[0x19];
    v30 = a1[0x1a];
    v31 = a1[0x1b];
    v32 = a1[0x1c];
    v33 = a1[0x1d];
    v34 = a1[0x1e];
    v20 = a1[0x10];
    v21 = a1[0x11];
    v22 = a1[0x12];
    v23 = a1[0x13];
    v24 = a1[0x14];
    v25 = a1[0x15];
    v26 = a1[0x16];
    v27 = a1[0x17];
    v12 = a1[8];
    v13 = a1[9];
    v14 = a1[10];
    v15 = a1[0xb];
    v16 = a1[0xc];
    v17 = a1[0xd];
    v18 = a1[0xe];
    v19 = a1[0xf];
    v6 = *a1;
    v7 = a1[1];
    v8 = a1[2];
    v9 = a1[3];
    v10._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
    v11._0_16_ = *(&mut a1[6] as *mut [u8; 16]);
  }
  a0[0x37] = v28;
  a0[0x38] = v29;
  a0[0x39] = v30;
  a0[0x3a] = v31;
  a0[0x3b] = v32;
  a0[0x3c] = v33;
  a0[0x3d] = v34;
  a0[0x2f] = v20;
  a0[0x30] = v21;
  a0[0x31] = v22;
  a0[0x32] = v23;
  a0[0x33] = v24;
  a0[0x34] = v25;
  a0[0x35] = v26;
  a0[0x36] = v27;
  a0[0x27] = v12;
  a0[0x28] = v13;
  a0[0x29] = v14;
  a0[0x2a] = v15;
  a0[0x2b] = v16;
  a0[0x2c] = v17;
  a0[0x2d] = v18;
  a0[0x2e] = v19;
  *v5 = v6;
  a0[0x20] = v7;
  a0[0x21] = v8;
  a0[0x22] = v9;
  a0[0x23] = v10._0_8_;
  a0[0x24] = v10._8_8_;
  a0[0x25] = v11._0_8_;
  a0[0x26] = v11._8_8_;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364b904; symbol: __RNvMs3_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_20InstallationIdentity10is_current
// Demangled: <acp_client::agent_installation::InstallationIdentity>::is_current
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB5_20InstallationIdentity10is_current(mut a0: *mut ()) -> bool // early-return x2
{
  let mut v1: i64; // x22
  let mut v2: *mut (); // x19
  let mut v3: *mut i64; // x8
  let mut v4: u64; // x1 | x23
  let mut v5: u64; // x20
  let mut v6: u64; // x9
  let mut v7: u8; // tmp
  let mut v8: i64; // stack - 0xe0 | x24
  let mut v9: bool; // tmpzr | w0 | w19 | zr
  let mut v10: *mut i64; // x0 | x21 | x9
  let mut v11: i64; // x0
  let mut v12: *mut (); // x0
  let mut v13: i64; // x1
  let mut v14: u64; // x2 | x21
  let mut v15: u64; // d0 | x10
  let mut v16: i64; // stack - 0xe0 | x10 | x24
  let mut v17: u64; // d0 | x11 | x12
  let mut v18: u8; // wzr
  let mut v19: i64; // d0 | x11
  let mut v20: i64; // d0
  let mut v21: [u8; 16]; // x1:x0
  let mut v22: *mut i64; // stack - 0xd8 | x25 | x8
  let mut v23: *mut i64; // stack - 0xd0 | x23
  let mut v24: u64; // stack - 0xc8 | x26
  let mut v25: i64; // d0 | stack - 0xc0
  let mut v26: i64; // q0 | stack - 0xb8
  let mut v27: i64; // d1 | stack - 0xb0
  let mut v28: i64; // q1 | stack - 0xa8
  let mut v29: i64; // d1 | stack - 0xa0
  let mut v30: i64; // q1 | stack - 0x98
  let mut v31: i64; // d0 | stack - 0x90
  let mut v32: i64; // q0 | stack - 0x88
  let mut v33: i64; // d0 | stack - 0x80
  let mut v34: i64; // q0 | stack - 0x78
  let mut v35: i64; // d0 | d1 | ram 0x1096f24c8 | stack - 0x70
  let mut v36: i64; // q0 | q1 | ram 0x1096f24d0 | stack - 0x68
  let mut v37: i64; // d0 | d1 | ram 0x1096f24d8 | stack - 0x60
  let mut v38: i64; // q0 | q1 | ram 0x1096f24e0 | stack - 0x58
  
  v1 = *((a0 as i64 + 0x18) as *mut i64);
  v4 = *((a0 as i64 + 0x20) as *mut u64);
  v14 = *((a0 as i64 + 0x28) as *mut u64);
  v2 = *((a0 as i64 + 8) as *mut *mut ());
  v5 = *((a0 as i64 + 0x10) as *mut u64);
  if *((v1 + 0x48) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v1 + 0x48,v4,0xffffffff);
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapReNtNtCslNuI3ivjBNK_10acp_client18agent_installation18AgentInstallationsNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB15_(&mut v8,v1 + 0x50,v4,v14);
    v16 = v8;
    if v8 != 0 {
      /* kuna: unstructured goto to label_10364b958 */ panic!("kuna: unstructured goto to label_10364b958");
    }
// label_10364baa8:
    v10 = &mut v22[-0x42];
    v16 = *v10;
  }
  else {
    *((v1 + 0x48) as *mut u8) = 0x1;
    __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapReNtNtCslNuI3ivjBNK_10acp_client18agent_installation18AgentInstallationsNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateE11rustc_entryB15_(&mut v8,v1 + 0x50,v4,v14);
    v16 = v8;
    if v8 == 0 {
      /* kuna: unstructured goto to label_10364baa8 */ panic!("kuna: unstructured goto to label_10364baa8");
    }
// label_10364b958:
    v10 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v10[2] as *mut u8) != 0x1 { // branch-flip
      v21 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v13 = SUB168(v21,8);
      v11 = SUB168(v21,0);
      v10[1] = v13;
      *(&mut v10[2] as *mut u8) = 1;
    }
    else {
      v11 = *v10;
      v13 = v10[1];
    }
    *v10 = v11 + 1;
    v38 = dat_1096f24e0;
    v37 = dat_1096f24d8;
    v36 = dat_1096f24d0;
    v35 = dat_1096f24c8;
    v3 = *v23 as *mut i64;
    v6 = v23[1];
    v15 = v6 & v24;
    v19 = *((v3 as i64 + v15) as *mut i64);
    v17 = CONCAT17(-(v19 < 0),CONCAT16(-((((v19 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v19 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v19 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v19 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v19 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v19 as u64) >> 8) as u8) < b'\0'),-((v19 as u8) < b'\0'))))))));
    if v17 == 0 {
      v19 = 8;
      loop {
        v15 = v15 + v19 & v6;
        v20 = *((v3 as i64 + v15) as *mut i64);
        v17 = CONCAT17(-(v20 < 0),CONCAT16(-((((v20 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v20 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v20 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v20 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v20 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v20 as u64) >> 8) as u8) < b'\0'),-((v20 as u8) < b'\0'))))))));
        v19 += 8;
        if !(v17 == 0) {
          break;
        }
      }
    }
    v17 = (v17 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v17 & 0x5555555555555555) << 1;
    v17 = (v17 & 0xcccccccccccccccc) >> 2 | (v17 & 0x3333333333333333) << 2;
    v17 = (v17 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v17 & 0xf0f0f0f0f0f0f0f) << 4;
    v17 = (v17 & 0xff00ff00ff00ff00) >> 8 | (v17 & 0xff00ff00ff00ff) << 8;
    v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
    v15 = v15 + ((LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3) & v6;
    v17 = *((v3 as i64 + v15) as *mut u8) as u64;
    if b'\0' <= *((v3 as i64 + v15) as *mut u8) {
      v19 = *v3;
      v15 = CONCAT17(-(v19 < 0),CONCAT16(-((((v19 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v19 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v19 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v19 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v19 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v19 as u64) >> 8) as u8) < b'\0'),-((v19 as u8) < b'\0'))))))));
      v15 = (v15 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v15 & 0x5555555555555555) << 1;
      v15 = (v15 & 0xcccccccccccccccc) >> 2 | (v15 & 0x3333333333333333) << 2;
      v15 = (v15 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v15 & 0xf0f0f0f0f0f0f0f) << 4;
      v15 = (v15 & 0xff00ff00ff00ff00) >> 8 | (v15 & 0xff00ff00ff00ff) << 8;
      v15 = (v15 & 0xffff0000ffff0000) >> 0x10 | (v15 & 0xffff0000ffff) << 0x10;
      v15 = (LZCOUNT(v15 >> 0x20 | v15 << 0x20) as u64) >> 3;
      v17 = *((v3 as i64 + v15) as *mut u8) as u64;
    }
    v7 = (v24 >> 0x38) as u8;
    *((v3 as i64 + v15) as *mut u8) = v7 >> 1;
    *((v3 as i64 + (v15 - 8 & v6) + 8) as *mut u8) = v7 >> 1;
    v23[2] = v23[2] - (v17 & 1);
    v3 = &mut v3[v15 * -99];
    v3[-99] = v16;
    v3[-0x62] = v22 as i64;
    v3[-0x61] = -1;
    v3[-0x42] = -1;
    v3[-0x23] = -1;
    v3[-0x1a] = -1;
    v3[-0x11] = -1;
    v3[-8] = v33;
    v3[-7] = v34;
    v3[-6] = v35;
    v3[-5] = v36;
    v3[-4] = v37;
    v3[-3] = v38;
    v3[-0x10] = v25;
    v3[-0xf] = v26;
    v3[-0xe] = v27;
    v3[-0xd] = v28;
    v3[-0xc] = v29;
    v3[-0xb] = v30;
    v3[-10] = v31;
    v3[-9] = v32;
    v3[-2] = v11;
    v3[-1] = v13;
    v23[3] = v23[3] + 1;
    v10 = &mut v3[-0x42];
    v16 = *v10;
    v22 = v3;
  }
  if v16 == -1 {
    v10 = &mut v22[-0x61];
    if *v10 == -1 {
      v9 = 1;
      if *((v1 + 0x48) as *mut u8) == 0x1 {
        *((v1 + 0x48) as *mut u8) = v18;
        return 1;
      }
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1 + 0x48,0); // return-dupe
      return v9;
    }
  }
  if v10[2] != v5 { // branch-flip
    v9 = 0;
    if *((v1 + 0x48) as *mut u8) == 0x1 {
      *((v1 + 0x48) as *mut u8) = v18;
      return 0;
    }
  }
  else {
    v12 = v10[1] as *mut ();
    v9 = memcmp(v12,v2,v5) == 0;
    if *((v1 + 0x48) as *mut u8) == 0x1 {
      *((v1 + 0x48) as *mut u8) = v18;
      return v9;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1 + 0x48,0);
  return v9;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364bd7c; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB4_11UpdateCheck3new
// Demangled: <acp_client::agent_installation::UpdateCheck>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client18agent_installationNtB4_11UpdateCheck3new(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: u64, mut a4: u32)
{
  let mut v1: [i32; 2]; // stack - 0x48 | w8
  let mut v2: u64; // stack - 0x58 | x2
  let mut v3: u64; // d1 | x9
  let mut v4: u64; // q0 | stack - 0x40 | x8 | x9
  let mut v5: u64; // q0 | q1
  let mut v6: u32; // stack - 0x50 | w3
  let mut v7: u64; // stack - 0x40 | x9
  
  v2 = a3;
  v6 = a4;
  __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(v1,&mut v2,0,0);
  v4 = a1[1];
  v3 = a1[2];
  v5 = a1[3];
  a0[3] = *a1;
  a0[4] = v4;
  v4 = 0;
  if v1[0] == 0 {
    v4 = v7;
  }
  a0[5] = v3;
  a0[6] = v5;
  v3 = a1[4];
  v5 = a2[1];
  *a0 = *a2;
  a0[1] = v5;
  a0[2] = a2[2];
  a0[7] = v3;
  a0[8] = v4;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364be00; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client8registryNtB4_13RegistryAgent19select_distribution
// Demangled: <acp_client::registry::RegistryAgent>::select_distribution
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client8registryNtB4_13RegistryAgent19select_distribution(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut i32, mut a3: u64, mut a4: *mut i32, mut a5: u64)
{
  let mut v1: *mut (); // x0 | x23
  let mut v2: *mut (); // x0 | x24
  let mut v3: u64; // x25
  let mut v4: [u8; 16]; // x1:x0
  
  if a3 != 7 { // branch-flip
    if a3 != 5 { // branch-flip
      if (a3 as i64) <= -1 {
        v3 = 0;
        /* kuna: unstructured goto to label_10364bee0 */ panic!("kuna: unstructured goto to label_10364bee0");
      }
      if a3 == 0 {
        v1 = 0x1 as *mut ();
// label_10364bfb4:
        if 0 <= (a5 as i64) { // branch-flip
          if a5 == 0 {
            v2 = 0x1 as *mut ();
// label_10364bfec:
            *a0 = 0x8000000000000012;
            a0[1] = a3;
            a0[2] = v1 as u64;
            a0[3] = a3;
            a0[4] = a5;
            a0[5] = v2 as u64;
            a0[6] = a5;
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v3 = 1;
          v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a5,1) as *mut ();
          if v2 != core::ptr::null_mut__ {
            memcpy(v2,a4,a5);
            /* kuna: unstructured goto to label_10364bfec */ panic!("kuna: unstructured goto to label_10364bfec");
          }
        }
        else {
          v3 = 0;
        }
        a1 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a5) as *mut ();
        /* kuna: unstructured goto to label_10364bf4c */ panic!("kuna: unstructured goto to label_10364bf4c");
      }
    }
    else if (*a2 == 0x6f63616d && *(&mut a2[1] as *mut u8) == b's' || (*a2 == 0x756e696c && *(&mut a2[1] as *mut u8) == b'x')) {
      /* kuna: unstructured goto to label_10364bea0 */ panic!("kuna: unstructured goto to label_10364bea0");
    }
  }
  else if *a2 == 0x646e6977 && *((a2 as i64 + 3) as *mut i32) == 0x73776f64 {
// label_10364bea0:
    if a5 == 6 {
      /* kuna: unstructured goto to label_10364beec */ panic!("kuna: unstructured goto to label_10364beec");
    }
    if (a5 == 7 && (*a4 == 0x63726161 && *((a4 as i64 + 3) as *mut i32) == 0x34366863)) {
      /* kuna: unstructured goto to label_10364bf4c */ panic!("kuna: unstructured goto to label_10364bf4c");
    }
  }
  loop {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v3 = 1;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
    if v1 != core::ptr::null_mut__ {
      memcpy(v1,a2,a3);
      /* kuna: unstructured goto to label_10364bfb4 */ panic!("kuna: unstructured goto to label_10364bfb4");
    }
// label_10364bee0:
    v4 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a3);
    a2 = SUB168(v4,8);
    a1 = SUB168(v4,0);
// label_10364beec:
    if !(*a4 != 0x5f363878 || *(&mut a4[1] as *mut i16) != 0x3436) {
      break;
    }
  }
// label_10364bf4c:
  if *((a1 as i64 + 0xf0) as *mut i64) == -1 {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[1],a1);
    *a0 = 0x8000000000000013;
    return;
  }
  *a0 = 0xffffffffffffffff;
  a0[1] = ((a1 as i64 + 0xf0) as *mut i64) as u64;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364c01c; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation12unix_seconds
// Demangled: acp_client::agent_installation::unix_seconds
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation12unix_seconds(mut a0: u64, mut a1: u32) -> u64
{
  let mut v1: u64; // stack - 0x20 | x9
  let mut v2: [i32; 2]; // stack - 0x28 | w8
  let mut v3: u64; // stack - 0x38 | x0
  let mut v4: u32; // stack - 0x30 | w1
  let mut v5: u64; // stack - 0x20 | x9
  
  v3 = a0;
  v4 = a1;
  __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime14duration_since(v2,&mut v3,0,0);
  v1 = 0;
  if v2[0] == 0 {
    v1 = v5;
  }
  return v1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364c060; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation15npm_environment
// Demangled: acp_client::agent_installation::npm_environment
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation15npm_environment(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut (), mut a3: *mut i64) -> u64
{
  let mut v1: *mut i64; // tmp
  let mut v2: *mut u64; // x22
  let mut v3: u64; // tmp
  let mut v4: i32; // tmp
  let mut v5: [u8; 16]; // q1 | stack - 0x110 | stack - 0x118 | x1:x0
  let mut v6: [u8; 16]; // q0 | stack - 0x100 | stack - 0x108
  let mut v7: i64; // stack - 0x200 | x8
  let mut v8: u64; // d0 | stack - 0x118 | stack - 0x138 | w8 | x11
  let mut v9: i64; // stack - 0x1a0 | x8
  let mut v10: u64; // stack - 0x98 | stack - 0xb8 | x11 | x8
  let mut v11: [u8; 16]; // q0 | stack - 0xd0
  let mut v12: i64; // d0 | x0 | x19 | x21
  let mut v13: i64; // stack - 0x1d8 | stack - 0x208 | x1 | x20 | x21 | x28
  let mut v14: u64; // x9
  let mut v15: *mut i64; // x20 | x21 | x23
  let mut v16: u64; // x24 | x25
  let mut v17: i64; // d0 | x1 | x25
  let mut v18: *mut i64; // x21 | x23 | x25 | x26 | x27
  let mut v19: *mut i64; // x23 | x26 | x27
  let mut v20: *mut i64; // x26 | x27
  let mut v21: i64; // d0
  let mut v22: u64; // stack - 0x1f8
  let mut v23: i64; // stack - 0x1e8 | x8
  let mut v24: i64; // stack - 0x1e0 | x8
  let mut v25: i64; // stack - 0x1d8 | x20
  let mut v26: i32; // stack - 0x1b8 | w8
  let mut v27: i32; // stack - 0x1b4 | w0
  let mut v28: i32; // stack - 0x1b0 | w8
  let mut v29: i32; // stack - 0x1ac | w0
  let mut v30: i32; // stack - 0x1a8 | w8
  let mut v31: i32; // stack - 0x1a4 | w0
  let mut v32: u64; // stack - 0x198 | x9
  let mut v33: u64; // stack - 0x190 | stack - 0x78 | x10
  let mut v34: *mut u8; // stack - 0x180 | x0
  let mut v35: i64; // stack - 0x178 | x1
  let mut v36: *mut u8; // stack - 0x170 | x0
  let mut v37: i64; // stack - 0x168 | x1
  let mut v38: *mut u8; // stack - 0x160 | x0
  let mut v39: i64; // stack - 0x158 | x1
  let mut v40: u64; // stack - 0x150 | x0
  let mut v41: i64; // stack - 0x148 | x8
  let mut v42: u64; // q0 | stack - 0x130
  let mut v43: u64; // d1 | stack - 0x108 | stack - 0x128 | stack - 0xb8 | x8
  let mut v44: u64; // q1 | stack - 0x100 | stack - 0x120 | stack - 0xb0 | x9
  let mut v45: u64; // stack - 0x118 | stack - 0x138 | x11
  let mut v46: u64; // stack - 0x110
  let mut v47: u64; // stack - 0x108 | stack - 0x128 | stack - 0xb8 | x8
  let mut v48: u64; // stack - 0x100 | stack - 0x120 | stack - 0xb0 | x9
  let mut v49: u64; // d0 | stack - 0xa8 | stack - 0xf8 | x10
  let mut v50: u64; // q0 | stack - 0xf0
  let mut v51: u64; // d1 | stack - 0xe8
  let mut v52: u64; // q1 | stack - 0xe0
  let mut v53: u64; // stack - 0xd8 | x9
  let mut v54: u64; // stack - 0xc0 | x8
  let mut v55: u64; // stack - 0x100 | stack - 0x120 | stack - 0xb0 | x9
  let mut v56: u64; // stack - 0x1a0 | stack - 0xa8 | x10 | x8
  let mut v57: u64; // stack - 0x198 | stack - 0xa0 | x9
  let mut v58: u64; // stack - 0x98 | stack - 0xb8 | x11
  let mut v59: u64; // stack - 0x90
  let mut v60: i64; // stack - 0x1a0 | stack - 0x88 | x8
  let mut v61: u64; // stack - 0x198 | stack - 0x80 | x9
  let mut v62: u64; // stack - 0x190 | stack - 0x78 | x10
  let mut v63: *mut u64; // stack - 0x70 | x8
  
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v7,*((a2 as i64 + 8) as *mut u64),*((a2 as i64 + 0x10) as *mut u64));
  v10 = 0;
  v56 = 0;
  v15 = *((a1 as i64 + 0x48) as *mut *mut i64);
  v13 = *((a1 as i64 + 0x50) as *mut i64);
  v12 = __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command9env_clear(&mut v7);
  v17 = a3[3];
  if v17 != 0 { // branch-flip
    v18 = *a3 as *mut i64;
    v19 = &mut v18[1];
    v21 = *v18;
    v16 = CONCAT17(-(0 <= v21),CONCAT16(-(b'\0' <= (((v21 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v21 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v21 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v21 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v21 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v21 as u64) >> 8) as u8)),-(b'\0' <= (v21 as u8))))))))) & 0x8080808080808080;
    loop {
      while v16 == 0 {
        v20 = &mut v19[1];
        v21 = *v19;
        v18 = &mut v18[-0x30];
        v16 = CONCAT17(-(0 <= v21),CONCAT16(-(b'\0' <= (((v21 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v21 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v21 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v21 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v21 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v21 as u64) >> 8) as u8)),-(b'\0' <= (v21 as u8))))))))) & 0x8080808080808080;
        v19 = v20;
      }
      v3 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v16 = v16 - 1 & v16;
      v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
      v17 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(v12 + 0x60,v18[-v4 as i64 * 6 + -5],v18[-v4 as i64 * 6 + -4],v18[-v4 as i64 * 6 + -2],v18[-v4 as i64 * 6 + -1]);
      if !(v17 != 0) {
        break;
      }
    }
    v43 = v10;
    v49 = v56;
  }
  else {
    v49 = 0;
    v43 = 0;
    v55 = v14;
  }
  if v43 == 0 {
    v49 = 0;
  }
  v8 = (v43 != 0) as u64;
  v42 = 0;
  v46 = 0;
  v44 = v55;
  v45 = v8;
  v47 = v43;
  v48 = v55;
  v5._0_16_ = __RNvXsk_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_4IterNtNtBb_6string6StringB13_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCslNuI3ivjBNK_10acp_client(&mut v8);
  v17 = SUB168(v5._0_16_,8);
  v12 = SUB168(v5._0_16_,0);
  while v12 != 0 {
    __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v9,*((v12 + 8) as *mut u64),*((v12 + 0x10) as *mut u64),*((v17 + 8) as *mut u64),*((v17 + 0x10) as *mut u64));
    v5._0_16_ = __RNvXsk_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_4IterNtNtBb_6string6StringB13_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCslNuI3ivjBNK_10acp_client(&mut v8);
    v17 = SUB168(v5._0_16_,8);
    v12 = SUB168(v5._0_16_,0);
  }
  v12 = a3[9];
  if v12 != 0 {
    v18 = a3[6] as *mut i64;
    v19 = &mut v18[1];
    v17 = *v18;
    v16 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
    loop {
      while v16 == 0 {
        v20 = &mut v19[1];
        v17 = *v19;
        v18 = &mut v18[-0x30];
        v16 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
        v19 = v20;
      }
      v3 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v16 = v16 - 1 & v16;
      v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
      v12 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v9,v18[-v4 as i64 * 6 + -5],v18[-v4 as i64 * 6 + -4],v18[-v4 as i64 * 6 + -2],v18[-v4 as i64 * 6 + -1]);
      if !(v12 != 0) {
        break;
      }
    }
  }
  if v13 != 0 {
    v18 = &mut v15[v13 * 4];
    loop {
      v13 = *v15;
      if v13 == 0 {
        break;
      }
      v20 = &mut v15[2];
      v1 = &mut v15[3];
      v19 = &mut v15[1];
      v15 = &mut v15[4];
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v9,v13,*v19,*v20,*v1);
      if !(v15 != v18) {
        break;
      }
    }
  }
  v13 = a3[0xf];
  if v13 != 0 {
    v15 = a3[0xc] as *mut i64;
    v18 = &mut v15[1];
    v12 = *v15;
    v16 = CONCAT17(-(0 <= v12),CONCAT16(-(b'\0' <= (((v12 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v12 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v12 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v12 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v12 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v12 as u64) >> 8) as u8)),-(b'\0' <= (v12 as u8))))))))) & 0x8080808080808080;
    loop {
      while v16 == 0 {
        v19 = &mut v18[1];
        v12 = *v18;
        v15 = &mut v15[-0x30];
        v16 = CONCAT17(-(0 <= v12),CONCAT16(-(b'\0' <= (((v12 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v12 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v12 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v12 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v12 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v12 as u64) >> 8) as u8)),-(b'\0' <= (v12 as u8))))))))) & 0x8080808080808080;
        v18 = v19;
      }
      v3 = (v16 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v16 >> 7 & 0xff00ff00ff00ff) << 8;
      v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
      v16 = v16 - 1 & v16;
      v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
      v13 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v9,v15[-v4 as i64 * 6 + -5],v15[-v4 as i64 * 6 + -4],v15[-v4 as i64 * 6 + -2],v15[-v4 as i64 * 6 + -1]);
      if !(v13 != 0) {
        break;
      }
    }
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v10);
  if v9 == 0 {
    v33 = 0;
  }
  v10 = (v9 != 0) as u64;
  v8 = CONCAT71(v8._1_7_,0xff);
  v55 = 0;
  v56 = v9;
  v57 = v32;
  v59 = 0;
  v60 = v9;
  v61 = v32;
  v63 = &mut v8;
  v58 = v10;
  v62 = v33;
  __RINvXs1o_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB7_8BTreeMapNtNtBd_6string6StringB19_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB19_B19_EE9from_iterINtNtB1G_8adapters12GenericShuntINtNtB2X_3map3MapNtNtCs82bWklYMk3w_3std7process11CommandEnvsNCNvNtCslNuI3ivjBNK_10acp_client18agent_installation15npm_environment0EINtNtB1I_6result6ResultNtNtB1I_7convert10InfallibleNtB4s_22AgentInstallationErrorEEEB4u_(v11,&mut v10);
  if v8 as u8 != 0xff { // branch-flip
    a0[8] = v49;
    a0[9] = v50;
    a0[10] = v51;
    a0[0xb] = v52;
    a0[0xc] = v53;
    *a0 = v8;
    a0[1] = v42;
    a0[2] = v43;
    a0[3] = v44;
    v5._8_8_ = v46;
    v5._0_8_ = v45;
    v6._8_8_ = v48;
    v6._0_8_ = v47;
    *(&mut a0[4] as *mut [u8; 16]) = v5._0_16_;
    *(&mut a0[6] as *mut [u8; 16]) = v6._0_16_;
    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(v11);
    *v34 = 0;
  }
  else {
    *(&mut a0[1] as *mut [u8; 16]) = v11._0_16_;
    a0[3] = v54;
    *(a0 as *mut u8) = 0xff;
    *v34 = 0;
  }
  if v35 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v34,v35,1);
  }
  __RNvXs3_NtNtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6common13cstring_arrayNtB5_12CStringArrayNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v7 << 3,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringINtNtCs8Mbv00yxnRz_4core6option6OptionB14_EENtNtNtB1R_3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut v9);
  if (v36 != core::ptr::null_mut__ && (*v36 = 0, v37 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v37,1);
  }
  if (v38 != core::ptr::null_mut__ && (*v38 = 0, v39 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v39,1);
  }
  if v25 != 0 {
    v15 = (v24 + 8) as *mut i64;
    v13 = v25;
    loop {
      v12 = v15[-1];
      v2 = *v15 as *mut u64;
      if *v2 as *mut *const () != core::ptr::null_mut__ {
        (*(*v2 as *mut *const ()))(v12);
      }
      if v2[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v2[1],v2[2]);
      }
      v15 = &mut v15[2];
      v13 -= 1;
      if !(v13 != 0) {
        break;
      }
    }
  }
  if v23 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v23 << 4,8);
  }
  if (v40 != 0 && (v41 != 0)) {
    v40 = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,v41 << 2,4);
  }
  if v26 == 3 {
    v40 = (close(v27) as u32) as u64;
  }
  if v28 == 3 {
    v40 = (close(v29) as u32) as u64;
  }
  if v30 == 3 {
    v40 = (close(v31) as u32) as u64;
  }
  return v40;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364c4c0; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation15verified_launch
// Demangled: acp_client::agent_installation::verified_launch
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation15verified_launch(mut a0: *mut [u8; 16], mut a1: *mut (), mut a2: *mut (), mut a3: *mut (), mut a4: *mut (), mut a5: *mut i64, mut a6: *mut i64, mut a7: u64) // return-dupe
{
  let mut v1: *mut i64; // tmp
  let mut v2: u64; // tmp
  let mut v3: i32; // tmp
  let mut v4: [u8; 16]; // q0 | stack - 0xa0 | stack - 0xa8 | x1:x0
  let mut v5: [u8; 16]; // q1 | stack - 0x238
  let mut v6: [u8; 16]; // q1 | stack - 0x150 | stack - 0x170 | stack - 0x238 | x11
  let mut v7: u64; // d0 | stack - 0x1d8
  let mut v8: u64; // stack - 0xa8
  let mut v9: *mut u64; // stack - 0x90 | x8
  let mut v10: [u8; 17]; // stack - 0x71
  let mut v11: i64; // d0 | x0 | x20 | x23
  let mut v12: i64; // stack - 0x258 | x1 | x20 | x8
  let mut v13: i64; // stack - 0x268 | x8
  let mut v14: i64; // stack - 0x250 | x19 | x8 | x9
  let mut v15: u64; // x19
  let mut v16: *mut [u8; 16]; // x20
  let mut v17: *mut u64; // x20
  let mut v18: *mut i64; // x22 | x23 | x27 | x8
  let mut v19: *mut i64; // x19 | x23 | x24 | x25 | x9
  let mut v20: i64; // d0 | x1 | x24
  let mut v21: *mut i64; // x24 | x25
  let mut v22: *mut i64; // x23 | x24 | x25 | x28
  let mut v23: i64; // d0
  let mut v24: [u8; 16]; // q0 | stack - 0x228
  let mut v25: u64; // d0 | stack - 0x218
  let mut v26: u64; // q0 | stack - 0x210
  let mut v27: u64; // d1 | stack - 0x208
  let mut v28: u64; // q1 | stack - 0x200
  let mut v29: u64; // d1 | stack - 0x1f8
  let mut v30: u64; // q1 | stack - 0x1f0
  let mut v31: u64; // d0 | stack - 0x1e8
  let mut v32: u64; // q0 | stack - 0x1e0
  let mut v33: u64; // q0 | stack - 0x1d0
  let mut v34: u64; // d1 | stack - 0x1c8
  let mut v35: u64; // q1 | stack - 0x1c0
  let mut v36: u64; // d1 | stack - 0x1b8
  let mut v37: u64; // q1 | stack - 0x1b0
  let mut v38: u64; // d0 | stack - 0x1a8
  let mut v39: u64; // q0 | stack - 0x1a0
  let mut v40: u64; // d0 | stack - 0x198
  let mut v41: u64; // q0 | stack - 0x190
  let mut v42: u64; // d1 | stack - 0x188
  let mut v43: u64; // q1 | stack - 0x180
  let mut v44: u64; // stack - 0x178 | x8
  let mut v45: [u8; 16]; // q0 | stack - 0x160 | stack - 0x228
  let mut v46: u64; // d0 | stack - 0x150 | stack - 0x170 | stack - 0x218 | x11
  let mut v47: u64; // q0 | stack - 0x148 | stack - 0x210
  let mut v48: i64; // d1 | stack - 0x140 | stack - 0x160 | stack - 0x208 | x8
  let mut v49: u64; // q1 | stack - 0x138 | stack - 0x158 | stack - 0x200 | x9
  let mut v50: u64; // d1 | stack - 0x130 | stack - 0x1f8 | x10
  let mut v51: u64; // q1 | stack - 0x128 | stack - 0x1f0
  let mut v52: u64; // d0 | stack - 0x120 | stack - 0x1e8
  let mut v53: u64; // q0 | stack - 0x118 | stack - 0x1e0
  let mut v54: u64; // d0 | stack - 0x110 | stack - 0x1d8
  let mut v55: u64; // q0 | stack - 0x108 | stack - 0x1d0
  let mut v56: u64; // d1 | stack - 0x100 | stack - 0x1c8
  let mut v57: u64; // q1 | stack - 0x1c0 | stack - 0xf8
  let mut v58: u64; // d1 | stack - 0x1b8 | stack - 0xf0
  let mut v59: u64; // q1 | stack - 0x1b0 | stack - 0xe8
  let mut v60: u64; // d0 | stack - 0x1a8 | stack - 0xe0
  let mut v61: u64; // q0 | stack - 0x1a0 | stack - 0xd8
  let mut v62: u64; // d0 | stack - 0x198 | stack - 0xd0
  let mut v63: u64; // q0 | stack - 0x190 | stack - 0xc8
  let mut v64: u64; // d1 | stack - 0x188 | stack - 0xc0
  let mut v65: u64; // q1 | stack - 0x180 | stack - 0xb8
  let mut v66: u64; // stack - 0x178 | stack - 0xb0 | x8
  let mut v67: u64; // stack - 0xa0
  let mut v68: u64; // stack - 0x98 | x8
  let mut v69: u64; // stack - 0x88
  let mut v70: u64; // stack - 0x80
  
  if (((a2 != core::ptr::null_mut__ && (a6[0x14] == *((a2 as i64 + 0x10) as *mut i64))) && (a6[0x15] == *((a2 as i64 + 0x18) as *mut i64))) && (((a6[0x16] == *((a2 as i64 + 0x20) as *mut i64) && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a6[0x12]) != 0)) && (__RNvXs1_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut a6[0x13],a2 as i64 + 8) & 1 != 0)))) {
    v18 = (a3 as i64 + 0x20) as *mut i64;
    v19 = (a3 as i64 + 0x28) as *mut i64;
    v16 = (a3 as i64 + 0x30) as *mut [u8; 16];
  }
  else {
    v18 = &mut a6[0x10];
    v19 = &mut a6[0x11];
    v16 = &mut a6[0x1c] as *mut [u8; 16];
  }
  v14 = *v19;
  v13 = *v18;
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(v5,*((a4 as i64 + 8) as *mut u64),*((a4 as i64 + 0x10) as *mut u64));
  v18 = *((a1 as i64 + 0x48) as *mut *mut i64);
  v12 = *((a1 as i64 + 0x50) as *mut i64);
  v11 = __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command9env_clear(v5);
  v20 = a5[3];
  if v20 != 0 {
    v22 = *a5 as *mut i64;
    v19 = &mut v22[1];
    v23 = *v22;
    v15 = CONCAT17(-(0 <= v23),CONCAT16(-(b'\0' <= (((v23 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v23 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v23 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v23 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v23 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v23 as u64) >> 8) as u8)),-(b'\0' <= (v23 as u8))))))))) & 0x8080808080808080;
    loop {
      while v15 == 0 {
        v21 = &mut v19[1];
        v23 = *v19;
        v22 = &mut v22[-0x30];
        v15 = CONCAT17(-(0 <= v23),CONCAT16(-(b'\0' <= (((v23 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v23 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v23 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v23 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v23 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v23 as u64) >> 8) as u8)),-(b'\0' <= (v23 as u8))))))))) & 0x8080808080808080;
        v19 = v21;
      }
      v2 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v15 = v15 - 1 & v15;
      v3 = ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) as i32;
      v20 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(v11 + 0x60,v22[-v3 as i64 * 6 + -5],v22[-v3 as i64 * 6 + -4],v22[-v3 as i64 * 6 + -2],v22[-v3 as i64 * 6 + -1]);
      if !(v20 != 0) {
        break;
      }
    }
  }
  v48 = *(*v16 as *mut i64);
  v49 = *(&mut (*v16)[8] as *mut u64);
  v45._0_16_ = *v16;
  v50 = *(v16[1] as *mut u64);
  if v48 == 0 {
    v50 = 0;
  }
  v46 = CONCAT71(0,v48 != 0);
  v6._8_8_ = 0;
  v6._0_8_ = v46;
  v47 = 0;
  v4._0_16_ = __RNvXsk_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_4IterNtNtBb_6string6StringB13_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCslNuI3ivjBNK_10acp_client(v6);
  v20 = SUB168(v4._0_16_,8);
  v11 = SUB168(v4._0_16_,0);
  while v11 != 0 {
    __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v7,*((v11 + 8) as *mut u64),*((v11 + 0x10) as *mut u64),*((v20 + 8) as *mut u64),*((v20 + 0x10) as *mut u64));
    v4._0_16_ = __RNvXsk_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_4IterNtNtBb_6string6StringB13_ENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCslNuI3ivjBNK_10acp_client(v6);
    v20 = SUB168(v4._0_16_,8);
    v11 = SUB168(v4._0_16_,0);
  }
  v11 = a5[9];
  if v11 != 0 {
    v19 = a5[6] as *mut i64;
    v22 = &mut v19[1];
    v20 = *v19;
    v15 = CONCAT17(-(0 <= v20),CONCAT16(-(b'\0' <= (((v20 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v20 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v20 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v20 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v20 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v20 as u64) >> 8) as u8)),-(b'\0' <= (v20 as u8))))))))) & 0x8080808080808080;
    loop {
      while v15 == 0 {
        v21 = &mut v22[1];
        v20 = *v22;
        v19 = &mut v19[-0x30];
        v15 = CONCAT17(-(0 <= v20),CONCAT16(-(b'\0' <= (((v20 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v20 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v20 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v20 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v20 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v20 as u64) >> 8) as u8)),-(b'\0' <= (v20 as u8))))))))) & 0x8080808080808080;
        v22 = v21;
      }
      v2 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v15 = v15 - 1 & v15;
      v3 = ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) as i32;
      v11 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v7,v19[-v3 as i64 * 6 + -5],v19[-v3 as i64 * 6 + -4],v19[-v3 as i64 * 6 + -2],v19[-v3 as i64 * 6 + -1]);
      if !(v11 != 0) {
        break;
      }
    }
  }
  if v12 != 0 {
    v19 = &mut v18[v12 * 4];
    loop {
      v12 = *v18;
      if v12 == 0 {
        break;
      }
      v21 = &mut v18[2];
      v1 = &mut v18[3];
      v22 = &mut v18[1];
      v18 = &mut v18[4];
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v7,v12,*v22,*v21,*v1);
      if !(v18 != v19) {
        break;
      }
    }
  }
  v12 = a5[0xf];
  if v12 != 0 {
    v18 = a5[0xc] as *mut i64;
    v19 = &mut v18[1];
    v11 = *v18;
    v15 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
    loop {
      while v15 == 0 {
        v22 = &mut v19[1];
        v11 = *v19;
        v18 = &mut v18[-0x30];
        v15 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
        v19 = v22;
      }
      v2 = (v15 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v15 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v15 = v15 - 1 & v15;
      v3 = ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) as i32;
      v12 -= 1;
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v7,v18[-v3 as i64 * 6 + -5],v18[-v3 as i64 * 6 + -4],v18[-v3 as i64 * 6 + -2],v18[-v3 as i64 * 6 + -1]);
      if !(v12 != 0) {
        break;
      }
    }
  }
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v5,a6[0x20],a6[0x21]);
  if v14 != 0 {
    v14 *= 0x18;
    v17 = (v13 + 0x10) as *mut u64;
    loop {
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v5,v17[-1],*v17);
      v17 = &mut v17[3];
      v14 -= 0x18;
      if !(v14 != 0) {
        break;
      }
    }
  }
  __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v5,a6[1],a6[2]);
  v62 = v40;
  v63 = v41;
  v64 = v42;
  v65 = v43;
  v66 = v44;
  v54 = v7;
  v55 = v33;
  v56 = v34;
  v57 = v35;
  v58 = v36;
  v59 = v37;
  v60 = v38;
  v61 = v39;
  v46 = v25;
  v47 = v26;
  v48 = v27;
  v49 = v28;
  v50 = v29;
  v51 = v30;
  v52 = v31;
  v53 = v32;
  v6._0_16_ = v5._0_16_;
  v45._0_16_ = v24._0_16_;
  v8 = 0;
  v67 = 1;
  v70 = 0x60000020;
  v9 = &mut v8;
  v68 = 0;
  v69 = 0x1096f2940;
  if __RNvXNtCsc1a2TbFOje5_6semver7displayNtB4_7VersionNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut a6[0x17],&mut v9) == 0 {
    v4._8_8_ = v67;
    v4._0_8_ = v8;
    *(&mut a0[0xc][8] as *mut [u8; 16]) = v4._0_16_;
    *(&mut a0[0xd][8] as *mut u64) = v68;
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut a0[0xe],&mut a6[9]);
    *(a0[10] as *mut u64) = v62;
    *(&mut a0[10][8] as *mut u64) = v63;
    *(a0[0xb] as *mut u64) = v64;
    *(&mut a0[0xb][8] as *mut u64) = v65;
    *(a0[0xc] as *mut u64) = v66;
    *(a0[6] as *mut u64) = v54;
    *(&mut a0[6][8] as *mut u64) = v55;
    *(a0[7] as *mut u64) = v56;
    *(&mut a0[7][8] as *mut u64) = v57;
    *(a0[8] as *mut u64) = v58;
    *(&mut a0[8][8] as *mut u64) = v59;
    *(a0[9] as *mut u64) = v60;
    *(&mut a0[9][8] as *mut u64) = v61;
    *(a0[2] as *mut u64) = v46;
    *(&mut a0[2][8] as *mut u64) = v47;
    *(a0[3] as *mut i64) = v48;
    *(&mut a0[3][8] as *mut u64) = v49;
    *(a0[4] as *mut u64) = v50;
    *(&mut a0[4][8] as *mut u64) = v51;
    *(a0[5] as *mut u64) = v52;
    *(&mut a0[5][8] as *mut u64) = v53;
    *a0 = v6._0_16_;
    a0[1] = v45._0_16_;
    *(&mut a0[0xf][8] as *mut u64) = a7;
    if *a6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a6[1],*a6,1);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client3npm18InstallationRecordEBF_(&mut a6[3]);
    if a6[0x1f] == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a6[0x20],a6[0x1f],1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyError_parent_waker__not_available_from__Readiness___Did_you_forget_to_call__Readiness::set_waker__ACP_registry_returned_an_unusable_ETagACP_registry_returned_Not_Modified_without_a_cached_validatorpolled_MutexLockFuture_after_completiondescription___is_deprecated__use_Display_,0x37,v10,0x1096f2778,0x1096f2970); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364c954; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation16filesystem_error
// Demangled: acp_client::agent_installation::filesystem_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation16filesystem_error(mut a0: *mut u8, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64)
{
  __RNvXs_NtCsbDOmPPY3Dh7_4path8abs_pathNtB4_7AbsPathNtNtCshxvaOLs88l5_5alloc6borrow7ToOwned8to_owned(&mut a0[8],a3,a4);
  *(&mut a0[0x20] as *mut u64) = a1;
  *(&mut a0[0x28] as *mut u64) = a2;
  *(&mut a0[0x30] as *mut u64) = a5;
  *a0 = 0x11;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364c9a4; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation17installation_name
// Demangled: acp_client::agent_installation::installation_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation17installation_name(mut a0: *mut u8, mut a1: *mut ())
{
  let mut v1: *mut u8; // x0
  let mut v2: *mut (); // x0 | x21
  let mut v3: i64; // x1 | x20
  let mut v4: u64; // x23
  let mut v5: [u8; 16]; // x1:x0
  
  v5 = __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath9file_name(*((a1 as i64 + 8) as *mut u64),*((a1 as i64 + 0x10) as *mut u64));
  v3 = SUB168(v5,8);
  if SUB168(v5,0) != core::ptr::null_mut__ {
    if 0 <= v3 { // branch-flip
      if v3 == 0 {
        v2 = 0x1 as *mut ();
// label_10364ca70:
        *(&mut a0[8] as *mut u64) = v3;
        *(&mut a0[0x10] as *mut *mut ()) = v2;
        *(&mut a0[0x18] as *mut u64) = v3;
        *a0 = 0xff;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v3,1) as *mut ();
      if v2 != core::ptr::null_mut__ {
        memcpy(v2,SUB168(v5,0),v3);
        /* kuna: unstructured goto to label_10364ca70 */ panic!("kuna: unstructured goto to label_10364ca70");
      }
    }
    else {
      v4 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,v3);
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x22,1) as *mut u8;
  if v1 != core::ptr::null_mut__ {
    v1[0x20] = b'm';
    v1[0x21] = b'e';
    *(v1 as *mut u64) = s_107eb5428._89_8_;
    *(&mut v1[8] as *mut u64) = s_107eb5428._97_8_;
    *(&mut v1[0x10] as *mut u64) = s_107eb5428._105_8_;
    *(&mut v1[0x18] as *mut u64) = s_107eb5428._113_8_;
    *a0 = 0xd;
    *(&mut a0[8] as *mut u64) = 0x22;
    *(&mut a0[0x10] as *mut *mut u8) = v1;
    *(&mut a0[0x18] as *mut u64) = 0x22;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x22); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10364caa0; symbol: __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation19listed_distribution
// Demangled: acp_client::agent_installation::listed_distribution
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client18agent_installation19listed_distribution() -> i64
{
  let mut v1: i64; // stack - 0x68 | x8
  let mut v2: i64; // stack - 0x60 | x19
  
  __RNvMNtCslNuI3ivjBNK_10acp_client8registryNtB2_13RegistryIndex5agent(&mut v1);
  if v1 == -1 {
    __RNvMs_NtCslNuI3ivjBNK_10acp_client8registryNtB4_13RegistryAgent19select_distribution(&mut v1,v2,_macos_,5,_aarch64_,7);
    if v1 == -1 {
      return v2 + 0x140;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCslNuI3ivjBNK_10acp_client8registry13RegistryErrorEBF_(&mut v1);
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x103653f98; symbol: __RINvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_13ConnectionLog9push_textNtNtCshxvaOLs88l5_5alloc6string6StringEB7_
// Demangled: <acp_client::connection_log::ConnectionLog>::push_text::<alloc::string::String>
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_13ConnectionLog9push_textNtNtCshxvaOLs88l5_5alloc6string6StringEB7_(mut a0: *mut i64, mut a1: u64, mut a2: *mut i64) // return-dupe x2
{
  let mut v1: [u64; 3]; // stack - 0x100
  let mut v2: *mut u8; // x0 | x23
  let mut v3: *mut u64; // x0 | x20 | x25
  let mut v4: *mut u64; // stack - 0x88 | x0 | x20 | x25
  let mut v5: i64; // x1 | x21
  let mut v6: u64; // x20
  let mut v7: u64; // x22 | x24
  let mut v8: u64; // stack - 0x80 | x22 | x24
  let mut v9: i64; // x1 | x26
  let mut v10: u64; // x27 | x8
  let mut v11: u8; // wzr
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: [u8; 12]; // w1:x0
  let mut v14: [u8; 12]; // w1:x0
  let mut v15: *mut (); // stack - 0x108 | x0 | x21
  let mut v16: u64; // stack - 0xe8
  let mut v17: u64; // stack - 0xd0
  let mut v18: u64; // stack - 0x118 | stack - 0xb8 | x0 | x10
  let mut v19: u32; // stack - 0x120 | stack - 0xb0 | w1 | w9
  let mut v20: u64; // stack - 0xa8 | x0 | x28
  let mut v21: u32; // stack - 0x11c | stack - 0xa0 | w1 | w10
  let mut v22: u32; // stack - 0x90
  let mut v23: *mut u64; // stack - 0x88 | x0 | x20 | x25
  let mut v24: u64; // stack - 0x80 | x22 | x24
  let mut v25: u64; // stack - 0x78
  let mut v26: u8; // stack - 0x70 | w8
  let mut v27: u16; // stack - 0x6f
  let mut v28: u8; // stack - 0x6d
  let mut v29: u8; // stack - 0x6c
  
  v9 = *a0;
  if *((v9 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v9 + 0x10,a1,0xffffffff);
    v15 = a2[1] as *mut ();
    v7 = a2[2];
    v10 = 0;
    if 0x100 <= *((v9 + 0x78) as *mut u64) {
      v10 = *((v9 + 0x78) as *mut u64) - 0x100;
    }
    if v10 < v7 {
      /* kuna: unstructured goto to label_103653ff4 */ panic!("kuna: unstructured goto to label_103653ff4");
    }
// label_103654064:
    if 0 <= (v7 as i64) {
      /* kuna: unstructured goto to label_103654078 */ panic!("kuna: unstructured goto to label_103654078");
    }
    v6 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v7);
// label_103654078:
      if v7 == 0 {
        v8 = 0;
        v2 = 0x1 as *mut u8;
        /* kuna: unstructured goto to label_1036540bc */ panic!("kuna: unstructured goto to label_1036540bc");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,1) as *mut u8;
      if !(v2 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v2,v15,v7);
    v8 = v7;
  }
  else {
    *((v9 + 0x10) as *mut u8) = 0x1;
    v15 = a2[1] as *mut ();
    v7 = a2[2];
    v10 = 0;
    if 0x100 <= *((v9 + 0x78) as *mut u64) {
      v10 = *((v9 + 0x78) as *mut u64) - 0x100;
    }
    if v7 <= v10 {
      /* kuna: unstructured goto to label_103654064 */ panic!("kuna: unstructured goto to label_103654064");
    }
// label_103653ff4:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u8;
    if v2 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v2[0x30] = b'm';
    v2[0x31] = b'i';
    v2[0x32] = b't';
    v2[0x33] = b']';
    *(v2 as *mut u64) = s_107eb5929._46_8_;
    *(&mut v2[8] as *mut u64) = s_107eb5929._54_8_;
    *(&mut v2[0x10] as *mut u64) = s_107eb5929._62_8_;
    *(&mut v2[0x18] as *mut u64) = s_107eb5929._70_8_;
    *(&mut v2[0x20] as *mut u64) = s_107eb5929._78_8_;
    *(&mut v2[0x28] as *mut u64) = s_107eb5929._86_8_;
    v8 = 0x34;
  }
// label_1036540bc:
  v13 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
  v14 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(v9 + 0x38);
  v12 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v8);
  v5 = SUB168(v12,8);
  v3 = SUB168(v12,0);
  if v5 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,v3) as *mut u64;
    if v4 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1036541ec */ panic!("kuna: unstructured goto to label_1036541ec");
    }
// label_103654108:
    *v4 = 1;
    v4[1] = 1;
    memcpy(&mut v4[2],v2,v8);
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v8,1);
    }
    v25 = 0;
    v26 = v10 < v7;
    v29 = a1 as u8;
    v28 = 2;
    v1[0] = 0xffffffffffffffff;
    v16 = 0xffffffffffffffff;
    v17 = 0xffffffffffffffff;
    v22 = 0xffffffff;
    v27 = 0;
    v18 = SUB128(v13,0);
    v19 = SUB124(v13,8);
    v20 = SUB128(v14,0);
    v21 = SUB124(v14,8);
    v23 = v4;
    v24 = v8;
    __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(v9 + 0x18,v1);
    v2 = (v9 + 0x10) as *mut u8;
    if *v2 == 0x1 {
      *v2 = v11;
      v9 = *a2;
      if v9 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v9,1); // return-dupe
      return;
    }
  }
  else {
    v4 = v3;
    if v3 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_103654108 */ panic!("kuna: unstructured goto to label_103654108");
    }
// label_1036541ec:
    v2 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v3,v5) as *mut u8;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0);
  v9 = *a2;
  if v9 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v9,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365b3a8; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState14record_message
// Demangled: <acp_client::connection_log::LogState>::record_message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState14record_message(mut a0: *mut u64, mut a1: u32, mut a2: *mut *mut *mut *mut *mut *mut *mut u64)
{
  let mut v1: u64; // x10 | x8
  let mut v2: bool; // tmp
  let mut v3: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x150 | x0
  let mut v4: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x118 | stack - 0x80 | x1 | x20 | x23 | x25 | x8 | x9
  let mut v5: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x80 | x20 | x23
  let mut v6: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x78 | x21 | x28 | x8
  let mut v7: u8; // stack - 0x119 | stack - 0x85
  let mut v8: bool; // stack - 0x86 | tmpzr | w24 | zr
  let mut v9: *mut i64; // x0 | x20 | x25
  let mut v10: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x110 | stack - 0xd8 | x0 | x1 | x10 | x2 | x21 | x22 | x23 | x24 | x25 | x8
  let mut v11: u64; // stack - 0x148 | x0 | x24
  let mut v12: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0xa0 | x0 | x1 | x21 | x23 | x26 | x28
  let mut v13: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | x0 | x23 | x25 | x26 | x28
  let mut v14: *mut i64; // x0
  let mut v15: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0xe0 | x0 | x14 | x23 | x24 | x26 | x28
  let mut v16: u32; // stack - 0x130 | stack - 0xb8 | w1 | w12 | w13
  let mut v17: u64; // x8
  let mut v18: *mut (); // stack - 0x158 | x8
  let mut v19: u64; // stack - 0x128 | stack - 0xc0 | x0 | x11 | x8 | x9
  let mut v20: u64; // x11 | x9
  let mut v21: i64; // x9
  let mut v22: u32; // w10
  let mut v23: i64; // x10 | x8
  let mut v24: i64; // x11
  let mut v25: i64; // x11
  let mut v26: i64; // x11
  let mut v27: i64; // x11
  let mut v28: i64; // x11
  let mut v29: i64; // x11
  let mut v30: i64; // x11
  let mut v31: i64; // x11
  let mut v32: i64; // x11
  let mut v33: i64; // x11
  let mut v34: i64; // x11
  let mut v35: i64; // x11
  let mut v36: i64; // x11
  let mut v37: i64; // x11
  let mut v38: i64; // x11
  let mut v39: i64; // x11
  let mut v40: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v41: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v42: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v43: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v44: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v45: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v46: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v47: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v48: *mut *mut *mut *mut *mut *mut *mut u64; // x14
  let mut v49: *mut *mut *mut *mut *mut *mut u64; // x20 | x8
  let mut v50: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | stack - 0x118 | x20 | x27
  let mut v51: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x78 | stack - 0x98 | x1 | x21 | x23
  let mut v52: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0x118 | stack - 0x80 | x0 | x22 | x23 | x25 | x8
  let mut v53: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x150 | x0 | x25
  let mut v54: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0xf0 | x1 | x20 | x27
  let mut v55: [u8; 16]; // x1:x0
  let mut v56: [u8; 12]; // w1:x0
  let mut v57: [u8; 12]; // w1:x0
  let mut v58: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0x150 | x0 | x12 | x9
  let mut v59: u64; // stack - 0x148 | x0 | x24 | x8
  let mut v60: u8; // stack - 0x138
  let mut v61: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0x150 | stack - 0x78 | x0 | x14 | x23 | x25 | x26 | x28 | x8 | x9
  let mut v62: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0x70 | x0 | x1 | x11 | x21 | x22 | x23 | x25 | x27
  let mut v63: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | stack - 0x118 | x20 | x27 | x8
  let mut v64: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0x150 | stack - 0xf8 | x0 | x12 | x9
  let mut v65: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0xf0 | x1 | x20 | x27
  let mut v66: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x118 | stack - 0xe8 | x22 | x8
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x110 | stack - 0xe0 | x0 | x14 | x23 | x24 | x26 | x28
  let mut v68: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0xd8 | x2 | x22 | x8
  let mut v69: u64; // stack - 0x148 | stack - 0xd0 | x0 | x24 | x8
  let mut v70: u32; // stack - 0x13c | stack - 0xc8 | w1 | w8
  let mut v71: u64; // stack - 0x128 | stack - 0xc0 | x0 | x11 | x8
  let mut v72: u32; // stack - 0x130 | stack - 0xb8 | w1 | w12 | w13
  let mut v73: i64; // stack - 0xb0 | x11 | x9
  let mut v74: u32; // stack - 0xa8 | w10 | w9
  let mut v75: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0xa0 | x0 | x26 | x28
  let mut v76: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x78 | stack - 0x98 | x1 | x21 | x23
  let mut v77: u64; // stack - 0x90
  let mut v78: u8; // stack - 0x138 | stack - 0x88
  let mut v79: u8; // stack - 0x87 | w10
  let mut v80: u8; // stack - 0x86 | tmpzr | w24 | zr
  let mut v81: u8; // stack - 0x119 | stack - 0x85
  let mut v82: u8; // stack - 0x84
  let mut v83: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x108 | stack - 0x110 | stack - 0x118 | stack - 0x70 | x0 | x23 | x25
  
  v5 = &mut v4 as *mut *mut *mut *mut *mut *mut *mut u64;
  v63 = core::ptr::null_mut__;
  if 0x100 <= a0[0xc] {
    v63 = (a0[0xc] - 0x100) as *mut *mut *mut *mut *mut *mut *mut u64;
  }
  v4 = core::ptr::null_mut__;
  v61 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
  v62 = core::ptr::null_mut__;
  v7 = a1 as u8;
  v9 = __RINvXs7_NtCsyfgCmyKzsM_21agent_client_protocol7jsonrpcNtB6_17RawJsonRpcMessageNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQNtNtCslNuI3ivjBNK_10acp_client14connection_log13LimitedWriterEEB2X_(a2,&mut v5) as *mut i64;
  if v9 != core::ptr::null_mut__ { // branch-flip
    if *v9 != 1 { // branch-flip
      if (*v9 == 0 && (v9[2] != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9[1],v9[2],1);
      }
    }
    else {
      v19 = v9[1] & 3;
      if 2 <= v19 - 2 && v19 != 0 {
        v6 = (v9[1] - 1) as *mut *mut *mut *mut *mut *mut *mut u64;
        v5 = CONCAT71(v5._1_7_,3) as *mut *mut *mut *mut *mut *mut *mut u64;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x28,8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v10 != core::ptr::null_mut__ {
      *(&mut v10[6] as *mut u32) = 0x5d74696d;
      *v10 = s_107eb5929._46_8_ as *mut *mut *mut *mut *mut *mut u64;
      v10[1] = s_107eb5929._54_8_ as *mut *mut *mut *mut *mut *mut u64;
      *(&mut v10[2] as *mut [u8; 16]) = s_107eb5929._62_16_;
      *(&mut v10[4] as *mut [u8; 16]) = s_107eb5929._78_16_;
      if v4 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,v4,1);
      }
// label_10365b59c:
      v60 = 1;
      v51 = 0x34 as *mut *mut *mut *mut *mut *mut *mut u64;
      v52 = 0x34 as *mut *mut *mut *mut *mut *mut *mut u64;
      /* kuna: unstructured goto to label_10365b5a0 */ panic!("kuna: unstructured goto to label_10365b5a0");
    }
// label_10365bccc:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34);
    v10 = a2;
  }
  else {
    v12 = v62;
    v13 = v61;
    v52 = v4;
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v5,v61,v62);
    if v5 as u64 & 1 != 0 { // branch-flip
      if v52 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut *mut *mut *mut *mut *mut *mut u64;
        if v10 != core::ptr::null_mut__ {
          *(&mut v10[6] as *mut u32) = 0x5d74696d;
          *v10 = s_107eb5929._46_8_ as *mut *mut *mut *mut *mut *mut u64;
          v10[1] = s_107eb5929._54_8_ as *mut *mut *mut *mut *mut *mut u64;
          *(&mut v10[2] as *mut [u8; 16]) = s_107eb5929._62_16_;
          *(&mut v10[4] as *mut [u8; 16]) = s_107eb5929._78_16_;
          if v52 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v52,1);
          }
          /* kuna: unstructured goto to label_10365b59c */ panic!("kuna: unstructured goto to label_10365b59c");
        }
        /* kuna: unstructured goto to label_10365bccc */ panic!("kuna: unstructured goto to label_10365bccc");
      }
      v60 = 0;
      v51 = v6;
      v10 = v12;
      v52 = v13;
    }
    else {
      v60 = 0;
      v51 = v12;
      v10 = v13;
    }
// label_10365b5a0:
    v56 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
    v11 = SUB128(v56,0);
    v57 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(&mut a0[4]);
    v16 = SUB124(v57,8);
    v19 = SUB128(v57,0);
    v55 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v51);
    v54 = SUB168(v55,8);
    v13 = SUB168(v55,0);
    if v54 == core::ptr::null_mut__ {
      v12 = v13;
      if v13 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10365b5f0 */ panic!("kuna: unstructured goto to label_10365b5f0");
      }
// label_10365b698:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v13,v54);
// label_10365b6a4:
      v8 = a2[1] == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut u64;
      v52 = &mut a2[2];
      v10 = &mut a2[5][0xc] as *mut *mut *mut *mut *mut *mut *mut u64;
      if !v8 {
        v52 = &mut a2[1];
        v10 = &mut a2[4];
      }
      if (0 <= (*v10 as i64) && ((((v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(v10,_sessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,9) as *mut i64, v9 != core::ptr::null_mut__ || (v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(v10,_session_idoverflow_in_Duration::newcalled__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateinternal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,10) as *mut i64, v9 != core::ptr::null_mut__)) && (*v9 == -0x7ffffffffffffffd)) && (v10 = v9[3] as *mut *mut *mut *mut *mut *mut *mut u64, v10 <= 0x100)))) {
        if v10 != core::ptr::null_mut__ { // branch-flip
          v54 = v9[2] as *mut *mut *mut *mut *mut *mut *mut u64;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut *mut *mut *mut *mut *mut *mut u64;
          if v13 == core::ptr::null_mut__ {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          memcpy(v13,v54,v10 as u64);
          __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id(&mut v5,v52);
          v73 = v27;
        }
        else {
          v13 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
          __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id(&mut v5,v52);
          v73 = v39;
        }
        v52 = v5;
        v15 = v13;
        if v5 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_10365bb34 */ panic!("kuna: unstructured goto to label_10365bb34");
        }
// label_10365b7e0:
        v20 = a0[3];
        if v20 != 0 { // branch-flip
          v17 = *a0;
          v1 = 0;
          if v17 <= a0[2] {
            v1 = v17;
          }
          v21 = a0[2] - v1;
          v23 = v20 - (v17 - v21);
          if v20 < v17 - v21 || v23 == 0 {
            v23 = 0;
            v17 = v21 + v20;
          }
        }
        else {
          v21 = 0;
          v17 = 0;
          v23 = 0;
        }
        v62 = a0[1] as *mut *mut *mut *mut *mut *mut *mut u64;
        v4 = &mut v62[v21];
        v61 = &mut v62[v17];
        v63 = &mut v62[v23];
        v9 = __RINvXs3_NtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque4iterINtB6_4IterINtNtBc_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits12double_ended19DoubleEndedIterator9try_rfolduNCINvNvB2m_5rfind5checkRB19_NCNCNvMs0_B1s_NtB1s_8LogState14record_message00E0INtNtNtB2u_3ops12control_flow11ControlFlowB46_EEB1u_(&mut v4,&mut v5,&mut v7) as *mut i64;
        v73 = v31;
        if v9 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10365bb38 */ panic!("kuna: unstructured goto to label_10365bb38");
        }
        if *((*v9 + 0xa3) as *mut u8) != a1 {
          v14 = (*v9 + 0x28) as *mut i64;
          if *v14 == -1 {
            v2 = 0;
            /* kuna: unstructured goto to label_10365bab0 */ panic!("kuna: unstructured goto to label_10365bab0");
          }
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,v14);
          v2 = 0;
          v50 = v4;
          v73 = v32;
          v54 = v62;
          v58 = v61;
          /* kuna: unstructured goto to label_10365bb4c */ panic!("kuna: unstructured goto to label_10365bb4c");
        }
        v9 = core::ptr::null_mut__;
        v2 = 1;
// label_10365bab0:
        v50 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v66 = v10;
        if v10 == 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_10365bab4 */ panic!("kuna: unstructured goto to label_10365bab4");
        }
// label_10365bb50:
        v10 = v66;
        if !v2 {
          v23 = *v9;
          v20 = *((v23 + 0x68) as *mut u64);
// label_10365bb74:
          v21 = v19 - v20;
          if v20 <= v19 { // branch-flip
// label_10365bb78:
            v22 = *((v23 + 0x70) as *mut u32);
            if v22 <= v16 { // branch-flip
              v22 = v16 - v22;
            }
            else {
              if v21 == 0 {
                /* kuna: unstructured goto to label_10365bba8 */ panic!("kuna: unstructured goto to label_10365bba8");
              }
              v21 -= 1;
              v22 = (v16 + 1000000000) - v22;
            }
            if 1000000000 <= v22 {
              if v21 == -1 {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_overflow_in_Duration::newcalled__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateinternal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,0x19,0x1096f32f0);
                a2 = v10;
                /* kuna: unstructured goto to label_10365bccc */ panic!("kuna: unstructured goto to label_10365bccc");
              }
              v21 += 1;
              v22 += 0xc4653600;
            }
          }
          else {
// label_10365bba8:
            v22 = 0xffffffff;
          }
          v73 = 0;
          if v22 != 0xffffffff {
            v73 = v21;
          }
          v74 = 0;
          if v22 != 0xffffffff {
            v74 = v22;
          }
        }
        else {
          v74 = 0xffffffff;
        }
      }
      else {
        v10 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id(&mut v5,v52);
        v73 = v30;
        v52 = v5;
        v15 = v13;
        if v5 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_10365b7e0 */ panic!("kuna: unstructured goto to label_10365b7e0");
        }
// label_10365bb34:
        v9 = core::ptr::null_mut__;
        v15 = v13;
// label_10365bb38:
        v2 = 1;
        v50 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
// label_10365bb4c:
        v66 = v10;
        if v10 != 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64 {
          /* kuna: unstructured goto to label_10365bb50 */ panic!("kuna: unstructured goto to label_10365bb50");
        }
// label_10365bab4:
        if !v2 {
          if *((*v9 + 0x40) as *mut i64) != -1 {
            __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v4,(*v9 + 0x40) as *mut i64);
            v23 = *v9;
            v20 = *((v23 + 0x68) as *mut u64);
            v15 = v61;
            v66 = v4;
            v10 = v62;
            /* kuna: unstructured goto to label_10365bb74 */ panic!("kuna: unstructured goto to label_10365bb74");
          }
          v23 = *v9;
          v21 = v19 - *((v23 + 0x68) as *mut u64);
          v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
          if v19 >= *((v23 + 0x68) as *mut u64) {
            /* kuna: unstructured goto to label_10365bb78 */ panic!("kuna: unstructured goto to label_10365bb78");
          }
          /* kuna: unstructured goto to label_10365bba8 */ panic!("kuna: unstructured goto to label_10365bba8");
        }
        v74 = 0xffffffff;
        v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
      }
      v79 = 0;
      v61 = v6;
// label_10365bbf0:
      v64 = v58;
      v69 = v59;
      v77 = 0;
      v78 = v60;
      v82 = 7;
      v4 = v52;
      v62 = v83;
      v63 = v50;
      v65 = v54;
      v67 = v15;
      v68 = v10;
      v70 = SUB124(v56,8);
      v71 = v19;
      v72 = v16;
      v75 = v12;
      v76 = v51;
      v80 = v8;
      v81 = a1 as u8;
      __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(a0,&mut v4);
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,v13) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v12 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10365b698 */ panic!("kuna: unstructured goto to label_10365b698");
    }
// label_10365b5f0:
    *v12 = 0x1 as *mut *mut *mut *mut *mut *mut u64;
    v12[1] = 0x1 as *mut *mut *mut *mut *mut *mut u64;
    memcpy(&mut v12[2],v10,v51 as u64);
    v73 = v24;
    if v52 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v52,1);
      v73 = v25;
    }
    v23 = 0;
    if (0x8000000000000001 as *mut *mut *mut *mut *mut *mut u64) <= *a2 {
      v23 = *a2 as i64 + 0x7fffffffffffffff;
    }
    v59 = v11;
    if v23 == 2 {
      /* kuna: unstructured goto to label_10365b6a4 */ panic!("kuna: unstructured goto to label_10365b6a4");
    }
    v10 = a2;
    if v23 != 1 {
      __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id(&mut v4,a2);
      v53 = v62;
      v13 = v61;
      v52 = v4;
      v54 = a2[0xd] as *mut *mut *mut *mut *mut *mut *mut u64;
      v73 = v28; // branch-flip
      if 0x101 <= v54 {
        v49 = a2[3];
        v50 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v3 = v58;
      }
      else if v54 != core::ptr::null_mut__ { // branch-flip
        v49 = a2[0xc];
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,1) as *mut *mut *mut *mut *mut *mut *mut u64;
        if v58 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v54); // return-dupe
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10);
        }
        memcpy(v58,&mut v49[2],v54 as u64);
        v49 = a2[3];
        v50 = v54;
        v73 = v29;
        v3 = v58;
      }
      else {
        v58 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        v49 = a2[3];
        v50 = core::ptr::null_mut__;
        v3 = v58;
      }
      v83 = v53;
      if 0xfffffffffffffffe <= v49 {
// label_10365ba74:
        v58 = v3;
        v10 = &mut a2[3];
        v8 = 0;
        v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v74 = 0xffffffff;
        v79 = 1;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      v10 = &mut a2[3];
      v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(v10,_sessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,9) as *mut i64;
      v73 = v36;
      if v9 == core::ptr::null_mut__ {
        v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(v10,_session_idoverflow_in_Duration::newcalled__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateinternal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,10) as *mut i64;
        v73 = v37;
        v3 = v58;
        if v9 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10365ba74 */ panic!("kuna: unstructured goto to label_10365ba74");
        }
      }
      if (*v9 != -0x7ffffffffffffffd || (v10 = v9[3] as *mut *mut *mut *mut *mut *mut *mut u64, (0x100 as *mut *mut *mut *mut *mut *mut *mut u64) < v10)) {
        v8 = 0;
        v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v74 = 0xffffffff;
        v79 = 1;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      if v10 == core::ptr::null_mut__ {
        v8 = 0;
        v66 = core::ptr::null_mut__;
        v74 = 0xffffffff;
        v79 = 1;
        v15 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      v18 = v9[2] as *mut ();
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut *mut *mut *mut *mut *mut *mut u64;
      if v15 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10);
      }
      memcpy(v15,v18,v10 as u64);
      v79 = 1;
      v73 = v38;
      v66 = v10;
// label_10365ba68:
      v8 = 0;
      v74 = 0xffffffff;
      v10 = v66;
      v83 = v53;
      v61 = v13;
      /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
    }
    v54 = a2[0xb] as *mut *mut *mut *mut *mut *mut *mut u64;
    if (0x100 as *mut *mut *mut *mut *mut *mut *mut u64) < v54 {
      v49 = a2[1];
      v50 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
      v53 = v58;
// label_10365b8f4:
      v83 = v52;
      if v49 > (0xfffffffffffffffd as *mut *mut *mut *mut *mut *mut u64) {
// label_10365b98c:
        v58 = v53;
        v8 = 0;
        v79 = 0;
        v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v74 = 0xffffffff;
        v52 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(&mut a2[1],_sessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,9) as *mut i64;
      v73 = v33;
      if v9 == core::ptr::null_mut__ {
        v9 = __RINvMs3_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE3geteECslNuI3ivjBNK_10acp_client(&mut a2[1],_session_idoverflow_in_Duration::newcalled__Result::unwrap____on_an__Err__valueinternal_error__entered_unreachable_code__invalid_Once_stateinternal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,10) as *mut i64;
        v73 = v34;
        v53 = v58;
        if v9 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10365b98c */ panic!("kuna: unstructured goto to label_10365b98c");
        }
      }
      if (*v9 != -0x7ffffffffffffffd || (v10 = v9[3] as *mut *mut *mut *mut *mut *mut *mut u64, (0x100 as *mut *mut *mut *mut *mut *mut *mut u64) < v10)) {
        v8 = 0;
        v79 = 0;
        v66 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v74 = 0xffffffff;
        v52 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      if v10 == core::ptr::null_mut__ {
        v8 = 0;
        v79 = 0;
        v66 = core::ptr::null_mut__;
        v52 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
        v74 = 0xffffffff;
        v15 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        v61 = v13;
        /* kuna: unstructured goto to label_10365bbf0 */ panic!("kuna: unstructured goto to label_10365bbf0");
      }
      v53 = v9[2] as *mut *mut *mut *mut *mut *mut *mut u64;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v10,1) as *mut *mut *mut *mut *mut *mut *mut u64;
      if v15 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10);
      }
      memcpy(v15,v53,v10 as u64);
      v79 = 0;
      v52 = 0xffffffffffffffff as *mut *mut *mut *mut *mut *mut *mut u64;
      v73 = v35;
      v66 = v10;
      /* kuna: unstructured goto to label_10365ba68 */ panic!("kuna: unstructured goto to label_10365ba68");
    }
    if v54 == core::ptr::null_mut__ {
      v58 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
      v49 = a2[1];
      v50 = core::ptr::null_mut__;
      v53 = v58;
      /* kuna: unstructured goto to label_10365b8f4 */ panic!("kuna: unstructured goto to label_10365b8f4");
    }
    v49 = a2[10];
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v54,1) as *mut *mut *mut *mut *mut *mut *mut u64;
    if v58 != core::ptr::null_mut__ {
      memcpy(v58,&mut v49[2],v54 as u64);
      v49 = a2[1];
      v50 = v54;
      v73 = v26;
      v53 = v58;
      /* kuna: unstructured goto to label_10365b8f4 */ panic!("kuna: unstructured goto to label_10365b8f4");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v54);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v10);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365bcf0; symbol: __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push
// Demangled: <acp_client::connection_log::LogState>::push
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(mut a0: *mut u64, mut a1: *mut [u8; 16])
{
  let mut v1: u64; // x10
  let mut v2: u64; // x8
  let mut v3: [u8; 16]; // q1 | stack - 0xb8 | stack - 0xc0 | x1:x0
  let mut v4: [u8; 16]; // q4 | stack - 0x88 | stack - 0x90
  let mut v5: [u8; 16]; // q0 | stack - 0xe0
  let mut v6: i64; // tmp_ldxn | x1 | x22 | x8 | x9
  let mut v7: *mut u64; // x0 | x21 | x23
  let mut v8: *mut u64; // x0 | x21 | x23
  let mut v9: *mut [u8; 16]; // x0 | x20
  let mut v10: *mut i64; // stack - 0xe0 | x8
  let mut v11: i64; // x8
  let mut v12: u64; // x21 | x8 | x9
  let mut v13: bool; // w9
  let mut v14: i64; // x10 | x9
  let mut v15: i64; // x1 | x10 | x11
  let mut v16: i64; // x10 | x11 | x12
  let mut v17: u64; // x22 | x8 | x9
  let mut v18: u64; // x22
  let mut v19: [u8; 16]; // d2 | q2
  let mut v20: [u8; 16]; // q1 | q3 | stack - 0xd0
  let mut v21: u64; // d0 | stack - 0xc0
  let mut v22: u64; // q0 | stack - 0xb8
  let mut v23: u64; // d1 | d2 | stack - 0xb0
  let mut v24: u64; // q1 | q2 | stack - 0xa8
  let mut v25: u64; // d0 | d3 | stack - 0xa0
  let mut v26: u64; // q0 | q3 | stack - 0x98
  let mut v27: u64; // d1 | stack - 0x90
  let mut v28: u64; // q1 | stack - 0x88
  let mut v29: u64; // d0 | stack - 0x80
  let mut v30: u64; // q0 | stack - 0x78
  let mut v31: u64; // d1 | stack - 0x70
  let mut v32: u64; // q1 | stack - 0x68
  let mut v33: u64; // d0 | d2 | stack - 0x60
  let mut v34: u64; // q0 | q2 | stack - 0x58
  let mut v35: u64; // stack - 0x50 | x8
  
  v12 = a0[0xd] + 1;
  a0[0xd] = v12;
  if __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderyE4sendCslNuI3ivjBNK_10acp_client(&mut a0[6],v12) != 0 {
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_internal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,0x9f,0x1096f33c0);
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(&mut a1[8][8] as *mut u64) = v12;
  if *(*a1 as *mut i64) != -1 { // branch-flip
    v6 = *(a1[1] as *mut i64);
    if *(&mut a1[1][8] as *mut i64) == -1 {
      /* kuna: unstructured goto to label_10365bd70 */ panic!("kuna: unstructured goto to label_10365bd70");
    }
// label_10365bd48:
    v14 = *(&mut a1[2][8] as *mut i64);
    v15 = *(a1[8] as *mut i64);
    if *(a1[3] as *mut i64) == -1 {
      /* kuna: unstructured goto to label_10365bd84 */ panic!("kuna: unstructured goto to label_10365bd84");
    }
// label_10365bd58:
    v16 = *(a1[4] as *mut i64);
  }
  else {
    v6 = 0;
    if *(&mut a1[1][8] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_10365bd48 */ panic!("kuna: unstructured goto to label_10365bd48");
    }
// label_10365bd70:
    v14 = 0;
    v15 = *(a1[8] as *mut i64);
    if *(a1[3] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_10365bd58 */ panic!("kuna: unstructured goto to label_10365bd58");
    }
// label_10365bd84:
    v16 = 0;
  }
  v12 = v15 + v6 + v14 + v16 + 0x100;
  if v12 <= a0[0xc] {
// label_10365bf44:
    v13 = 0;
    v17 = a0[0xb];
    /* kuna: unstructured goto to label_10365bf4c */ panic!("kuna: unstructured goto to label_10365bf4c");
  }
  v3._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,0x34);
  v6 = SUB168(v3._0_16_,8);
  v7 = SUB168(v3._0_16_,0);
  if v6 != 0 { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,v7) as *mut u64;
    if v8 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10365bf00 */ panic!("kuna: unstructured goto to label_10365bf00");
    }
// label_10365bdd4:
    *(&mut v8[8] as *mut u32) = 0x5d74696d;
    *v8 = 1;
    v8[1] = 1;
    *(&mut v8[2] as *mut [u8; 16]) = s_107eb5929._46_16_;
    *(&mut v8[4] as *mut [u8; 16]) = s_107eb5929._62_16_;
    *(&mut v8[6] as *mut [u8; 16]) = s_107eb5929._78_16_;
    v10 = *(&mut a1[7][8] as *mut *mut i64);
    v6 = *v10;
    *v10 = v6 + -1;
    LORelease();
    if v6 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[7][8]);
    }
    *(&mut a1[7][8] as *mut *mut u64) = v8;
    *(a1[8] as *mut u64) = 0x34;
    a1[9][0] = 1;
    v6 = *(*a1 as *mut i64);
    if v6 == -1 {
      /* kuna: unstructured goto to label_10365bf0c */ panic!("kuna: unstructured goto to label_10365bf0c");
    }
    v15 = *(&mut a1[1][8] as *mut i64);
    v14 = *(a1[1] as *mut i64) + 0x134;
    if v15 == -1 {
      /* kuna: unstructured goto to label_10365bf1c */ panic!("kuna: unstructured goto to label_10365bf1c");
    }
// label_10365be48:
    v16 = *(&mut a1[2][8] as *mut i64);
    if *(a1[3] as *mut i64) == -1 {
      /* kuna: unstructured goto to label_10365bf2c */ panic!("kuna: unstructured goto to label_10365bf2c");
    }
// label_10365be54:
    v12 = v16 + v14 + *(a1[4] as *mut i64);
    v17 = a0[0xc];
    if v12 <= v17 {
      /* kuna: unstructured goto to label_10365bf44 */ panic!("kuna: unstructured goto to label_10365bf44");
    }
  }
  else {
    v8 = v7;
    if v7 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_10365bdd4 */ panic!("kuna: unstructured goto to label_10365bdd4");
    }
// label_10365bf00:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v7,v6);
    v6 = v11;
// label_10365bf0c:
    v14 = 0x134;
    v15 = *(&mut a1[1][8] as *mut i64);
    if v15 != -1 {
      /* kuna: unstructured goto to label_10365be48 */ panic!("kuna: unstructured goto to label_10365be48");
    }
// label_10365bf1c:
    v16 = 0;
    if *(a1[3] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_10365be54 */ panic!("kuna: unstructured goto to label_10365be54");
    }
// label_10365bf2c:
    v12 = v16 + v14;
    v17 = a0[0xc];
    if v12 <= v17 {
      /* kuna: unstructured goto to label_10365bf44 */ panic!("kuna: unstructured goto to label_10365bf44");
    }
  }
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),v6,1);
    v15 = *(&mut a1[1][8] as *mut i64);
  }
  *(*a1 as *mut u64) = 0xffffffffffffffff;
  if (v15 != -1 && (v15 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v15,1);
  }
  *(&mut a1[1][8] as *mut u64) = 0xffffffffffffffff;
  v6 = *(a1[3] as *mut i64);
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[3][8] as *mut u64),v6,1);
  }
  *(a1[3] as *mut u64) = 0xffffffffffffffff;
  if *(*a1 as *mut i64) != -1 { // branch-flip
    v6 = *(a1[1] as *mut i64);
    v14 = *(a1[8] as *mut i64);
    if *(&mut a1[1][8] as *mut i64) == -1 {
      /* kuna: unstructured goto to label_10365bf68 */ panic!("kuna: unstructured goto to label_10365bf68");
    }
// label_10365bef0:
    v15 = *(&mut a1[2][8] as *mut i64);
  }
  else {
    v6 = 0;
    v14 = *(a1[8] as *mut i64);
    if *(&mut a1[1][8] as *mut i64) != -1 {
      /* kuna: unstructured goto to label_10365bef0 */ panic!("kuna: unstructured goto to label_10365bef0");
    }
// label_10365bf68:
    v15 = 0;
  }
  v12 = v14 + v6 + v15 + 0x100;
  v13 = v17 < v12;
  v17 = a0[0xb];
// label_10365bf4c:
  if v17 != 0 {
    if !v13 {
      loop {
        v18 = a0[3];
        loop {
          if (v18 < v17 && (a0[10] <= a0[0xc] - v12)) {
            a0[10] = a0[10] + v12;
            v29 = *(a1[6] as *mut u64);
            v30 = *(&mut a1[6][8] as *mut u64);
            v31 = *(a1[7] as *mut u64);
            v32 = *(&mut a1[7][8] as *mut u64);
            v33 = *(a1[8] as *mut u64);
            v34 = *(&mut a1[8][8] as *mut u64);
            v35 = *(a1[9] as *mut u64);
            v21 = *(a1[2] as *mut u64);
            v22 = *(&mut a1[2][8] as *mut u64);
            v23 = *(a1[3] as *mut u64);
            v24 = *(&mut a1[3][8] as *mut u64);
            v25 = *(a1[4] as *mut u64);
            v26 = *(&mut a1[4][8] as *mut u64);
            v27 = *(a1[5] as *mut u64);
            v28 = *(&mut a1[5][8] as *mut u64);
            v5._0_16_ = *a1;
            v20._0_16_ = a1[1];
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut [u8; 16];
            if v9 != core::ptr::null_mut__ {
              *(v9[8] as *mut u64) = v31;
              *(&mut v9[8][8] as *mut u64) = v32;
              *(v9[9] as *mut u64) = v33;
              *(&mut v9[9][8] as *mut u64) = v34;
              v3._8_8_ = v22;
              v3._0_8_ = v21;
              v4._8_8_ = v28;
              v4._0_8_ = v27;
              *(v9[4] as *mut u64) = v23;
              *(&mut v9[4][8] as *mut u64) = v24;
              *(v9[5] as *mut u64) = v25;
              *(&mut v9[5][8] as *mut u64) = v26;
              v19._8_8_ = 1;
              v19._0_8_ = 1;
              v9[6] = v4._0_16_;
              *(v9[7] as *mut u64) = v29;
              *(&mut v9[7][8] as *mut u64) = v30;
              *v9 = v19._0_16_;
              v9[1] = v5._0_16_;
              *(v9[10] as *mut u64) = v35;
              v9[2] = v20._0_16_;
              v9[3] = v3._0_16_;
              v12 = *a0;
              if v18 == v12 {
                __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEE4growB1q_(a0);
                v18 = a0[3];
                v12 = *a0;
              }
              a0[3] = v18 + 1;
              v17 = 0;
              if v12 <= a0[2] + v18 {
                v17 = v12;
              }
              *((a0[1] + ((a0[2] + v18) - v17) * 8) as *mut *mut [u8; 16]) = v9;
              return;
            }
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
          }
          if !(v18 == 0) {
            break;
          }
        }
        v2 = a0[2];
        v17 = v2 + 1;
        v1 = 0;
        if *a0 <= v17 {
          v1 = *a0;
        }
        a0[2] = v17 - v1;
        a0[3] = v18 - 1;
        v10 = *((a0[1] + v2 * 8) as *mut *mut i64);
        v5._0_8_ = v10 as u64;
        if v10[2] != -1 { // branch-flip
          v6 = v10[4];
          v14 = v10[0x12];
          if v10[5] == -1 {
            /* kuna: unstructured goto to label_10365c028 */ panic!("kuna: unstructured goto to label_10365c028");
          }
// label_10365c000:
          v15 = v10[7];
          if v10[8] == -1 {
            /* kuna: unstructured goto to label_10365c038 */ panic!("kuna: unstructured goto to label_10365c038");
          }
// label_10365c00c:
          v16 = v10[10];
        }
        else {
          v6 = 0;
          v14 = v10[0x12];
          if v10[5] != -1 {
            /* kuna: unstructured goto to label_10365c000 */ panic!("kuna: unstructured goto to label_10365c000");
          }
// label_10365c028:
          v15 = 0;
          if v10[8] != -1 {
            /* kuna: unstructured goto to label_10365c00c */ panic!("kuna: unstructured goto to label_10365c00c");
          }
// label_10365c038:
          v16 = 0;
        }
        a0[10] = ((a0[10] - (v15 + v16)) - (v14 + v6)) - 0x100;
        v6 = *v10;
        *v10 = v6 + -1;
        LORelease();
        if v6 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordE9drop_slowBK_(v5);
        }
        v17 = a0[0xb];
      }
    }
  }
  v10 = *(&mut a1[7][8] as *mut *mut i64);
  v6 = *v10;
  *v10 = v6 + -1;
  LORelease();
  if v6 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a1[7][8]);
  }
  v6 = *(*a1 as *mut i64);
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a1 as i64 + 8) as *mut u64),v6,1);
  }
  v6 = *(&mut a1[1][8] as *mut i64);
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(a1[2] as *mut u64),v6,1);
  }
  v6 = *(a1[3] as *mut i64);
  if (v6 != -1 && (v6 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a1[3][8] as *mut u64),v6,1); // tail-call
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365c200; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog12record_frame
// Demangled: <acp_client::connection_log::ConnectionLog>::record_frame
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog12record_frame(mut a0: *mut i64, mut a1: u64, mut a2: *mut u64) // return-dupe
{
  let mut v1: [u8; 16]; // q1 | ram 0x107eb5967 | ram 0x107eb5968 | ram 0x107eb5969 | ram 0x107eb596a | ram 0x107eb596b | ram 0x107eb596c | ram 0x107eb596d | ram 0x107eb596e | ram 0x107eb596f | ram 0x107eb5970 | ram 0x107eb5971 | ram 0x107eb5972 | ram 0x107eb5973 | ram 0x107eb5974 | ram 0x107eb5975 | ram 0x107eb5976 | x1:x0
  let mut v2: [u8; 16]; // q1 | ram 0x107eb5967 | ram 0x107eb5968 | ram 0x107eb5969 | ram 0x107eb596a | ram 0x107eb596b | ram 0x107eb596c | ram 0x107eb596d | ram 0x107eb596e | ram 0x107eb596f | ram 0x107eb5970 | ram 0x107eb5971 | ram 0x107eb5972 | ram 0x107eb5973 | ram 0x107eb5974 | ram 0x107eb5975 | ram 0x107eb5976
  let mut v3: [u8; 16]; // q0 | ram 0x107eb5977 | ram 0x107eb5978 | ram 0x107eb5979 | ram 0x107eb597a | ram 0x107eb597b | ram 0x107eb597c | ram 0x107eb597d | ram 0x107eb597e | ram 0x107eb597f | ram 0x107eb5980 | ram 0x107eb5981 | ram 0x107eb5982 | ram 0x107eb5983 | ram 0x107eb5984 | ram 0x107eb5985 | ram 0x107eb5986 | x1:x0
  let mut v4: [u8; 16]; // q0 | ram 0x107eb5977 | ram 0x107eb5978 | ram 0x107eb5979 | ram 0x107eb597a | ram 0x107eb597b | ram 0x107eb597c | ram 0x107eb597d | ram 0x107eb597e | ram 0x107eb597f | ram 0x107eb5980 | ram 0x107eb5981 | ram 0x107eb5982 | ram 0x107eb5983 | ram 0x107eb5984 | ram 0x107eb5985 | ram 0x107eb5986
  let mut v5: i64; // stack - 0x170 | x1 | x24
  let mut v6: *mut i64; // stack - 0x120 | stack - 0x168 | x10 | x8
  let mut v7: i64; // stack - 0x138 | x23
  let mut v8: *mut u64; // stack - 0x118 | x1 | x21
  let mut v9: *mut *mut u64; // stack - 0x80 | x9
  let mut v10: [*mut u64; 3]; // stack - 0x78 | x22 | x8
  let mut v11: *mut u8; // x0 | x21
  let mut v12: *mut i64; // stack - 0x128 | stack - 0x130 | stack - 0x148 | stack - 0x150 | x0 | x19 | x25 | x26 | x8 | x9
  let mut v13: *mut u64; // stack - 0x108 | stack - 0x110 | stack - 0xa0 | x0 | x1 | x20 | x21 | x22 | x23 | x27
  let mut v14: u64; // x1
  let mut v15: u64; // x8 | x9
  let mut v16: *mut i64; // stack - 0x128 | stack - 0x150 | x26 | x9
  let mut v17: *mut u64; // stack - 0x110 | x0 | x19 | x20 | x21 | x27 | x8
  let mut v18: *mut u64; // stack - 0x110 | stack - 0x118 | x0 | x20 | x21 | x22
  let mut v19: *mut u64; // stack - 0x108 | stack - 0x78 | stack - 0x98 | x0 | x1 | x20 | x22 | x23 | x27
  let mut v20: u64; // x1 | x22
  let mut v21: *mut u64; // stack - 0x108 | stack - 0x98 | stack - 0xa0 | x0 | x1 | x19 | x20 | x22 | x27
  let mut v22: bool; // w23
  let mut v23: *mut (); // x23
  let mut v24: i64; // x1 | x24
  let mut v25: *mut i64; // stack - 0x130 | stack - 0x148 | x25 | x8
  let mut v26: i64; // x1 | x28
  let mut v27: u8; // wzr
  let mut v28: [u8; 12]; // w1:x0
  let mut v29: u8; // stack - 0x158
  let mut v30: *mut i64; // stack - 0x130 | x8
  let mut v31: *mut i64; // stack - 0x128 | x9
  let mut v32: *mut i64; // stack - 0x120 | stack - 0x168 | x10 | x8
  let mut v33: *mut u64; // stack - 0x110 | x0 | x20 | x21
  let mut v34: *mut u64; // stack - 0x108 | x1 | x20 | x22
  let mut v35: i64; // stack - 0x100 | x9
  let mut v36: u64; // stack - 0xe8
  let mut v37: u64; // stack - 0x140 | stack - 0xd0 | x0 | x10 | x23
  let mut v38: u32; // stack - 0xc8 | w1 | w25
  let mut v39: u64; // stack - 0xc0 | x0 | x26
  let mut v40: u32; // stack - 0xb8 | w24
  let mut v41: u32; // stack - 0xa8
  let mut v42: *mut u64; // stack - 0xa0 | x0 | x19 | x23 | x27
  let mut v43: *mut u64; // stack - 0x108 | stack - 0x78 | stack - 0x98 | x1 | x20 | x22
  let mut v44: u64; // stack - 0x90
  let mut v45: u8; // stack - 0x158 | stack - 0x88 | w8
  let mut v46: u16; // stack - 0x87
  let mut v47: u8; // stack - 0x85
  let mut v48: u8; // stack - 0x84
  
  v24 = *a0;
  v20 = a1;
  if *((v24 + 0x10) as *mut u8) == b'\0' {
    *((v24 + 0x10) as *mut u8) = 0x1;
    v15 = *a2 ^ 0x8000000000000000;
    v5 = v24;
    if (*a2 as i64) <= -1 {
      /* kuna: unstructured goto to label_10365c254 */ panic!("kuna: unstructured goto to label_10365c254");
    }
    v15 = 2;
    /* kuna: unstructured goto to label_10365c254 */ panic!("kuna: unstructured goto to label_10365c254");
  }
  loop {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v24 + 0x10,v20,0xffffffff);
    v15 = *a2 ^ 0x8000000000000000;
    v5 = v24;
    if 0 <= (*a2 as i64) {
      v15 = 2;
    }
// label_10365c254:
    if v15 == 0 {
      __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState14record_message(v5 + 0x18,a1 as i32,&mut a2[1]);
      /* kuna: unstructured goto to label_10365c7b4 */ panic!("kuna: unstructured goto to label_10365c7b4");
    }
    if v15 != 1 {
      __RNvMs0_NtCsyfgCmyKzsM_21agent_client_protocol7jsonrpcNtB5_14TransportBatch7entries(&mut v7,a2);
      v6 = v32;
      v25 = v30;
      v12 = v30;
      v16 = v31;
      if v7 == 1 {
        /* kuna: unstructured goto to label_10365c338 */ panic!("kuna: unstructured goto to label_10365c338");
      }
// label_10365c308:
// label_10365c30c:
      v12 = v16;
      if (v12 != core::ptr::null_mut__ && (v12 != v6)) {
        v22 = 0;
        v16 = &mut v12[0x16];
        if *v12 != -1 {
          /* kuna: unstructured goto to label_10365c354 */ panic!("kuna: unstructured goto to label_10365c354");
        }
        loop {
          a2 = &mut v12[1] as *mut u64;
          __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState14record_message(v5 + 0x18,a1 as i32,a2);
          v12 = v25;
          loop {
            v25 = v12;
            if !v22 {
              /* kuna: unstructured goto to label_10365c308 */ panic!("kuna: unstructured goto to label_10365c308");
            }
// label_10365c338:
            v25 = core::ptr::null_mut__;
            if v12 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10365c30c */ panic!("kuna: unstructured goto to label_10365c30c");
            }
            v22 = 1;
            if *v12 == -1 {
              break;
            }
// label_10365c354:
            v35 = 0;
            if 0x100 <= *((v5 + 0x78) as *mut u64) {
              v35 = *((v5 + 0x78) as *mut u64) - 0x100;
            }
            v8 = core::ptr::null_mut__;
            v33 = 0x1 as *mut u64;
            v34 = core::ptr::null_mut__;
            v9 = &mut v8;
            v12 = __RINvXNtNtCsiplOEWqr4uH_10serde_json5value3serNtB5_5ValueNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtB7_3ser10SerializerQNtNtCslNuI3ivjBNK_10acp_client14connection_log13LimitedWriterEEB2e_(&mut v12[0xd],&mut v9) as *mut i64;
            if v12 != core::ptr::null_mut__ { // branch-flip
              if *v12 != 1 { // branch-flip
                if (*v12 == 0 && (v12[2] != 0)) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
                }
              }
              else {
                v15 = v12[1] & 3;
                if 2 <= v15 - 2 && v15 != 0 {
                  v10[0] = (v12[1] - 1) as *mut u64;
                  v9 = CONCAT71(v9._1_7_,3) as *mut *mut u64;
                  __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v10);
                }
              }
              a2 = 0x8 as *mut u64;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x28);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u64;
              if v13 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              *(&mut v13[6] as *mut u32) = 0x5d74696d;
              v2[8] = s_107eb5929[0x46];
              v2[9] = s_107eb5929[0x47];
              v2[10] = s_107eb5929[0x48];
              v2[0xb] = s_107eb5929[0x49];
              v2[0xc] = s_107eb5929[0x4a];
              v2[0xd] = s_107eb5929[0x4b];
              v2[0xe] = s_107eb5929[0x4c];
              v2[0xf] = s_107eb5929[0x4d];
              v2[0] = s_107eb5929[0x3e];
              v2[1] = s_107eb5929[0x3f];
              v2[2] = s_107eb5929[0x40];
              v2[3] = s_107eb5929[0x41];
              v2[4] = s_107eb5929[0x42];
              v2[5] = s_107eb5929[0x43];
              v2[6] = s_107eb5929[0x44];
              v2[7] = s_107eb5929[0x45];
              *v13 = s_107eb5929._46_8_;
              v13[1] = s_107eb5929._54_8_;
              *(&mut v13[2] as *mut [u8; 16]) = v2._0_16_;
              v4[8] = s_107eb5929[0x56];
              v4[9] = s_107eb5929[0x57];
              v4[10] = s_107eb5929[0x58];
              v4[0xb] = s_107eb5929[0x59];
              v4[0xc] = s_107eb5929[0x5a];
              v4[0xd] = s_107eb5929[0x5b];
              v4[0xe] = s_107eb5929[0x5c];
              v4[0xf] = s_107eb5929[0x5d];
              v4[0] = s_107eb5929[0x4e];
              v4[1] = s_107eb5929[0x4f];
              v4[2] = s_107eb5929[0x50];
              v4[3] = s_107eb5929[0x51];
              v4[4] = s_107eb5929[0x52];
              v4[5] = s_107eb5929[0x53];
              v4[6] = s_107eb5929[0x54];
              v4[7] = s_107eb5929[0x55];
              *(&mut v13[4] as *mut [u8; 16]) = v4._0_16_;
              if v8 != core::ptr::null_mut__ { // branch-flip
                a2 = 0x1 as *mut u64;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33);
                v29 = 1;
                v18 = 0x34 as *mut u64;
                v19 = 0x34 as *mut u64;
              }
              else {
// label_10365c518:
                v29 = 1;
                v18 = 0x34 as *mut u64;
                v19 = 0x34 as *mut u64;
              }
            }
            else {
              v21 = v34;
              v17 = v33;
              v18 = v8;
              __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v9,v33,v34);
              if v9 as u64 & 1 != 0 { // branch-flip
                if v18 != 0xffffffffffffffff as *mut u64 {
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u64;
                  if v13 != core::ptr::null_mut__ {
                    *(&mut v13[6] as *mut u32) = 0x5d74696d;
                    v1[8] = s_107eb5929[0x46];
                    v1[9] = s_107eb5929[0x47];
                    v1[10] = s_107eb5929[0x48];
                    v1[0xb] = s_107eb5929[0x49];
                    v1[0xc] = s_107eb5929[0x4a];
                    v1[0xd] = s_107eb5929[0x4b];
                    v1[0xe] = s_107eb5929[0x4c];
                    v1[0xf] = s_107eb5929[0x4d];
                    v1[0] = s_107eb5929[0x3e];
                    v1[1] = s_107eb5929[0x3f];
                    v1[2] = s_107eb5929[0x40];
                    v1[3] = s_107eb5929[0x41];
                    v1[4] = s_107eb5929[0x42];
                    v1[5] = s_107eb5929[0x43];
                    v1[6] = s_107eb5929[0x44];
                    v1[7] = s_107eb5929[0x45];
                    *v13 = s_107eb5929._46_8_;
                    v13[1] = s_107eb5929._54_8_;
                    *(&mut v13[2] as *mut [u8; 16]) = v1._0_16_;
                    v3[8] = s_107eb5929[0x56];
                    v3[9] = s_107eb5929[0x57];
                    v3[10] = s_107eb5929[0x58];
                    v3[0xb] = s_107eb5929[0x59];
                    v3[0xc] = s_107eb5929[0x5a];
                    v3[0xd] = s_107eb5929[0x5b];
                    v3[0xe] = s_107eb5929[0x5c];
                    v3[0xf] = s_107eb5929[0x5d];
                    v3[0] = s_107eb5929[0x4e];
                    v3[1] = s_107eb5929[0x4f];
                    v3[2] = s_107eb5929[0x50];
                    v3[3] = s_107eb5929[0x51];
                    v3[4] = s_107eb5929[0x52];
                    v3[5] = s_107eb5929[0x53];
                    v3[6] = s_107eb5929[0x54];
                    v3[7] = s_107eb5929[0x55];
                    *(&mut v13[4] as *mut [u8; 16]) = v3._0_16_;
                    if v18 != core::ptr::null_mut__ {
                      a2 = 0x1 as *mut u64;
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v18);
                    }
                    /* kuna: unstructured goto to label_10365c518 */ panic!("kuna: unstructured goto to label_10365c518");
                  }
                  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34);
                }
                v29 = 0;
                v13 = v21;
                v18 = v17;
                v19 = v10[0];
              }
              else {
                v29 = 0;
                v13 = v17;
                v19 = v21;
              }
            }
            v28 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
            v1._0_16_ = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(v5 + 0x38);
            v24 = SUB168(v1._0_16_,8);
            v3._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v19);
            v26 = SUB168(v3._0_16_,8);
            v17 = SUB168(v3._0_16_,0);
            v21 = v17;
            if v26 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,v17) as *mut u64;
            }
            if v21 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_10365c76c */ panic!("kuna: unstructured goto to label_10365c76c");
            }
            *v21 = 1;
            v21[1] = 1;
            a2 = v19;
            memcpy(&mut v21[2],v13,v19 as u64);
            if v18 != core::ptr::null_mut__ {
              a2 = 0x1 as *mut u64;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13,v18);
            }
            v44 = 0;
            v48 = 8;
            v8 = 0xffffffffffffffff as *mut u64;
            v35 = -1;
            v36 = 0xffffffffffffffff;
            v40 = SUB164(v1._0_16_,8);
            v41 = 0xffffffff;
            v45 = v29;
            v46 = 0;
            v37 = SUB128(v28,0);
            v38 = SUB124(v28,8);
            v39 = SUB168(v1._0_16_,0);
            v42 = v21;
            v43 = v19;
            v47 = a1 as u8;
            __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(v5 + 0x18,&mut v8);
            v12 = v25;
          }
        }
      }
      /* kuna: unstructured goto to label_10365c7b4 */ panic!("kuna: unstructured goto to label_10365c7b4");
    }
    v18 = a2[3] as *mut u64;
    v17 = core::ptr::null_mut__;
    if 0x100 <= *((v5 + 0x78) as *mut u64) {
      v17 = (*((v5 + 0x78) as *mut u64) - 0x100) as *mut u64;
    }
    if v18 <= v17 { // branch-flip
      if 0 <= (v18 as i64) {
        /* kuna: unstructured goto to label_10365c630 */ panic!("kuna: unstructured goto to label_10365c630");
      }
      v20 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v20,v18);
// label_10365c630:
        if v18 == core::ptr::null_mut__ {
          v21 = core::ptr::null_mut__;
          v11 = 0x1 as *mut u8;
          /* kuna: unstructured goto to label_10365c670 */ panic!("kuna: unstructured goto to label_10365c670");
        }
        v23 = a2[2] as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v20 = 1;
        v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v18,1) as *mut u8;
        if !(v11 == core::ptr::null_mut__) {
          break;
        }
      }
      a2 = v18;
      memcpy(v11,v23,v18 as u64);
      v21 = v18;
    }
    else {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u8;
      if v11 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34);
      }
      v11[0x30] = b'm';
      v11[0x31] = b'i';
      v11[0x32] = b't';
      v11[0x33] = b']';
      *(v11 as *mut u64) = s_107eb5929._46_8_;
      *(&mut v11[8] as *mut u64) = s_107eb5929._54_8_;
      *(&mut v11[0x10] as *mut u64) = s_107eb5929._62_8_;
      *(&mut v11[0x18] as *mut u64) = s_107eb5929._70_8_;
      *(&mut v11[0x20] as *mut u64) = s_107eb5929._78_8_;
      *(&mut v11[0x28] as *mut u64) = s_107eb5929._86_8_;
      v21 = 0x34 as *mut u64;
    }
// label_10365c670:
    v28 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
    v1._0_16_ = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(v5 + 0x38);
    v24 = SUB168(v1._0_16_,8);
    v3._0_16_ = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v21);
    v26 = SUB168(v3._0_16_,8);
    v19 = SUB168(v3._0_16_,0);
    v13 = v19;
    if v26 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v26,v19) as *mut u64;
    }
    if v13 != core::ptr::null_mut__ {
      *v13 = 1;
      v13[1] = 1;
      memcpy(&mut v13[2],v11,v21 as u64);
      if v21 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v21,1);
      }
      v44 = 0;
      v45 = v17 < v18;
      v48 = 8;
      v8 = 0xffffffffffffffff as *mut u64;
      v35 = -1;
      v36 = 0xffffffffffffffff;
      v40 = SUB164(v1._0_16_,8);
      v41 = 0xffffffff;
      v46 = 0;
      v37 = SUB128(v28,0);
      v38 = SUB124(v28,8);
      v39 = SUB168(v1._0_16_,0);
      v42 = v13;
      v43 = v21;
      v47 = a1 as u8;
      __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(v5 + 0x18,&mut v8);
// label_10365c7b4:
      v11 = (v5 + 0x10) as *mut u8;
      if *v11 == 0x1 {
        *v11 = v27;
        return;
      }
      __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v11,0);
      return;
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v19,v26);
// label_10365c76c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v17,v26);
    v20 = v14;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365c800; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr
// Demangled: <acp_client::connection_log::ConnectionLog>::record_stderr
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog13record_stderr(mut a0: *mut i64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: *mut u64; // stack - 0x88 | x0 | x26 | x28
  let mut v2: u64; // x24 | x8
  let mut v3: [u64; 3]; // stack - 0x100
  let mut v4: *mut u8; // x0 | x20
  let mut v5: *mut u64; // x0 | x26 | x28
  let mut v6: *mut (); // x1
  let mut v7: i64; // x1 | x27
  let mut v8: u64; // stack - 0x80 | x19 | x2 | x21
  let mut v9: u64; // x22
  let mut v10: i64; // x23
  let mut v11: u8; // wzr
  let mut v12: [u8; 16]; // x1:x0
  let mut v13: [u8; 12]; // w1:x0
  let mut v14: [u8; 12]; // w1:x0
  let mut v15: u64; // stack - 0xe8
  let mut v16: u64; // stack - 0xd0
  let mut v17: u64; // stack - 0x108 | stack - 0xb8 | x0 | x10
  let mut v18: u32; // stack - 0xb0 | w1 | w22
  let mut v19: u64; // stack - 0xa8 | x0 | x25
  let mut v20: u32; // stack - 0x10c | stack - 0xa0 | w1 | w10
  let mut v21: u32; // stack - 0x90
  let mut v22: *mut u64; // stack - 0x88 | x0 | x26 | x28
  let mut v23: u64; // stack - 0x80 | x19 | x2 | x21
  let mut v24: u64; // stack - 0x78
  let mut v25: u8; // stack - 0x70 | w8
  let mut v26: u32; // s0 | stack - 0x6f
  
  v10 = *a0;
  if *((v10 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v10 + 0x10,a1,0xffffffff);
    v2 = 0;
    if 0x100 <= *((v10 + 0x78) as *mut u64) {
      v2 = *((v10 + 0x78) as *mut u64) - 0x100;
    }
  }
  else {
    *((v10 + 0x10) as *mut u8) = 0x1;
    v2 = 0;
    if 0x100 <= *((v10 + 0x78) as *mut u64) {
      v2 = *((v10 + 0x78) as *mut u64) - 0x100;
    }
  }
  if a2 <= v2 { // branch-flip
    if 0 <= (a2 as i64) {
      /* kuna: unstructured goto to label_10365c8d4 */ panic!("kuna: unstructured goto to label_10365c8d4");
    }
    v9 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v9,a2);
      a1 = v6;
// label_10365c8d4:
      if a2 == 0 {
        v8 = 0;
        v4 = 0x1 as *mut u8;
        /* kuna: unstructured goto to label_10365c914 */ panic!("kuna: unstructured goto to label_10365c914");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = 1;
      v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut u8;
      if !(v4 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v4,a1,a2);
    v8 = a2;
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u8;
    if v4 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v4[0x30] = b'm';
    v4[0x31] = b'i';
    v4[0x32] = b't';
    v4[0x33] = b']';
    *(v4 as *mut u64) = s_107eb5929._46_8_;
    *(&mut v4[8] as *mut u64) = s_107eb5929._54_8_;
    *(&mut v4[0x10] as *mut u64) = s_107eb5929._62_8_;
    *(&mut v4[0x18] as *mut u64) = s_107eb5929._70_8_;
    *(&mut v4[0x20] as *mut u64) = s_107eb5929._78_8_;
    *(&mut v4[0x28] as *mut u64) = s_107eb5929._86_8_;
    v8 = 0x34;
  }
// label_10365c914:
  v13 = __RNvMs5_NtCs82bWklYMk3w_3std4timeNtB5_10SystemTime3now();
  v14 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant7elapsed(v10 + 0x38);
  v12 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,v8);
  v7 = SUB168(v12,8);
  v5 = SUB168(v12,0);
  v1 = v5;
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v7,v5) as *mut u64;
  }
  if v1 != core::ptr::null_mut__ { // branch-flip
    *v1 = 1;
    v1[1] = 1;
    memcpy(&mut v1[2],v4,v8);
    if v8 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v8,1);
    }
    v24 = 0;
    v25 = v2 < a2;
    v3[0] = 0xffffffffffffffff;
    v15 = 0xffffffffffffffff;
    v16 = 0xffffffffffffffff;
    v21 = 0xffffffff;
    v26 = dat_107eb5e10 as u32;
    v17 = SUB128(v13,0);
    v18 = SUB124(v13,8);
    v19 = SUB128(v14,0);
    v20 = SUB124(v14,8);
    v22 = v1;
    v23 = v8;
    __RNvMs0_NtCslNuI3ivjBNK_10acp_client14connection_logNtB5_8LogState4push(v10 + 0x18,v3);
    v4 = (v10 + 0x10) as *mut u8;
    if *v4 == 0x1 {
      *v4 = v11;
      return;
    }
  }
  else {
    v4 = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v7) as *mut u8;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v4,0);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365ca48; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog14snapshot_since
// Demangled: <acp_client::connection_log::ConnectionLog>::snapshot_since
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog14snapshot_since(mut a0: *mut [u8; 16], mut a1: *mut i64, mut a2: u64)
{
  let mut v1: *mut u8; // x0
  let mut v2: u64; // x10 | x12 | x8
  let mut v3: u64; // stack - 0x78 | x1 | x9
  let mut v4: [u8; 16]; // q0 | stack - 0x70
  let mut v5: i64; // stack - 0x58 | x9
  let mut v6: u64; // x8
  let mut v7: u64; // x9
  let mut v8: i64; // x10 | x9
  let mut v9: u64; // x11 | x9
  let mut v10: i64; // x20
  let mut v11: i64; // x11 | x21
  let mut v12: u8; // wzr
  let mut v13: u64; // stack - 0x60 | x10
  let mut v14: i64; // stack - 0x50 | x8
  let mut v15: i64; // stack - 0x48 | x11
  let mut v16: i64; // stack - 0x40 | x10
  let mut v17: *mut u64; // stack - 0x38 | x8
  
  v10 = *a1;
  v3 = a2; // branch-flip
  if *((v10 + 0x10) as *mut u8) != b'\0' {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v10 + 0x10,a2,0xffffffff);
    v9 = *((v10 + 0x30) as *mut u64);
  }
  else {
    *((v10 + 0x10) as *mut u8) = 0x1;
    v9 = *((v10 + 0x30) as *mut u64);
  }
  if v9 != 0 { // branch-flip
    v6 = *((v10 + 0x18) as *mut u64);
    v2 = 0;
    if v6 <= *((v10 + 0x28) as *mut u64) {
      v2 = v6;
    }
    v11 = *((*((*((v10 + 0x20) as *mut i64) + (*((v10 + 0x28) as *mut u64) - v2) * 8) as *mut i64) + 0x98) as *mut i64);
    v2 = 0;
    if v6 <= *((v10 + 0x28) as *mut u64) {
      v2 = v6;
    }
    v7 = *((v10 + 0x28) as *mut u64) - v2;
    v8 = v9 - (v6 - v7);
    if v9 < v6 - v7 || v8 == 0 {
      v8 = 0;
      v6 = v7 + v9;
    }
  }
  else {
    v7 = 0;
    v6 = 0;
    v8 = 0;
    v11 = *((v10 + 0x80) as *mut i64) + 1;
    if *((v10 + 0x80) as *mut i64) == -1 {
      v11 = -1;
    }
  }
  v15 = *((v10 + 0x20) as *mut i64);
  v5 = v15 + v7 * 8;
  v14 = v15 + v6 * 8;
  v16 = v15 + v8 * 8;
  v17 = &mut v3;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecINtNtB6_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6cloned6ClonedINtNtB2N_6filter6FilterINtNtNtNtB6_11collections9vec_deque4iter4IterB11_ENCNvMs_B1k_NtB1k_13ConnectionLog14snapshot_sinces_0EEE9from_iterB1m_(v4,&mut v5);
  v6 = *((v10 + 0x80) as *mut u64);
  v9 = 0;
  if v3 <= v6 {
    v9 = v6 - v3;
  }
  v8 = 0;
  if v13 <= v9 {
    v8 = v9 - v13;
  }
  *a0 = v4._0_16_;
  *(a0[1] as *mut u64) = v13;
  *(&mut a0[1][8] as *mut u64) = v6;
  *(a0[2] as *mut i64) = v11;
  *(&mut a0[2][8] as *mut i64) = v8;
  v1 = (v10 + 0x10) as *mut u8;
  if *v1 == 0x1 {
    *v1 = v12;
    return;
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v1,0);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365cb94; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog5clear
// Demangled: <acp_client::connection_log::ConnectionLog>::clear
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog5clear(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // x1
  let mut v2: *mut u8; // x0
  let mut v3: i64; // x19
  let mut v4: u8; // wzr
  
  v3 = *a0;
  if *((v3 + 0x10) as *mut u8) != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
  }
  else {
    *((v3 + 0x10) as *mut u8) = 0x1;
  }
  __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeINtNtB9_4sync3ArcNtNtCslNuI3ivjBNK_10acp_client14connection_log9LogRecordEE8truncateB1q_(v3 + 0x18,0);
  *((v3 + 0x28) as *mut u64) = 0;
  *((v3 + 0x68) as *mut u64) = 0;
  v1 = *((v3 + 0x80) as *mut i64) + 1;
  *((v3 + 0x80) as *mut i64) = v1;
  if __RNvMs_NtCs5msrwDcjMdD_5watch8snapshotINtB4_6SenderyE4sendCslNuI3ivjBNK_10acp_client(v3 + 0x48,v1) != 0 { // branch-flip
    v2 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_internal_error__entered_unreachable_code__log_retains_its_notification_receiverinvalid_keysessionIdACP_log_entry_exceeds_byte_limitReady_polled_after_completionUndefinedValue_Ready__polled_after_completionAbsPathAbsPathBufdescription___is_deprecated__use_Display_,0x9f,0x1096f33c0) as *mut u8;
  }
  else {
    v2 = (v3 + 0x10) as *mut u8;
    if *v2 == 0x1 {
      *v2 = v4;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2,0); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365cc40; symbol: __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog9subscribe
// Demangled: <acp_client::connection_log::ConnectionLog>::subscribe
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCslNuI3ivjBNK_10acp_client14connection_logNtB4_13ConnectionLog9subscribe(mut a0: u64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: *mut u8; // x20
  let mut v2: i64; // x19
  let mut v3: u8; // wzr
  
  v2 = *a1;
  v1 = (v2 + 0x10) as *mut u8;
  if *v1 != b'\0' { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v2 + 0x10,a2,0xffffffff);
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(a0,v2 + 0x50,*((v2 + 0x60) as *mut u64));
    if *v1 == 0x1 {
      *v1 = v3;
      return;
    }
  }
  else {
    *v1 = 0x1;
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateyE9subscribeCslNuI3ivjBNK_10acp_client(v2 + 0x50,*((v2 + 0x60) as *mut u64));
    if *v1 == 0x1 {
      *v1 = v3;
      return;
    }
  }
  __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v2 + 0x10,0); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10365cce0; symbol: __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id
// Demangled: acp_client::connection_log::bounded_id
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client14connection_log10bounded_id(mut a0: *mut i64, mut a1: u64)
{
  let mut v1: i64; // stack - 0x60 | x20 | x21
  let mut v2: u64; // stack - 0x58 | x21 | x22
  let mut v3: i64; // stack - 0x68 | x1 | x20
  let mut v4: *mut i64; // stack - 0x48 | x9
  let mut v5: [i64; 2]; // stack - 0x40 | x22 | x8
  let mut v6: *mut i64; // x0 | x20
  let mut v7: *mut u8; // x0 | x20 | x22
  let mut v8: u64; // x9
  let mut v9: i64; // stack - 0x60 | stack - 0x68 | x20 | x21
  let mut v10: i64; // stack - 0x58 | stack - 0x60 | x20 | x21 | x22
  let mut v11: i64; // stack - 0x40 | stack - 0x58 | x21 | x22
  let mut v12: i64; // stack - 0x60 | x20 | x21 | x8
  let mut v13: [u8; 16]; // q0 | ram 0x107eb5e00 | stack - 0x58 | x21 | x22
  
  v3 = 0;
  v12 = 1;
  v13._0_16_ = dat_107eb5e00;
  v4 = &mut v3;
  v6 = __RINvXNvNtCskU1X9BMGGpk_28agent_client_protocol_schema3rpcs_1__NtB5_9RequestIdNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQNtNtCslNuI3ivjBNK_10acp_client14connection_log13LimitedWriterEEB2W_(a1,&mut v4) as *mut i64;
  if v6 != core::ptr::null_mut__ {
    if *v6 != 1 { // branch-flip
      if (*v6 == 0 && (v6[2] != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6[1],v6[2],1);
      }
    }
    else {
      v8 = v6[1] & 3;
      if 2 <= v8 - 2 && v8 != 0 {
        v5[0] = v6[1] - 1;
        v4 = CONCAT71(v4._1_7_,3) as *mut i64;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(v5);
      }
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,0x28,8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u8;
    if v7 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7[0x30] = b'm';
    v7[0x31] = b'i';
    v7[0x32] = b't';
    v7[0x33] = b']';
    *(v7 as *mut u64) = s_107eb5929._46_8_;
    *(&mut v7[8] as *mut u64) = s_107eb5929._54_8_;
    *(&mut v7[0x10] as *mut [u8; 16]) = s_107eb5929._62_16_;
    *(&mut v7[0x20] as *mut [u8; 16]) = s_107eb5929._78_16_;
    if v3 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v3,1);
    }
// label_10365ce78:
    *a0 = -1;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x34,1);
    return;
  }
  v1 = v12;
  v9 = v3;
  v2 = v13._0_8_;
  __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(&mut v4,v12,v13._0_8_);
  v10 = v1;
  v11 = v2;
  if v4 as u64 & 1 != 0 {
    if v9 != -1 {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x34,1) as *mut u8;
      if v7 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x34);
      }
      v7[0x30] = b'm';
      v7[0x31] = b'i';
      v7[0x32] = b't';
      v7[0x33] = b']';
      *(v7 as *mut u64) = s_107eb5929._46_8_;
      *(&mut v7[8] as *mut u64) = s_107eb5929._54_8_;
      *(&mut v7[0x10] as *mut [u8; 16]) = s_107eb5929._62_16_;
      *(&mut v7[0x20] as *mut [u8; 16]) = s_107eb5929._78_16_;
      if v9 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v9,1);
      }
      /* kuna: unstructured goto to label_10365ce78 */ panic!("kuna: unstructured goto to label_10365ce78");
    }
    v9 = v1;
    v10 = v2;
    v11 = v5[0];
  }
  *a0 = v9;
  a0[1] = v10;
  a0[2] = v11;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10369d618; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry
// Demangled: <acp_client::allowlist::AgentDefinition>::from_registry
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition13from_registry(mut a0: *mut [u8; 16], mut a1: *mut i64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x80 | stack - 0xc8 | x8
  let mut v2: [u8; 16]; // q0 | stack - 0xa0
  let mut v3: *mut *const (); // stack - 0xc0 | x21
  let mut v4: *mut (); // stack - 0x50 | x22
  let mut v5: [u8; 32]; // stack - 0xf0
  let mut v6: i64; // d1 | stack - 0xc8 | x8
  let mut v7: i64; // d0 | q1 | stack - 0x58 | stack - 0x68 | x1
  let mut v8: u64; // d2 | stack - 0x98
  let mut v9: *mut (); // x0
  let mut v10: i64; // x1 | x20
  let mut v11: u64; // x2
  let mut v12: *mut u64; // x21
  let mut v13: *mut (); // stack - 0xa8 | stack - 0xd0 | x8
  let mut v14: *mut *const (); // d0 | q1 | stack - 0xc0 | x21
  let mut v15: *mut i64; // d0 | q0 | stack - 0xb8 | x22
  let mut v16: *mut *const (); // q0 | stack - 0xb0
  let mut v17: *mut (); // stack - 0x50 | stack - 0xa8 | x8
  let mut v18: u64; // stack - 0x48 | stack - 0xa0 | x8
  let mut v19: u64; // q2 | stack - 0x90
  let mut v20: u64; // stack - 0x88 | x8
  let mut v21: [u8; 16]; // d0 | d1 | q1 | stack - 0x58 | stack - 0x68 | stack - 0x70
  let mut v22: *mut (); // q0 | stack - 0x50 | stack - 0x60 | stack - 0xa8 | x8 | x9
  let mut v23: *mut (); // q0 | stack - 0x50 | stack - 0x60 | x22 | x9
  let mut v24: u64; // stack - 0x48 | x8
  
  if (a1[2] != 10 || (*(a1[1] as *mut i64) != 0x612d656475616c63 || *(&mut (a1[1] as *mut i64)[1] as *mut i16) != 0x7063)) {
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
    *(&mut a0[1][8] as *mut *mut *const ()) = v14;
    *(a0[2] as *mut *mut i64) = v15;
    *(a0[1] as *mut i64) = v6;
    *a0 = dat_107eb7a80;
  }
  else {
    __RNvMCsc1a2TbFOje5_6semverNtB2_7Version5parse(&mut v6,a1[7],a1[8]);
    if v6 != 0 { // branch-flip
      v1._8_8_ = v14 as u64;
      v1._0_8_ = v6;
      v21._8_8_ = v16 as u64;
      v21._0_8_ = v15 as u64;
      v22 = v17;
      v13 = v17;
      if a1[0x1e] != -1 { // branch-flip
        v6 = 0x1096f5710;
        v14 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCslNuI3ivjBNK_10acp_client;
        v16 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v15 = &mut a1[6];
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x1093b19e5,&mut v6);
        v11 = a1[0x20];
        if (v11 == v24 && (v4 = v23, v9 = a1[0x1f] as *mut (), memcmp(v9,v23,v11) == 0)) {
          memcpy(a0,a1,0x138);
          a0[0x14] = v1._0_16_;
          a0[0x15] = v21._0_16_;
          *(a0[0x16] as *mut *mut ()) = v22;
          *(&mut a0[0x13][8] as *mut u64) = 0x1096f5700;
          if v7 == 0 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v7,1);
          return;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
        v17 = v23;
        v16 = v7 as *mut *const ();
        v18 = v24;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v8,&mut a1[0x1e]);
        *(&mut a0[1][8] as *mut *mut i64) = v15;
        *(a0[2] as *mut *mut *const ()) = v16;
        v2._8_8_ = v18;
        v2._0_8_ = v17 as u64;
        *(&mut a0[2][8] as *mut [u8; 16]) = v2._0_16_;
        *(&mut a0[3][8] as *mut u64) = v8;
        *(a0[4] as *mut u64) = v19;
        *(&mut a0[4][8] as *mut u64) = v20;
        *(&mut (*a0)[8] as *mut i64) = v6;
        *(a0[1] as *mut *mut *const ()) = v14;
        *(*a0 as *mut u64) = 0xffffffffffffffff;
      }
      else {
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,a1);
        *(&mut a0[1][8] as *mut *mut *const ()) = v14;
        *(a0[2] as *mut *mut i64) = v15;
        *(a0[1] as *mut i64) = v6;
        *a0 = dat_107eb7a90;
      }
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5);
      __RNvXs0_NtCsc1a2TbFOje5_6semver10identifierNtB5_10IdentifierNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v5 as u64 | 8);
    }
    else {
      v3 = v14;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v1,a1);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v7,&mut a1[6]);
      v22 = v23;
      v21._8_8_ = v7;
      a0[1] = v1._0_16_;
      *(a0[2] as *mut u64) = v21._0_8_;
      *(&mut a0[2][8] as *mut i64) = v7;
      *(a0[3] as *mut *mut ()) = v23;
      *(&mut a0[3][8] as *mut u64) = v24;
      *(a0[4] as *mut *mut *const ()) = v3;
      *(*a0 as *mut u64) = dat_106fe7080;
      *(&mut (*a0)[8] as *mut u64) = dat_106fe7088;
    }
  }
  if *a1 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[1],*a1,1);
  }
  if a1[3] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[4],a1[3],1);
  }
  if a1[6] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[7],a1[6],1);
  }
  if a1[9] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[10],a1[9],1);
  }
  v10 = a1[0xf];
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x10],v10,1);
  }
  v10 = a1[0x12];
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x13],v10,1);
  }
  v10 = a1[0xe];
  if v10 != 0 {
    v12 = (a1[0xd] + 8) as *mut u64;
    loop {
      if v12[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      }
      v12 = &mut v12[3];
      v10 -= 1;
      if !(v10 != 0) {
        break;
      }
    }
  }
  if a1[0xc] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0xd],a1[0xc] * 0x18,8);
  }
  v10 = a1[0x15];
  if v10 != -1 && v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x16],v10,1);
  }
  v10 = a1[0x18];
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x19],v10,1);
  }
  v10 = a1[0x1b];
  if (v10 != -1 && (v10 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1c],v10,1);
  }
  v10 = a1[0x1e];
  if v10 == -1 {
    return;
  }
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x1f],v10,1);
  }
  v10 = a1[0x23];
  if v10 != 0 {
    v12 = (a1[0x22] + 8) as *mut u64;
    loop {
      if v12[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v12,v12[-1],1);
      }
      v12 = &mut v12[3];
      v10 -= 1;
      if !(v10 != 0) {
        break;
      }
    }
  }
  if a1[0x21] != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0x22],a1[0x21] * 0x18,8);
  }
  __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringB14_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCslNuI3ivjBNK_10acp_client(&mut a1[0x24]);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10369da3c; symbol: __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition19select_distribution
// Demangled: <acp_client::allowlist::AgentDefinition>::select_distribution
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCslNuI3ivjBNK_10acp_client9allowlistNtB2_15AgentDefinition19select_distribution()
{
  __RNvMs_NtCslNuI3ivjBNK_10acp_client8registryNtB4_13RegistryAgent19select_distribution(); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x10369e04c; symbol: __RNvNtCslNuI3ivjBNK_10acp_client9allowlist16policy_for_agent
// Demangled: acp_client::allowlist::policy_for_agent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCslNuI3ivjBNK_10acp_client9allowlist16policy_for_agent(mut a0: *mut i64, mut a1: i64) -> u64 // return-dupe
{
  if a1 != 10 {
    return 0;
  }
  if *a0 == 0x612d656475616c63 && *(&mut a0[1] as *mut i16) == 0x7063 {
    return 0x1096f5700;
  }
  return 0;
}

