// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1009b8dd4
// Symbol: __RINvNtCs3D23YHuNlAj_7deltadb7history30validate_history_delta_batchesINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterRNtB2_17HistoryDeltaBatchEECs8hsSsqM5tuH_9delta_app
// Demangled: deltadb::history::validate_history_delta_batches::<alloc::vec::into_iter::IntoIter<&deltadb::history::HistoryDeltaBatch>>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs3D23YHuNlAj_7deltadb7history30validate_history_delta_batchesINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterRNtB2_17HistoryDeltaBatchEECs8hsSsqM5tuH_9delta_app(mut a0: *mut u64) -> u64
{
  let mut v1: *mut u32; // tmp
  let mut v2: *mut u64; // tmp
  let mut v3: i64; // x11
  let mut v4: i64; // x12
  let mut v5: u64; // x13 | x14 | x15
  let mut v6: *mut u64; // tmp
  let mut v7: *mut u64; // tmp
  let mut v8: u8; // w12 | w14
  let mut v9: u16; // tmp
  let mut v10: *mut i64; // x10
  let mut v11: u64; // stack - 0xf0 | x8 | x9
  let mut v12: [u8; 9]; // stack - 0x69
  let mut v13: [u8; 24]; // stack - 0xd8
  let mut v14: u8; // stack - 0xa0 | w12
  let mut v15: [u8; 31]; // stack - 0x88
  let mut v16: bool; // cy | tmpcy
  let mut v17: i32; // w0 | w8
  let mut v18: i64; // x0 | x10 | x13 | x21 | x26 | x8
  let mut v19: u64; // x0 | x20
  let mut v20: u32; // w8 | w9
  let mut v21: i64; // stack - 0xf8 | x12 | x8 | x9
  let mut v22: *mut u64; // x10
  let mut v23: i64; // x11 | x19 | x21
  let mut v24: u64; // stack - 0xe0 | x1 | x10 | x11 | x19 | x2 | x21 | x8 | x9
  let mut v25: *mut u32; // x19
  let mut v26: *mut u32; // x19
  let mut v27: u64; // stack - 0x100 | stack - 0x93 | x11 | x20 | x8
  let mut v28: i64; // x10 | x20 | x8 | x9
  let mut v29: u64; // d0 | stack - 0xc0 | x10 | x11 | x12 | x13 | x21 | x9
  let mut v30: u64; // x22 | x9
  let mut v31: *mut i64; // stack - 0xf8 | x23 | x8 | x9
  let mut v32: *mut i64; // stack - 0xe8 | x0 | x12 | x23 | x8
  let mut v33: *mut i64; // x10 | x24
  let mut v34: [u8; 16]; // q0 | stack - 0xa0
  let mut v35: *mut i64; // stack - 0xe8 | stack - 0xf8 | x10 | x8 | x9
  let mut v36: *mut i64; // stack - 0xe8 | stack - 0xf8 | x0 | x8
  let mut v37: u64; // stack - 0xe0 | x1 | x19 | x21
  let mut v38: u8; // stack - 0xc0 | w11
  let mut v39: [u8; 7]; // stack - 0xbf
  let mut v40: u8; // stack - 0xb8
  let mut v41: u32; // stack - 0xb7
  let mut v42: u32; // stack - 0xb3
  let mut v43: i32; // stack - 0xaf | w15
  let mut v44: [u8; 7]; // stack - 0x9f
  let mut v45: u8; // stack - 0x98
  let mut v46: u32; // stack - 0x97
  let mut v47: u32; // stack - 0x93
  let mut v48: i32; // stack - 0x8f | w16
  
  v31 = a0[1] as *mut i64;
  v33 = a0[3] as *mut i64;
  v29 = v33 as i64 - v31 as i64;
  v24 = v29 * 2;
  if v29 <= 0x7ffffffffffffff8 && v24 < 0x7ffffffffffffff9 {
    /* kuna: unstructured goto to label_1009b8e24 */ panic!("kuna: unstructured goto to label_1009b8e24");
  }
  v27 = 0;
  loop {
    a0 = __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v27,v24) as *mut u64;
// label_1009b8e24:
    if v24 == 0 {
      v11 = 0;
      v36 = 0x8 as *mut i64;
      v27 = *a0;
      v21 = a0[2];
      v32 = v36;
      /* kuna: unstructured goto to label_1009b915c */ panic!("kuna: unstructured goto to label_1009b915c");
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v27 = 8;
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v24,8) as *mut i64;
    if !(v36 == core::ptr::null_mut__) {
      break;
    }
  }
  v11 = v29 >> 3;
  v27 = *a0;
  v21 = a0[2];
  v32 = v36;
