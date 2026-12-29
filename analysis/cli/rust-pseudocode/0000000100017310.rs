// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017310; symbol: delta::wait_for_app

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta12wait_for_app(mut a0: *mut struct_0, mut a1: u64, mut a2: u64, mut a3: u64) // return-dupe x2
{
  let mut v1: *mut *const (); // stack - 0x78 | x25
  let mut v2: u64; // stack - 0x80 | w8 | x9
  let mut v3: *mut *const (); // stack - 0x78 | stack - 0x88 | w8 | x25 | x8
  let mut v4: *mut *const (); // stack - 0x78 | stack - 0x88 | x25
  let mut v5: u64; // x0
  let mut v6: u64; // x0 | x26
  let mut v7: u64; // x27
  let mut v8: [u8; 16]; // x1:x0
  let mut v9: [u8; 12]; // w1:x0
  let mut v10: [u8; 12]; // w1:x0
  let mut v11: *mut *mut *const (); // stack - 0x70 | x8
  let mut v12: *mut *const (); // stack - 0x68
  
  v8 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
  v9 = __RNvXs_NtCs82bWklYMk3w_3std4timeNtB4_7InstantINtNtNtCs8Mbv00yxnRz_4core3ops5arith3AddNtNtBN_4time8DurationE3add(SUB168(v8,0),SUB168(v8,8),0x1e,0,0x10075d3f8);
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&mut v2,a1,a2);
  if v2 as i32 == 1 {
    loop {
      v1 = v3;
      v10 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
      if SUB128(v10,0) != SUB128(v9,0) { // branch-flip
        if SUB128(v9,0) <= SUB128(v10,0) {
          /* kuna: unstructured goto to label_1000174a0 */ panic!("kuna: unstructured goto to label_1000174a0");
        }
      }
      else if SUB124(v9,8) <= SUB124(v10,8) {
// label_1000174a0:
        v4 = v1;
        v2 = 0x10067e9f0 as *mut *mut *const ();
        v3 = __RNvXsa_NtCs8Mbv00yxnRz_4core4timeNtB5_8DurationNtNtB7_3fmt5Debug3fmt;
        v11 = &mut v4;
        v12 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
        (*a0).field_0x8 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072be01,&mut v2);
        (*a0).field_0x0 = 1;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtB4_2io5error5ErrorECs40CL2fjZNU_5delta(v4);
        return;
      }
      v7 = v1 as u64 & 3;
      if 2 <= v7 { // branch-flip
        v6 = (v1 as u64) >> 0x20;
        if v7 == 2 {
          v6 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v6);
        }
      }
      else if v7 != 0 { // branch-flip
        v6 = (v1[0x1f] as u8) as u64;
      }
      else {
        v6 = (v1[0x10] as u8) as u64;
      }
      if v6 & 0xfd != 0 {
        v5 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v1);
// label_1000174a0:
        (*a0).field_0x8 = v5;
        (*a0).field_0x0 = 1;
        return;
      }
      if (2 <= v7 - 2 && (v7 != 0)) {
        v3 = &mut v1[-1];
        v2 = CONCAT71(v2._1_7_,3) as u64;
        __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v3);
      }
      __RNvMsT_NtCs82bWklYMk3w_3std7processNtB5_5Child8try_wait(&mut v2,a3);
      if v2 as i32 == 1 {
        v5 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v3,_failed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x21);
        /* kuna: unstructured goto to label_1000174a0 */ panic!("kuna: unstructured goto to label_1000174a0");
      }
      if v2._4_4_ == 1 {
        v4 = CONCAT44(v4._4_4_,v3 as i32) as *mut *const ();
        if v3 as i32 != 0 {
          v2 = &mut v4;
          v3 = __RNvXsI_NtCs82bWklYMk3w_3std7processNtB5_10ExitStatusNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v5 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072bdd8,&mut v2);
          /* kuna: unstructured goto to label_1000174a0 */ panic!("kuna: unstructured goto to label_1000174a0");
        }
      }
      __RNvNtNtCs82bWklYMk3w_3std6thread9functions5sleep(0,50000000);
      __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&mut v2,a1,a2);
      if !(v2 as u64 & 1 != 0) {
        break;
      }
    }
  }
  (*a0).field_0x0 = 0;
  (*a0).field_0x4 = v2._4_4_;
  return;
}
