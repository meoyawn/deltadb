// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100018394; symbol: delta::connect_or_start_app

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta20connect_or_start_app(mut a0: *mut struct_0, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u8) // return-dupe x4
{
  let mut v1: [u8; 16]; // q1 | stack - 0x170 | stack - 0x174 | stack - 0x175 | stack - 0x176 | stack - 0x177 | stack - 0x178 | stack - 0x260 | x20 | x23
  let mut v2: [u8; 16]; // stack - 0x260
  let mut v3: u64; // stack - 0x260 | x23
  let mut v4: u64; // tmp
  let mut v5: u8; // stack - 0x178
  let mut v6: *mut *const (); // stack - 0x170 | x20 | x26 | x8
  let mut v7: u64; // d0 | stack - 0x118 | stack - 0x200
  let mut v8: i64; // stack - 0x90 | x1
  let mut v9: i32; // stack - 0x190 | w27
  let mut v10: u64; // stack - 0x88 | stack - 0xb0 | x25
  let mut v11: *mut *const (); // stack - 0xa0 | x8
  let mut v12: i64; // x0 | x23 | x26
  let mut v13: *mut *const (); // stack - 0x170 | stack - 0x188 | stack - 0x78 | x0 | x26
  let mut v14: u64; // x2
  let mut v15: u64; // x0 | x23
  let mut v16: u64; // x24
  let mut v17: u64; // stack - 0x168 | stack - 0x180 | x1 | x24
  let mut v18: i32; // stack - 0x190 | w27
  let mut v19: *mut *const (); // stack - 0x170 | x20 | x28
  let mut v20: [u8; 16]; // stack - 0x250 | stack - 0x268 | x28 | x8
  let mut v21: u64; // d0 | stack - 0x158 | stack - 0x240
  let mut v22: u64; // q0 | stack - 0x150 | stack - 0x238
  let mut v23: u64; // d1 | stack - 0x148 | stack - 0x230
  let mut v24: u64; // q1 | stack - 0x140 | stack - 0x228
  let mut v25: u64; // d0 | d1 | ram 0x10067eb10 | stack - 0x138 | stack - 0x220
  let mut v26: u64; // q1 | stack - 0x130 | stack - 0x218
  let mut v27: u64; // d0 | stack - 0x128 | stack - 0x210
  let mut v28: u64; // q0 | stack - 0x120 | stack - 0x208
  let mut v29: u64; // q0 | stack - 0x110 | stack - 0x1f8
  let mut v30: u64; // d1 | stack - 0x108 | stack - 0x1f0
  let mut v31: u64; // q1 | stack - 0x100 | stack - 0x1e8
  let mut v32: u64; // d1 | stack - 0x1e0 | stack - 0xf8
  let mut v33: u64; // q1 | stack - 0x1d8 | stack - 0xf0
  let mut v34: u64; // d0 | stack - 0x1d0 | stack - 0xe8
  let mut v35: u64; // q0 | stack - 0x1c8 | stack - 0xe0
  let mut v36: u64; // d0 | stack - 0x1c0 | stack - 0xd8
  let mut v37: u64; // q0 | stack - 0x1b8 | stack - 0xd0
  let mut v38: u64; // d1 | stack - 0x1b0 | stack - 0xc8
  let mut v39: u64; // q1 | stack - 0x1a8 | stack - 0xc0
  let mut v40: u64; // stack - 0x1a0 | stack - 0xb8 | x8
  let mut v41: u32; // stack - 0x18c | w28
  let mut v42: *mut *const (); // stack - 0x170 | stack - 0x188 | stack - 0x78 | w0 | x0 | x26
  let mut v43: u64; // stack - 0x168 | stack - 0x180 | w0 | x24
  let mut v44: u8; // stack - 0x177
  let mut v45: u8; // stack - 0x176
  let mut v46: u8; // stack - 0x175
  let mut v47: u32; // stack - 0x174 | w28 | w8
  let mut v48: u64; // stack - 0x168 | x24
  let mut v49: u64; // d0 | stack - 0x158
  let mut v50: u64; // q0 | stack - 0x150
  let mut v51: u64; // d1 | stack - 0x148
  let mut v52: u64; // q1 | stack - 0x140
  let mut v53: u64; // d1 | stack - 0x138
  let mut v54: u64; // q1 | stack - 0x130
  let mut v55: u64; // d0 | stack - 0x128
  let mut v56: u64; // q0 | stack - 0x120
  let mut v57: u64; // d0 | stack - 0x118
  let mut v58: u64; // q0 | stack - 0x110
  let mut v59: u64; // d1 | stack - 0x108
  let mut v60: u64; // q1 | stack - 0x100
  let mut v61: u64; // d1 | stack - 0xf8
  let mut v62: u64; // q1 | stack - 0xf0
  let mut v63: u64; // d0 | stack - 0xe8
  let mut v64: u64; // q0 | stack - 0xe0
  let mut v65: u64; // d0 | stack - 0xd8
  let mut v66: u64; // q0 | stack - 0xd0
  let mut v67: u64; // d1 | stack - 0xc8
  let mut v68: u64; // q1 | stack - 0xc0
  let mut v69: u64; // stack - 0xb8 | x8
  let mut v70: u64; // stack - 0x80 | stack - 0xa8 | x26
  let mut v71: *mut *const (); // stack - 0x98
  let mut v72: u64; // stack - 0x88 | x25
  let mut v73: u64; // stack - 0x80 | x26
  let mut v74: *mut *const (); // stack - 0x170 | stack - 0x188 | stack - 0x78 | x0 | x26
  
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path4PathECs40CL2fjZNU_5delta(&mut v5,a1,a2);
  if CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))) != 1 {
    (*a0).field_0x0 = 0;
    (*a0).field_0x4 = v47;
    return;
  }
  v19 = v6;
  v16 = v6 as u64 & 3;
  if 2 <= v16 { // branch-flip
    v15 = (v6 as u64) >> 0x20;
    if v16 == 2 {
      v15 = (**((__RNvNtNtNtCs8Mbv00yxnRz_4core2io5error12os_functions16get_os_functions() + 8) as *mut *mut *const ()))(v15);
    }
  }
  else if v16 != 0 { // branch-flip
    v15 = (v6[0x1f] as u8) as u64;
  }
  else {
    v15 = (v6[0x10] as u8) as u64;
  }
  if v15 & 0xfd != 0 { // branch-flip
    (*a0).field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v19);
  }
  else {
    if 2 <= v16 - 2 && v16 != 0 { // branch-flip
      v6 = &mut v19[-1];
      v5 = 3;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(&mut v5);
      v12 = CONCAT44(v47,CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))));
      v2 = v1._0_16_;
      v19 = v6;
    }
    else {
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(&mut v5);
      v12 = CONCAT44(v47,CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5))));
      v2 = v1._0_16_;
      v19 = v6;
    }
    v1._8_8_ = v19;
    if v12 != -1 {
      v1._0_16_ = v2;
      v6 = v19;
      __RNvNtCslNj21SK8CUd_21delta_release_channel12installation16app_path_for_cli(v1,v19,v48);
      if v12 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v12,1);
      }
      v3 = v1._0_8_;
      v4 = v1._8_8_ as u64;
      if v1._0_8_ != -1 {
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(&mut v5,v1._8_8_,v20._0_8_);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v5,___database_dirauth_waitdaemondaemon_stopauth_loginauth_cancelauth_logoutauth_statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem_count_must_be_greater_than_0reading_credentials_from_stdin___with_credentials__reads_credentials_from_stdin__pipe_the_JSON_document_instead_of_typing_it_at_a_terminalDELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0xe);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(&mut v5,a3,a4);
        v36 = v65;
        v37 = v66;
        v38 = v67;
        v39 = v68;
        v40 = v69;
        v7 = v57;
        v29 = v58;
        v30 = v59;
        v31 = v60;
        v32 = v61;
        v33 = v62;
        v34 = v63;
        v35 = v64;
        v21 = v49;
        v22 = v50;
        v23 = v51;
        v24 = v52;
        v25 = v53;
        v26 = v54;
        v27 = v55;
        v28 = v56;
        v1[1] = v44;
        v1[0] = v5;
        v1[2] = v45;
        v1[3] = v46;
        v1._4_4_ = v47;
        v1._8_8_ = v6;
        if a5 != b'\0' { // branch-flip
          if a5 != 0x2 {
            /* kuna: unstructured goto to label_100018584 */ panic!("kuna: unstructured goto to label_100018584");
          }
          v17 = 0x10067b794;
          v14 = 0xb;
        }
        else {
          v17 = 0x10067b79f;
          v14 = 0xd;
        }
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3arg(v1,v17,v14);
// label_100018584:
        __RNvMs_NtNtNtCs82bWklYMk3w_3std3sys7process3envNtB4_10CommandEnv6remove(&mut v7,0x10067b7ac,0xf);
        v17 = 1;
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command5stdin(v1,1);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stdout(v1,1);
        __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command6stderr(v1,1);
        v25 = dat_10067eb10;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v8,a3,a4,0x10067ba21,10);
        v44 = 1;
        v5 = 0xff;
        v45 = 1;
        v12 = __RNvMsD_NtCs82bWklYMk3w_3std2fsNtB5_10DirBuilder7__create(&mut v5,v72,v73);
        v19 = v20._0_8_ as *mut *const (); // branch-flip
        if v12 != 0 {
          v10 = v72;
          v70 = v73;
          v11 = &mut v10 as *mut *const ();
          v71 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v5,0x10072c968,&mut v11);
          v13 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v12,&mut v5) as *mut *const ();
          v18 = 2;
        }
        else {
          __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3cwd(v1,v72,v73);
          __RNvMsi_NtCs82bWklYMk3w_3std7processNtB5_7Command5spawn(&mut v5,v1);
          v18 = CONCAT13(v46,CONCAT12(v45,CONCAT11(v44,v5)));
          if v18 != 2 { // branch-flip
            v17 = v48;
            v13 = v6;
            v19 = (v47 as u64) as *mut *const ();
          }
          else {
            v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v6) as *mut *const ();
          }
        }
        if v8 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v72,v8,1);
        }
        if v18 != 2 { // branch-flip
          v41 = SUB84(v19,0);
          v9 = v18;
          v42 = v13;
          v43 = v17;
          __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x10067b7bb,0x5f);
          __RNvCs40CL2fjZNU_5delta12wait_for_app(a0,a1,a2,&mut v9);
          if v42._4_4_ != -1 {
            close(v42._4_4_);
          }
          if v43 as i32 != -1 {
            close(v43 as i32);
          }
          if v43._4_4_ != -1 {
            close(v43._4_4_);
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v1);
          if v3 == 0 {
            return;
          }
        }
        else {
          v11 = v4 as *mut *const ();
          v71 = v20._0_8_ as *mut *const ();
          v47 = ((&mut v11 as u64) >> 0x20) as u32;
          v46 = ((&mut v11 as u64) >> 0x18) as u8;
          v45 = ((&mut v11 as u64) >> 0x10) as u8;
          v44 = ((&mut v11 as u64) >> 8) as u8;
          v5 = SUB81(&mut v11,0);
          v6 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v8,0x10072c955,&mut v5);
          v47 = 0xffffffff;
          v46 = 0xff;
          v45 = 0xff;
          v44 = 0xff;
          v5 = 0xff;
          v74 = v13;
          (*a0).field_0x8 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&mut v8,&mut v5);
          (*a0).field_0x0 = 1;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v1);
          if v3 == 0 {
            return;
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3,1);
        return;
      }
    }
    (*a0).field_0x8 = v1._8_8_ as u64;
  }
  (*a0).field_0x0 = 1;
  return;
}