// label_1009b915c:
  if v31 != v33 {
    v37 = 0;
// label_1009b8e9c:
    v32 = &mut v31[1];
    v28 = *v31;
    if *((v28 + 0x10) as *mut i64) != 0 {
      if (__RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch14worktree_merge(v28) != 0 && (*((v28 + 0x10) as *mut i64) != 1)) {
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_a_worktree_merge_must_be_the_only_payload_in_its_batchworktree_text_merge_identity_copies_must_have_equal_length_rangesworktree_text_merges_must_be_sorted_and_deduplicated_by_inodeworktree_merge_batch_parent_must_equal_its_encoded_target_parentsetting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x36);
        /* kuna: unstructured goto to label_1009b9128 */ panic!("kuna: unstructured goto to label_1009b9128");
      }
      v18 = __RNvMsi_NtCs3D23YHuNlAj_7deltadb7historyNtB5_17HistoryDeltaBatch14worktree_merge(v28);
      if v18 != 0 {
        v24 = *((v28 + 0x40) as *mut u64);
        v31 = *((v28 + 0x38) as *mut i64) as *mut i64;
        if *((v28 + 0x58) as *mut u64) <= 1 {
          v24 = *((v28 + 0x58) as *mut u64);
          v31 = (v28 + 0x38) as *mut i64;
        }
        v29 = *((v18 + 0xf0) as *mut u64);
        v10 = *((v18 + 0xe8) as *mut i64) as *mut i64;
        if *((v18 + 0x108) as *mut u64) <= 1 {
          v29 = *((v18 + 0x108) as *mut u64);
          v10 = (v18 + 0xe8) as *mut i64;
        }
        if v24 != v29 {
// label_1009b91fc:
          v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_worktree_merge_batch_parent_must_equal_its_encoded_target_parentsetting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x40);
          /* kuna: unstructured goto to label_1009b9128 */ panic!("kuna: unstructured goto to label_1009b9128");
        }
        if v24 != 0 {
          v23 = 0;
          loop {
            if (*((v31 as i64 + v23) as *mut i64) != *((v10 as i64 + v23) as *mut i64) || (v8 = *((v31 as i64 + v23 + 8) as *mut u8), v8 != *((v10 as i64 + v23 + 8) as *mut u8))) {
              /* kuna: unstructured goto to label_1009b91fc */ panic!("kuna: unstructured goto to label_1009b91fc");
            }
            if v8 != b'\0' { // branch-flip
              if *((v31 as i64 + v23 + 0x11) as *mut i64) != *((v10 as i64 + v23 + 0x11) as *mut i64) || *((v31 as i64 + v23 + 9) as *mut i64) != *((v10 as i64 + v23 + 9) as *mut i64) {
                /* kuna: unstructured goto to label_1009b91fc */ panic!("kuna: unstructured goto to label_1009b91fc");
              }
            }
            else if (*((v31 as i64 + v23 + 9) as *mut i64) != *((v10 as i64 + v23 + 9) as *mut i64) || *((v31 as i64 + v23 + 0x11) as *mut i64) != *((v10 as i64 + v23 + 0x11) as *mut i64)) || *((v31 as i64 + v23 + 0x19) as *mut i32) != *((v10 as i64 + v23 + 0x19) as *mut i32) {
              /* kuna: unstructured goto to label_1009b91fc */ panic!("kuna: unstructured goto to label_1009b91fc");
            }
            v23 += 0x20;
            v24 -= 1;
            if !(v24 != 0) {
              break;
            }
          }
        }
        v23 = *((v18 + 8) as *mut i64);
        v18 = *((v18 + 0x10) as *mut i64);
        v30 = 1;
        v25 = (v23 + 0xb0) as *mut u32;
// label_1009b8fc8:
        while  {
          v30 -= 1;
          2 <= ((v18 + v30) as u64)
        } {
          v24 = *(&mut v25[-0x20] as *mut u64);
          v29 = *(&mut v25[-8] as *mut u64);
          v20 = (v29 < v24) as u32;
          if v24 < v29 {
            v20 = 0xffffffff;
          }
          if v24 == v29 {
            v20 = *(&mut v25[-0x1e] as *mut u8) as u32 - *(&mut v25[-6] as *mut u8) as u32;
            if v20 & 0xff == 0 {
              v24 = 0x10;
              if *(&mut v25[-0x1e] as *mut u8) == 0 {
                v24 = 0x14;
              }
              v17 = memcmp((v25 as i64 + -0x77) as *mut (),(v25 as i64 + -0x17) as *mut (),v24);
              v20 = (0 < v17) as u32;
              if v17 <= -1 {
                v20 = 0xffffffff;
              }
            }
          }
          if v20 & 0xff == 0 {
            /* kuna: unstructured goto to label_1009b902c */ panic!("kuna: unstructured goto to label_1009b902c");
          }
          v25 = &mut v25[0x18];
          if v20 >> 7 & 1 == 0 {
            /* kuna: unstructured goto to label_1009b91d0 */ panic!("kuna: unstructured goto to label_1009b91d0");
          }
        }
        if v18 != 0 {
          v18 = v23 + v18 * 0x60;
          loop {
            v22 = *((v23 + 0x20) as *mut *mut u64);
            v31 = (v23 + 0x28) as *mut i64;
            v23 += 0x60;
            v30 = *v31 << 5;
            while v30 != 0 {
              v24 = *v22;
              v6 = &mut v22[1];
              v2 = &mut v22[2];
              v7 = &mut v22[3];
              v22 = &mut v22[4];
              v3 = 0;
              if v24 <= *v6 {
                v3 = *v6 - v24;
              }
              v4 = 0;
              if *v2 <= *v7 {
                v4 = *v7 - *v2;
              }
              v30 -= 0x20;
              if v3 != v4 {
                v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_worktree_text_merge_identity_copies_must_have_equal_length_rangesworktree_text_merges_must_be_sorted_and_deduplicated_by_inodeworktree_merge_batch_parent_must_equal_its_encoded_target_parentsetting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x41);
                /* kuna: unstructured goto to label_1009b9128 */ panic!("kuna: unstructured goto to label_1009b9128");
              }
            }
            if !(v23 != v18) {
              break;
            }
          }
        }
      }
      v18 = 0;
      if *((v28 + 0x10) as *mut i64) != 0 {
        v23 = *((v28 + 0x10) as *mut i64) * 0x110;
        v18 = *((v28 + 8) as *mut i64) + 0x28;
// label_1009b90c4:
        if (*((v18 + -0x28) as *mut i64) != -0x7fffffffffffffec || (__RNvMs3_NtCs3D23YHuNlAj_7deltadb3gitNtB5_10GitVersion9is_unborn(v18) & 1 == 0)) {
          /* kuna: unstructured goto to label_1009b90b8 */ panic!("kuna: unstructured goto to label_1009b90b8");
        }
        v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_setting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x3e);
