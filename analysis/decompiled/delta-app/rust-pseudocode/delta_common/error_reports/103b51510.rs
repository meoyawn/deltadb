// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::error_reports::shared_thread_lookup_error_report
// Address: 0x103b51510; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common13error_reports33shared_thread_lookup_error_report(mut a0: *mut (), mut a1: *mut u64) // return-dupe x4
{
  let mut v1: u64; // stack - 0x1c0
  let mut v2: [u8; 72]; // stack - 0x88
  let mut v3: *mut i64; // stack - 0x1b0 | x20 | x21
  let mut v4: *mut u8; // x0
  let mut v5: u64; // x1
  let mut v6: u64; // stack - 0x1b8 | x20 | x21 | x8
  let mut v7: i64; // tmp_ldxn | x8 | x9
  let mut v8: *mut i64; // stack - 0x1b0 | x20
  let mut v9: *mut i64; // stack - 0x1b0 | x21
  let mut v10: u64; // stack - 0x1b8 | x20 | x21
  let mut v11: u64; // stack - 0x1a8 | x8
  
  v6 = *a1;
  v7 = v6 - 6;
  if v6 <= 5 {
    v7 = 2;
  }
  if 2 <= v7 { // branch-flip
    if v7 == 2 {
      if (v6 as i64) <= 2 {
        if v6 != 0 {
          if v6 != 1 { // branch-flip
            v6 = a1[1];
            v11 = 0;
            if 4 <= v6 {
              v11 = v6 - 4;
            }
            if v11 != 0 { // branch-flip
              if v11 != 1 { // branch-flip
                v8 = a1[2] as *mut i64;
                v7 = *v8;
                *v8 = v7 + 1;
                if v7 < 0 {
                  (*(SoftwareBreakpoint(1,0x103b51828) as *mut *const ()))(); // jump-as-call, return-dupe
                  return;
                }
                v11 = a1[3];
                v6 = 6;
              }
              else {
                v6 = 5;
              }
            }
            else if v6 == 4 {
              v8 = a1[2] as *mut i64;
              v7 = *v8;
              *v8 = v7 + 1;
              if v7 < 0 {
                (*(SoftwareBreakpoint(1,0x103b51828) as *mut *const ()))();
                return;
              }
              v11 = a1[3];
              v6 = 4;
            }
            v1 = 2;
            v10 = v6;
            v3 = v8;
            __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a0,&mut v1,_open_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x17,_Try_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x12);
            v7 = 0;
            if v6 > 3 {
              v7 = v6 - 4;
            }
            if v7 != 0 { // branch-flip
              if v7 == 1 {
                return;
              }
            }
            else if v6 <= 3 {
              return;
            }
            v7 = *v8;
            *v8 = v7 + -1;
            LORelease();
          }
          else {
            v6 = a1[1];
            v11 = 1;
            if v6 == 4 {
              v9 = a1[2] as *mut i64;
              v7 = *v9;
              *v9 = v7 + 1;
              if v7 < 0 {
                (*(SoftwareBreakpoint(1,0x103b51828) as *mut *const ()))();
                return;
              }
              v11 = a1[3];
            }
            v1 = 1;
            v10 = v6;
            v3 = v9;
            __RNvNtCs5yj3heXl1W2_12delta_common13error_reports25connectivity_error_report(a0,&mut v1,_open_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x17,_Try_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x12);
            if v6 <= 3 {
              return;
            }
            v7 = *v9;
            *v9 = v7 + -1;
            LORelease();
          }
          if v7 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v3);
          return;
        }
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&mut v1,_Delta_lost_its_server_connection_while_opening_this_thread__Try_again_shared_thread_disconnectedopen_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x46,0x1097673f8);
        v4 = _shared_thread_disconnectedopen_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_;
        v5 = 0x1a;
        /* kuna: unstructured goto to label_103b51578 */ panic!("kuna: unstructured goto to label_103b51578");
      }
      if (v6 != 5 && (v6 == 4)) {
        __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&mut v1,_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x36,0x109767410);
        v4 = _shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_;
        v5 = 0x1b;
        __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5); // return-dupe
        __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&mut v1,0x1082a17cb,10,v2);
        return;
      }
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&mut v1,_Delta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_,0x48,0x109767428);
    v4 = _shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_;
    v5 = 0x25;
  }
  else {
    if v7 == 0 {
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&mut v1,0x1082a1c42,0x3b,0x1097673c8);
      v4 = _shared_thread_not_visibleThis_shared_thread_s_saved_data_is_missing_shared_thread_data_missingDelta_lost_its_server_connection_while_opening_this_thread__Try_again_shared_thread_disconnectedopen_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_;
      v5 = 0x19;
// label_103b51578:
      __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5);
      __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&mut v1,0x1082a17cb,10,v2);
      *((a0 as i64 + 0x128) as *mut u8) = 0;
      return;
    }
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReEB3_(&mut v1,0x1082a1c96,0x2d,0x1097673e0);
    v4 = _shared_thread_data_missingDelta_lost_its_server_connection_while_opening_this_thread__Try_again_shared_thread_disconnectedopen_this_shared_threadTry_joining_again_The_server_couldn_t_open_this_thread__Try_again_later_shared_thread_lookup_failedDelta_couldn_t_open_this_thread_because_the_server_response_was_invalid_shared_thread_lookup_invalid_responseOne_of_this_thread_s_projects_was_never_registered_with_Delta__usually_because_it_has_no_Git_remote__so_this_thread_can_t_be_joined__Please_ask_the_thread_s_owner_to_add_a_remote_to_that_project_and_share_it_again__or_continue_in_a_new_thread_shared_thread_repository_unregisteredactor_identity_;
    v5 = 0x1a;
  }
  __RNvXs2_NtNtCsiplOEWqr4uH_10serde_json5value4fromNtB7_5ValueINtNtCs8Mbv00yxnRz_4core7convert4FromReE4from(v2,v4,v5);
  __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(a0,&mut v1,0x1082a17cb,10,v2);
  return;
}
