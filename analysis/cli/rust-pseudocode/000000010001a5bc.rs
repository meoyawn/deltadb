// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x000000010001a5bc; symbol: delta::send_thread_request_with_diagnostics

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64, mut a7: u64) -> u64
{
  let mut v1: u8; // w5 | w8
  let mut v2: [u8; 16]; // tmp
  let mut v3: [u8; 16]; // tmp
  let mut v4: [u8; 8]; // stack - 0x280 | x27
  let mut v5: [u8; 8]; // stack - 0x280 | x25
  let mut v6: *mut *const (); // d0 | stack - 0x1b0 | stack - 0x298 | stack - 0x2c0 | stack - 0x300 | stack - 0x90 | w27 | w8 | x1
  let mut v7: u32; // stack - 0x180 | w8
  let mut v8: [u8; 8]; // d0 | q1 | stack - 0x170 | stack - 0x280 | x25 | x27 | x8
  let mut v9: [u8; 16]; // d0 | q0 | q1 | ram 0x100680d98 | stack - 0x168 | stack - 0x170 | stack - 0x190 | stack - 0x2c0 | stack - 0x2e0 | x1 | x24 | x25 | x8
  let mut v10: i64; // stack - 0x2b0 | x1
  let mut v11: u64; // d0 | stack - 0x110 | stack - 0x220
  let mut v12: *mut *const (); // d0 | stack - 0x178 | stack - 0x1b0 | stack - 0x298 | stack - 0x88 | stack - 0x90 | x0 | x10 | x21 | x28
  let mut v13: *mut *const (); // d0 | stack - 0x198 | stack - 0x2c8 | x0
  let mut v14: i32; // stack - 0x17c | stack - 0x2cc | stack - 0x8c | w0 | w27 | w8
  let mut v15: *mut *const (); // q0 | stack - 0x278 | x24 | x28
  let mut v16: *mut *const (); // stack - 0x278 | stack - 0x88 | stack - 0xa0 | x21 | x24
  let mut v17: u64; // stack - 0x160 | stack - 0x188 | stack - 0x2d8 | x8 | x9
  let mut v18: u32; // stack - 0x7c | w0
  let mut v19: *mut u32; // x0 | x24
  let mut v20: i64; // stack - 0x280 | x0 | x10 | x28 | x8
  let mut v21: u64; // x0
  let mut v22: u64; // x0 | x21
  let mut v23: *mut *const (); // pc | stack - 0x178 | stack - 0x268 | stack - 0x278 | x0 | x21 | x28 | x8
  let mut v24: u64; // stack - 0x270 | stack - 0x2a8 | x0 | x21 | x26
  let mut v25: *mut *const (); // pc | stack - 0x168 | stack - 0x278 | x24 | x8
  let mut v26: *mut *const (); // d0 | stack - 0x1b0 | stack - 0x298 | stack - 0x2fc | stack - 0x300 | w8
  let mut v27: *mut *const (); // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x2f8
  let mut v28: u32; // stack - 0x2f0 | w0
  let mut v29: u32; // stack - 0x2ec | w0
  let mut v30: *mut *const (); // d0 | stack - 0x198 | stack - 0x2c8 | stack - 0x2e8
  let mut v31: *mut *const (); // q0 | stack - 0x190 | stack - 0x2c0 | stack - 0x2e0
  let mut v32: u64; // stack - 0x188 | stack - 0x2d8 | x8 | x9
  let mut v33: *mut *const (); // q0 | stack - 0x190 | stack - 0x278 | stack - 0x2c0 | x1 | x28
  let mut v34: u32; // stack - 0x2b8
  let mut v35: u32; // stack - 0x26c | stack - 0x2b4 | w9
  let mut v36: u64; // stack - 0x2a8 | x26
  let mut v37: u64; // stack - 0x2a0 | x2
  let mut v38: *mut *const (); // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x80 | stack - 0x88 | w0 | x10 | x11 | x22 | x23
  let mut v39: *mut *const (); // stack - 0x1a0 | stack - 0x288 | stack - 0x80 | w0 | x11 | x8
  let mut v40: [u8; 16]; // d1 | q0 | q1 | stack - 0x158 | stack - 0x160 | stack - 0x270 | stack - 0x2b8 | w8 | w9 | x26
  let mut v41: u64; // d0 | stack - 0x150 | stack - 0x260
  let mut v42: *mut u8; // q0 | stack - 0x148 | stack - 0x258
  let mut v43: u64; // d1 | stack - 0x140 | stack - 0x250
  let mut v44: u64; // q1 | stack - 0x138 | stack - 0x248
  let mut v45: u64; // d0 | d1 | stack - 0x130 | stack - 0x240
  let mut v46: u64; // q0 | q1 | stack - 0x128 | stack - 0x238
  let mut v47: u64; // d0 | d1 | stack - 0x120 | stack - 0x230
  let mut v48: u64; // q0 | q1 | stack - 0x118 | stack - 0x228
  let mut v49: u64; // q0 | stack - 0x108 | stack - 0x218
  let mut v50: u64; // d1 | stack - 0x100 | stack - 0x210
  let mut v51: u64; // q1 | stack - 0x208 | stack - 0xf8
  let mut v52: u64; // d0 | d1 | stack - 0x200 | stack - 0xf0
  let mut v53: u64; // q0 | q1 | stack - 0x1f8 | stack - 0xe8
  let mut v54: u64; // d0 | stack - 0x1f0 | stack - 0xe0 | x8
  let mut v55: u64; // q0 | stack - 0x1e8 | stack - 0xd8
  let mut v56: u64; // d0 | stack - 0x1e0 | stack - 0xd0
  let mut v57: u64; // q0 | stack - 0x1d8 | stack - 0xc8
  let mut v58: u64; // d1 | stack - 0x1d0 | stack - 0xc0
  let mut v59: u64; // q1 | stack - 0x1c8 | stack - 0xb8
  let mut v60: u64; // stack - 0x1c0 | stack - 0xb0 | x8
  let mut v61: *mut *const (); // q0 | stack - 0x1a8 | stack - 0x290
  let mut v62: *mut *const (); // stack - 0x1a0 | stack - 0x288 | x8
  let mut v63: *mut *const (); // d0 | stack - 0x198 | stack - 0x2c8
  let mut v64: *mut *const (); // q0 | stack - 0x190 | stack - 0x2c0
  let mut v65: u64; // stack - 0x188 | stack - 0x2d8 | x9
  let mut v66: i32; // stack - 0x17c | w8
  let mut v67: *mut *const (); // stack - 0x178 | stack - 0x268 | x0 | x21
  let mut v68: u64; // stack - 0x158
  let mut v69: u64; // d0 | stack - 0x150
  let mut v70: *mut u8; // q0 | stack - 0x148
  let mut v71: u64; // d1 | stack - 0x140
  let mut v72: u64; // q1 | stack - 0x138
  let mut v73: u64; // d0 | d1 | stack - 0x130
  let mut v74: u64; // q0 | q1 | stack - 0x128
  let mut v75: u64; // d0 | d1 | stack - 0x120
  let mut v76: u64; // q0 | q1 | stack - 0x118
  let mut v77: u64; // d0 | stack - 0x110
  let mut v78: u64; // q0 | stack - 0x108
  let mut v79: u64; // d1 | stack - 0x100
  let mut v80: u64; // q1 | stack - 0xf8
  let mut v81: u64; // d0 | d1 | stack - 0xf0
  let mut v82: u64; // q0 | q1 | stack - 0xe8
  let mut v83: u64; // d0 | d1 | stack - 0xe0
  let mut v84: u64; // q0 | q1 | stack - 0xd8
  let mut v85: u64; // d0 | stack - 0xd0
  let mut v86: u64; // q0 | stack - 0xc8
  let mut v87: u64; // d1 | stack - 0xc0
  let mut v88: u64; // q1 | stack - 0xb8
  let mut v89: u64; // stack - 0xb0 | x8
  let mut v90: u64; // stack - 0x270 | stack - 0x98 | x26
  let mut v91: *mut *const (); // q0 | stack - 0x1a8 | stack - 0x290 | stack - 0x2c8 | stack - 0x2f8 | stack - 0x88 | w0 | x0 | x10 | x21 | x28
  let mut v92: *mut *const (); // stack - 0x80 | w0 | x11 | x22 | x23 | x8
  let mut v93: u64; // stack - 0x78 | x0 | x21
  
  if (a6 as u32 & 0xff != 2 && (v20 = *(*a1 as *mut i64), v20 != -0x7ffffffffffffff4 || *((*a1 as i64 + 8) as *mut i64) == -1)) {
    v26 = CONCAT44(v26._4_4_,2) as *mut *const ();
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,a4,a5,_cli_sockapp_busy_,8);
    v1 = a1[2][0];
    if v20 != -0x8000000000000000 {
      v1 = 2;
    }
    __RNvCs40CL2fjZNU_5delta20connect_or_start_app(&mut v7,v91,v92,a4,a5,v1);
    if v7 & 1 == 0 {
      v14 = v66;
      if v6 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v6,1);
      }