// label_1009b91e8:
        if v21 == 0 {
          /* kuna: unstructured goto to label_1009b9194 */ panic!("kuna: unstructured goto to label_1009b9194");
        }
        /* kuna: unstructured goto to label_1009b912c */ panic!("kuna: unstructured goto to label_1009b912c");
      }
      /* kuna: unstructured goto to label_1009b90e4 */ panic!("kuna: unstructured goto to label_1009b90e4");
    }
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_history_deltas_must_contain_at_least_one_payloada_worktree_merge_must_be_the_only_payload_in_its_batchworktree_text_merge_identity_copies_must_have_equal_length_rangesworktree_text_merges_must_be_sorted_and_deduplicated_by_inodeworktree_merge_batch_parent_must_equal_its_encoded_target_parentsetting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x30);
    /* kuna: unstructured goto to label_1009b9128 */ panic!("kuna: unstructured goto to label_1009b9128");
  }
  v37 = 0;
  v24 = 0;
  v36 = v32;
// label_1009b9164:
  if v21 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v21 << 3,8);
    v24 = v37;
  }
  v44 = ((v12 as u64) >> 8) as [u8; 7];
  v14 = v12 as u8;
  if 1 < v24 {
    if 0x15 <= v24 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTRNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchyENCINvMB6_SBT_20sort_unstable_by_keyTNtNtBZ_5delta7ActorIdyyENCINvBX_30validate_history_delta_batchesINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterBU_EE0E0EBZ_(v36,v24,&mut v14);
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTRNtNtCs3D23YHuNlAj_7deltadb7history17HistoryDeltaBatchyENCINvMB8_SB1m_20sort_unstable_by_keyTNtNtB1s_5delta7ActorIdyyENCINvB1q_30validate_history_delta_batchesINtNtNtCshxvaOLs88l5_5alloc3vec9into_iter8IntoIterB1n_EE0E0ECs8hsSsqM5tuH_9delta_app(v36,v24,1,&mut v14);
    }
    if 2 <= v37 {
      v24 = v37;
      v35 = v36;
      loop {
        v31 = &mut v35[2];
        v21 = *v31;
        v28 = *v35;
        v29 = *((v28 + 0x20) as *mut u64);
        v39 = (v29 >> 8) as [u8; 7];
        v38 = v29 as u8;
        v41 = ((*((v28 + 0x28) as *mut u64) as u64) >> 8) as u32;
        v40 = *((v28 + 0x28) as *mut u64) as u8;
        v43 = ((*((v28 + 0x2d) as *mut u64) as u64) >> 0x20) as i32;
        v42 = *((v28 + 0x2d) as *mut u64) as u32;
        v34 = *((v21 + 0x20) as *mut [u8; 16]);
        v46 = SUB164(v34,9);
        v45 = SUB161(v34,8);
        v44 = SUB167(v34,1);
        v14 = SUB161(v34,0);
        v27 = *((v21 + 0x2d) as *mut u64);
        v48 = ((v27 as u64) >> 0x20) as i32;
        v47 = v27 as u32;
        if v38 == v14 {
          if v29 & 1 != 0 { // branch-flip
            if CONCAT44(v42,v41) == CONCAT44(v47,v46) && CONCAT17(v40,v39) == SUB168(v34,1) {
// label_1009b9384:
              if (v35[3] as u64) <= *((v28 + 0x18) as *mut u64) {
                if (*((v28 + 0x18) as *mut u64) == *((v21 + 0x18) as *mut u64) && (*((v28 + 0x20) as *mut u8) == *((v21 + 0x20) as *mut u8))) {
                  if *((v28 + 0x20) as *mut u8) != b'\0' { // branch-flip
                    if *((v28 + 0x29) as *mut i64) == *((v21 + 0x29) as *mut i64) && *((v28 + 0x21) as *mut i64) == *((v21 + 0x21) as *mut i64) {
// label_1009b9404:
                      v29 = *((v28 + 0x40) as *mut u64);
                      v33 = *((v28 + 0x38) as *mut i64) as *mut i64;
                      if *((v28 + 0x58) as *mut u64) <= 1 {
                        v29 = *((v28 + 0x58) as *mut u64);
                        v33 = (v28 + 0x38) as *mut i64;
                      }
                      v5 = *((v21 + 0x40) as *mut u64);
                      v32 = *((v21 + 0x38) as *mut i64) as *mut i64;
                      if *((v21 + 0x58) as *mut u64) <= 1 {
                        v5 = *((v21 + 0x58) as *mut u64);
                        v32 = (v21 + 0x38) as *mut i64;
                      }
                      if v29 == v5 {
                        if v29 != 0 {
                          v18 = 0;
                          loop {
                            if (*((v33 as i64 + v18) as *mut i64) != *((v32 as i64 + v18) as *mut i64) || (v8 = *((v33 as i64 + v18 + 8) as *mut u8), v8 != *((v32 as i64 + v18 + 8) as *mut u8))) {
                              /* kuna: unstructured goto to label_1009bac64 */ panic!("kuna: unstructured goto to label_1009bac64");
                            }
                            if v8 != b'\0' { // branch-flip
                              if *((v33 as i64 + v18 + 0x11) as *mut i64) != *((v32 as i64 + v18 + 0x11) as *mut i64) || *((v33 as i64 + v18 + 9) as *mut i64) != *((v32 as i64 + v18 + 9) as *mut i64) {
                                /* kuna: unstructured goto to label_1009bac64 */ panic!("kuna: unstructured goto to label_1009bac64");
                              }
                            }
                            else if (*((v33 as i64 + v18 + 9) as *mut i64) != *((v32 as i64 + v18 + 9) as *mut i64) || *((v33 as i64 + v18 + 0x11) as *mut i64) != *((v32 as i64 + v18 + 0x11) as *mut i64)) || *((v33 as i64 + v18 + 0x19) as *mut i32) != *((v32 as i64 + v18 + 0x19) as *mut i32) {
                              /* kuna: unstructured goto to label_1009bac64 */ panic!("kuna: unstructured goto to label_1009bac64");
                            }
                            v18 += 0x20;
                            v29 -= 1;
                            if !(v29 != 0) {
                              break;
                            }
                          }
                        }
                        if *((v28 + 0x10) as *mut i64) == *((v21 + 0x10) as *mut i64) {
                          if *((v28 + 0x10) as *mut i64) == 0 {
                            /* kuna: unstructured goto to label_1009b930c */ panic!("kuna: unstructured goto to label_1009b930c");
                          }
                          v24 = **((v28 + 8) as *mut *mut u64) ^ 0x8000000000000000;
                          if 0 <= (**((v28 + 8) as *mut *mut u64) as i64) {
                            v24 = 0x12;
                          }
                          v29 = **((v21 + 8) as *mut *mut u64) ^ 0x8000000000000000;
                          if 0 <= (**((v21 + 8) as *mut *mut u64) as i64) {
                            v29 = 0x12;
                          }
                          if v24 == v29 {
                            v9 = *((v24 * 2 + 0x1077901c0) as *mut u16);
                            return (*((v9 as u64 * 4 + 0x1009b9520) as *mut *const ()))(); // jump-as-call
                          }
                        }
                      }
                    }
                  }
                  else if (*((v28 + 0x21) as *mut i64) == *((v21 + 0x21) as *mut i64) && *((v28 + 0x29) as *mut i64) == *((v21 + 0x29) as *mut i64)) && *((v28 + 0x31) as *mut i32) == *((v21 + 0x31) as *mut i32) {
                    /* kuna: unstructured goto to label_1009b9404 */ panic!("kuna: unstructured goto to label_1009b9404");
                  }
                }
// label_1009bac64:
                v44 = (((v21 + 0x18) as u64) >> 8) as [u8; 7];
                v14 = (v21 + 0x18) as u8;
                v47._3_1_ = ((v27 as u64) >> 0x18) as u8;
                v47 = (v47._3_1_ as u32) << 0x18;
                v46 = 0x100a036;
                v45 = 0xe4;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v15,0x10936074c,&mut v14);
                v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v15);
                break;
              }
            }
          }
          else if (CONCAT17(v40,v39) == SUB168(v34,1) && CONCAT44(v42,v41) == CONCAT44(v47,v46)) && v43 == v48 {
            /* kuna: unstructured goto to label_1009b9384 */ panic!("kuna: unstructured goto to label_1009b9384");
          }
        }