// label_10001ab3c:
      v77 = *(a1[6] as *mut u64);
      v78 = *(&mut a1[6][8] as *mut u64);
      v79 = *(a1[7] as *mut u64);
      v80 = *(&mut a1[7][8] as *mut u64);
      v81 = *(a1[8] as *mut u64);
      v82 = *(&mut a1[8][8] as *mut u64);
      v83 = *(a1[9] as *mut u64);
      v84 = *(&mut a1[9][8] as *mut u64);
      v69 = *(a1[2] as *mut u64);
      v70 = *(&mut a1[2][8] as *mut *mut u8);
      v71 = *(a1[3] as *mut u64);
      v72 = *(&mut a1[3][8] as *mut u64);
      v73 = *(a1[4] as *mut u64);
      v74 = *(&mut a1[4][8] as *mut u64);
      v75 = *(a1[5] as *mut u64);
      v76 = *(&mut a1[5][8] as *mut u64);
      v9._0_16_ = *a1;
      v68 = SUB168(a1[1],8);
      v17 = SUB168(a1[1],0);
      __RNvCs40CL2fjZNU_5delta16exchange_request(v8,&mut v14,v9,a2,a3,a6,a7);
      v21 = (close(v14) as u32) as u64;
      if v26 as i32 != 2 {
        v6 = v26;
        v91 = v27;
        v92 = CONCAT44(v29,v28) as u64;
        v9._0_8_ = v30 as *mut *mut *const ();
        v9._8_8_ = v31;
        v17 = v32;
        v20 = __RNvCs40CL2fjZNU_5delta20finish_private_owner(&mut v6);
        if v20 != 0 {
          *a0 = 0xfffffffffffffffe;
          a0[1] = v20;
          __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
          if v9._8_8_ != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._0_8_,v9._8_8_,1);
          }
          if v91._4_4_ != -1 {
            close(v91._4_4_);
          }
          if v92 as i32 != -1 {
            close(v92 as i32);
          }
          v18 = v92._4_4_;
          if v92._4_4_ != 0xffffffff {
            v18 = close(v92._4_4_);
          }
          v21 = v18 as u64;
          if v8._0_8_ == 0xfffffffffffffffe {
            return __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v15);
          }
          if v8._0_8_ == 0xffffffffffffffff {
            return v21;
          }
          v20 = v8._0_8_ as i64 + 0x7ffffffffffffffa;
          if (v8._0_8_ as u64) <= 0x8000000000000005 {
            v20 = 5;
          }
          if v20 > 3 {
            if v20 == 4 {
              return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v15);
            }
            if v20 == 5 {
              return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(v8);
            }
            return v21;
          }
          if v20 == 2 {
            return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v15);
          }
          if v20 == 3 {
            return __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v15);
          }
          return v21;
        }
        __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v9);
        if v9._8_8_ != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._0_8_,v9._8_8_,1);
        }
        if v91._4_4_ != -1 {
          close(v91._4_4_);
        }
        if v92 as i32 != -1 {
          close(v92 as i32);
        }
        v21 = v92._4_4_ as u64;
        if v92._4_4_ != 0xffffffff {
          v21 = (close(v92._4_4_) as u32) as u64;
        }
      }
      a0[0xc] = v11;
      a0[0xd] = v49;
      a0[0xe] = v50;
      a0[0xf] = v51;
      a0[0x10] = v52;
      a0[0x11] = v53;
      a0[0x12] = v54;
      a0[4] = v41;
      a0[5] = v42 as u64;
      a0[6] = v43;
      a0[7] = v44;
      a0[8] = v45;
      a0[9] = v46;
      a0[10] = v47;
      a0[0xb] = v48;
      *a0 = v8._0_8_;
      a0[1] = v15 as u64;
      a0[2] = v40._0_8_;
      a0[3] = v40._8_8_;
      return v21;
    }
    v12 = v67;
    v25 = *((*(v67 as *mut i64) + 0x20) as *mut *mut *const ());
    v9._0_16_ = dat_100680d98;
    v23 = v67;
    if (*v25)(v67,v9) == 0 {
      v15 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v8._0_8_ = &mut v12 as [u8; 8];
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v17,0x10067ae93,v8);
      v71 = 0xf;
      v72 = CONCAT62(v72._2_6_,0xe01);
      v70 = _app_unavailable__ErrorDocumentreasonmessageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
      v2._8_8_ = 0;
      v2._0_8_ = v9._8_8_ as u64;
      v9._0_16_ = v2._0_16_ << 0x40;
      v23 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9) as *mut *const ();
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v12);
    }
    v12 = v91;
    v38 = v92;
    v9._0_8_ = &mut v12;
    v9._8_8_ = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v67 = v23;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v8,0x10072c98d,v9);
    v40._8_8_ = v23 as u64;
    v9._0_8_ = 0xffffffffffffffff as *mut *mut *const ();
    v24 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v8,v9);
    *a0 = 0xfffffffffffffffe;
    a0[1] = v24;
    if v6 == core::ptr::null_mut__ {
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1); // return-dupe
      return v21;
    }
  }
  else {
    v17 = 1;
    v69 = SUB168(dat_10067e8c0,8);
    v68 = SUB168(dat_10067e8c0,0);
    v70._0_6_ = (v70 as u32) as [u8; 6];
    v70 = (v70 as u64 & 0xffffffffffff0000) as *mut u8;
    v9._8_8_ = 0x5 as *mut *const ();
    v9._0_8_ = 0x10067ba48 as *mut *mut *const ();
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(4,1) as *mut u32;
    if v19 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,4); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *v19 = 0x706d742f;
    __RINvNtCs4r8XWyb23u7_8tempfile4util13create_helperNtNtB4_3dir7TempDirNCINvMs_B4_NtB4_7Builder10tempdir_inNtNtCs82bWklYMk3w_3std4path7PathBufE0ECs40CL2fjZNU_5delta(v8,v19,4,0x10067ba48,5,1,0,6,v9);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,4,1);
    v4 = v8._0_8_;
    if v40[0] == 0x2 {
      v24 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v8._0_8_);
      *a0 = 0xfffffffffffffffe;
      a0[1] = v24;
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
      return v21;
    }
    v23 = v15;
    v35 = v40._4_4_;
    v13 = v8._0_8_ as *mut *const ();
    v33 = v15;
    v34 = SUB164(v40._0_16_,0);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v10,v8._0_8_,v15,_cli_sockapp_busy_,8);
    __RNvCs40CL2fjZNU_5delta22current_cli_executable(v9);
    v24 = v9._0_8_ as u64;
    v22 = v9._8_8_ as u64;
    v25 = v9._8_8_;
    if v9._0_8_ != 0xffffffffffffffff as *mut *mut *const () { // branch-flip
      __RNvNtCslNj21SK8CUd_21delta_release_channel12installation16app_path_for_cli(v8,v9._8_8_,v17);
      if v24 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v24,1);
      }
      v5 = v8._0_8_;
      v25 = v15;
      if v8._0_8_ == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_10001a9d4 */ panic!("kuna: unstructured goto to label_10001a9d4");
      }
      v24 = v40._0_8_;
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(v9,v15,v40._0_8_);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v9,___database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xe);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v9,v4,v23);
      v56 = v85;
      v57 = v86;
      v58 = v87;
      v59 = v88;
      v60 = v89;
      v11 = v77;
      v49 = v78;
      v50 = v79;
      v51 = v80;
      v52 = v81;
      v53 = v82;
      v54 = v83;
      v55 = v84;
      v41 = v69;
      v42 = v70;
      v43 = v71;
      v44 = v72;
      v45 = v73;
      v46 = v74;
      v47 = v75;
      v48 = v76;
      v40._8_8_ = v68;
      v40._0_8_ = v17;
      v8._0_16_ = v9._0_16_;
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,0x10067b794,0xb);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v8,0x10067ba4d,0xd);
      __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv3set(&mut v11,0x10067b7ac,0xf,0x10067ba5a,1);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command5stdin(v8,2);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stdout(v8,1);
      __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stderr(v8,1);
      __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(&mut v6,v8);
      if v6 as i32 != 2 { // branch-flip
        v12 = v6;
        v38 = v91;
        v39 = v92;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v8);
        v24 = v36;
        __RNvCs40CL2fjZNU_5delta12wait_for_app(&mut v6,v36,v37,&mut v12);
        if v6 as i32 != 1 {
          v32 = CONCAT44(v35,v34);
          v64 = v33;
          v63 = v13;
          v62 = v39;
          v61 = v38;
          v26 = v12;
          v27 = v38;
          v30 = v13;
          v29 = ((v39 as u64) >> 0x20) as u32;
          v28 = SUB84(v39,0);
          v31 = v33;
          v14 = v6._4_4_;
          v65 = v32;
          if v5 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v5,1);
          }
          if v10 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24,v10,1);
          }
          a6 = 2;
          /* kuna: unstructured goto to label_10001ab3c */ panic!("kuna: unstructured goto to label_10001ab3c");
        }
        v20 = __RNvCs40CL2fjZNU_5delta20finish_private_owner(&mut v12);
        if v20 != 0 {
          v8._0_8_ = v20 as [u8; 8];
          v9._8_8_ = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v9._0_8_ = v8 as *mut *mut *const ();
          __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067ba5b,v9);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v8);
        }
        v16 = v91;
        v23 = *((*(v91 as *mut i64) + 0x20) as *mut *mut *const ());
        v9._0_16_ = dat_100680d98;
        if (*v23)(v91,v9) != 0 { // branch-flip
          *a0 = 0xfffffffffffffffe;
          a0[1] = v91 as u64;
        }
        else {
          v15 = __RNvXs2_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v8._0_8_ = &mut v16 as [u8; 8];
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v17,0x10067ae93,v8);
          v71 = 0xf;
          v72 = CONCAT62(v72._2_6_,0xe01);
          v70 = _app_unavailable__ErrorDocumentreasonmessageretryableretry_after_mscancelled_n__credential_input_must_be_a_JSON_object_with_user_id_and_access_tokenthe_following_required_argument_was_not_provided__no_activatethe_following_required_argument_was_not_provided__jsonthe_following_required_argument_was_not_provided__threadthe_following_required_argument_was_not_provided__subagentsthe_following_required_argument_was_not_provided__cursorthe_following_required_argument_was_not_provided__ownerthe_following_required_argument_was_not_provided__formatthe_following_required_argument_was_not_provided__currentthe_following_required_argument_was_not_provided__visibilitythe_following_required_argument_was_not_provided__forcethe_following_required_argument_was_not_provided__sourcethe_following_required_argument_was_not_provided__revert_to_anchorthe_following_required_argument_was_not_provided__revert_noticethe_following_required_argument_was_not_provided__limitthe_following_required_argument_was_not_provided__case_sensitivethe_following_required_argument_was_not_provided__whole_wordsthe_following_required_argument_was_not_provided__scopethe_following_required_argument_was_not_provided__questiondelta_db_usersdelta_opendelta_cli_opendeltafailed_to_check_Delta_app_startup__database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_;
          v3._8_8_ = 0;
          v3._0_8_ = v9._8_8_ as u64;
          v9._0_16_ = v3._0_16_ << 0x40;
          v24 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
          __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v16);
          *a0 = 0xfffffffffffffffe;
          a0[1] = v24;
        }
        if v38._4_4_ != -1 {
          close(v38._4_4_);
        }
        if v39 as i32 != -1 {
          close(v39 as i32);
        }
        if v39._4_4_ != -1 {
          close(v39._4_4_);
        }
      }
      else {
        v22 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v91);
        v16 = v25;
        v90 = v24;
        v9._0_8_ = &mut v16;
        v9._8_8_ = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v6,0x10072c955,v9);
        v93 = v22;
        v9._0_8_ = 0xffffffffffffffff as *mut *mut *const ();
        v24 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&mut v6,v9);
        *a0 = 0xfffffffffffffffe;
        a0[1] = v24;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v8);
      }
      if v5 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v5,1);
      }
    }
    else {
// label_10001a9d4:
      *a0 = 0xfffffffffffffffe;
      a0[1] = v25 as u64;
    }
    if v10 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v10,1);
    }
    __RNvXs1_NtCs4r8XWyb23u7_8tempfile3dirNtB5_7TempDirNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v13);
    if v33 == core::ptr::null_mut__ {
      v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
      return v21;
    }
    v91 = v13;
    v6 = v33;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v6,1);
  v21 = __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a1);
  return v21;
}