// label_1009b930c:
        v19 = 0;
        v16 = 3 <= v24;
        v24 -= 1;
        v35 = v31;
        if !(v16) {
          break;
        }
      }
      /* kuna: unstructured goto to label_1009b9194 */ panic!("kuna: unstructured goto to label_1009b9194");
    }
  }
  v19 = 0;
// label_1009b9194:
  if v11 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v11 << 4,8);
  }
  return v19;
// label_1009b902c:
  v1 = &mut v25[-0x18];
  v26 = &mut v25[0x18];
  v20 = *v25;
  v25 = v26;
  if v20 <= *v1 {
// label_1009b91d0:
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs8hsSsqM5tuH_9delta_app(_worktree_text_merges_must_be_sorted_and_deduplicated_by_inodeworktree_merge_batch_parent_must_equal_its_encoded_target_parentsetting_a_worktree_git_version_requires_a_physical_HEAD_commitutil::shell_envinternal_error__entered_unreachable_codereasonencoded_bytesrejected_delta_timestamprejected_parent_max_timestampconcurrency_cutoff_max_timestamptimeline_head_max_timestampauthored_by_this_replicaparents_accepted_in_pushparents_still_queuedparents_outside_pushoutgoing_delta_countnamecount_,0x3d);
    /* kuna: unstructured goto to label_1009b91e8 */ panic!("kuna: unstructured goto to label_1009b91e8");
  }
  /* kuna: unstructured goto to label_1009b8fc8 */ panic!("kuna: unstructured goto to label_1009b8fc8");
// label_1009b90b8:
  v18 += 0x110;
  v23 -= 0x110;
  if v23 == 0 {
    /* kuna: unstructured goto to label_1009b90e0 */ panic!("kuna: unstructured goto to label_1009b90e0");
  }
  /* kuna: unstructured goto to label_1009b90c4 */ panic!("kuna: unstructured goto to label_1009b90c4");
// label_1009b90e0:
  v18 = *((v28 + 0x10) as *mut i64);
// label_1009b90e4:
  v24 = v37;
  v29 = *((v28 + 0x18) as *mut u64);
  if v29 < ((v18 - 1) as u64) {
    v44 = (((v28 + 0x18) as u64) >> 8) as [u8; 7];
    v14 = (v28 + 0x18) as u8;
    v47 &= 0xff000000;
    v46 = 0x100a036;
    v45 = 0xe4;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v13,0x109360770,&mut v14);
    v19 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v13);
// label_1009b9128:
    if v21 != 0 {
// label_1009b912c:
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v21 << 3,8);
    }
    /* kuna: unstructured goto to label_1009b9194 */ panic!("kuna: unstructured goto to label_1009b9194");
  }
  if v37 == v11 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtB7_4sync3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathEE8grow_oneCs3D23YHuNlAj_7deltadb(&mut v11);
  }
  v36[v24 * 2] = v28;
  (&mut v36[v24 * 2])[1] = v29 - (v18 - 1);
  v37 = v24 + 1;
  v31 = v32;
  v24 = v37;
  if v32 == v33 {
    /* kuna: unstructured goto to label_1009b9164 */ panic!("kuna: unstructured goto to label_1009b9164");
  }
  /* kuna: unstructured goto to label_1009b8e9c */ panic!("kuna: unstructured goto to label_1009b8e9c");
}