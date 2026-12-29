// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::ipc_server::forward_open
// Address: 0x1006a2b3c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8hsSsqM5tuH_9delta_app10ipc_server12forward_open(mut a0: u64, mut a1: u64, mut a2: *mut [u8; 16]) -> u64
{
  let mut v1: *mut u8; // x10 | x9
  let mut v2: [u8; 16]; // q1 | stack - 0x108 | stack - 0x1a4 | stack - 0x1a8
  let mut v3: i32; // stack - 0x1c0
  let mut v4: i32; // stack - 0x1bc
  let mut v5: *mut *const (); // q0 | stack - 0x198 | stack - 0xf0
  let mut v6: i64; // stack - 0x1e0 | x1
  let mut v7: i32; // stack - 0x1bc | stack - 0x1c0 | w8
  let mut v8: i32; // stack - 0x1bc | stack - 0x1c4 | w0 | w8
  let mut v9: *mut i32; // stack - 0x1d8 | stack - 0x80 | x8
  let mut v10: *mut [u8; 16]; // stack - 0x118 | x1 | x8
  let mut v11: *mut [u8; 16]; // d0 | stack - 0x110 | stack - 0x1b8 | stack - 0x1c0 | x0 | x21
  let mut v12: i64; // x0 | x1
  let mut v13: u64; // x0 | x20
  let mut v14: *mut *mut [u8; 16]; // x0
  let mut v15: u64; // x1
  let mut v16: *mut [u8; 16]; // stack - 0x118 | x1 | x8
  let mut v17: *mut u8; // x8 | x9
  let mut v18: u64; // x9
  let mut v19: *mut i32; // stack - 0x1d8 | x0 | x8
  let mut v20: *mut *const (); // stack - 0x1d0 | x9
  let mut v21: *mut [u8; 16]; // stack - 0x1b8 | x0 | x20
  let mut v22: *mut [u8; 16]; // q0 | stack - 0x100 | stack - 0x108 | stack - 0x1b0 | x8 | x9
  let mut v23: u32; // stack - 0x1a8 | stack - 0x80 | w10
  let mut v24: u32; // stack - 0x1a4
  let mut v25: *mut *const (); // d0 | q0 | stack - 0x198 | stack - 0x1a0 | stack - 0xf0 | stack - 0xf8
  let mut v26: *mut *const (); // d0 | d1 | q0 | stack - 0x190 | stack - 0x198 | stack - 0xe8 | stack - 0xf0
  let mut v27: *mut *const (); // d0 | d1 | stack - 0x190 | stack - 0xe8
  let mut v28: u64; // q0 | q1 | stack - 0x188 | stack - 0xe0
  let mut v29: u64; // d0 | d1 | stack - 0x180 | stack - 0xd8
  let mut v30: u64; // q0 | q1 | stack - 0x178 | stack - 0xd0
  let mut v31: u64; // d1 | stack - 0x170 | stack - 0xc8
  let mut v32: u64; // q1 | stack - 0x168 | stack - 0xc0
  let mut v33: u64; // d0 | stack - 0x160 | stack - 0xb8
  let mut v34: u64; // q0 | stack - 0x158 | stack - 0xb0
  let mut v35: u64; // d0 | d1 | stack - 0x150 | stack - 0xa8
  let mut v36: u64; // q0 | q1 | stack - 0x148 | stack - 0xa0
  let mut v37: u64; // d0 | d1 | stack - 0x140 | stack - 0x98
  let mut v38: u64; // q0 | q1 | stack - 0x138 | stack - 0x90
  let mut v39: u64; // stack - 0x130 | stack - 0x88 | x8 | x9
  let mut v40: u8; // stack - 0x120
  let mut v41: *mut [u8; 16]; // stack - 0x110 | stack - 0x1b8 | x0
  let mut v42: *mut [u8; 16]; // q0 | stack - 0x108 | stack - 0x1b0 | x9
  let mut v43: *mut [u8; 16]; // stack - 0x100 | x8
  let mut v44: *mut *const (); // d0 | stack - 0x1a0 | stack - 0xf8
  let mut v45: *mut *const (); // q0 | stack - 0x198 | stack - 0xf0
  let mut v46: *mut *const (); // d0 | d1 | stack - 0x190 | stack - 0xe8
  let mut v47: u64; // q0 | q1 | stack - 0x188 | stack - 0xe0
  let mut v48: u64; // d0 | d1 | stack - 0x180 | stack - 0xd8
  let mut v49: u64; // q0 | q1 | stack - 0x178 | stack - 0xd0
  let mut v50: u64; // d1 | stack - 0x170 | stack - 0xc8
  let mut v51: u64; // q1 | stack - 0x168 | stack - 0xc0
  let mut v52: u64; // d0 | stack - 0x160 | stack - 0xb8
  let mut v53: u64; // q0 | stack - 0x158 | stack - 0xb0
  let mut v54: u64; // d0 | d1 | stack - 0x150 | stack - 0xa8
  let mut v55: u64; // q0 | q1 | stack - 0x148 | stack - 0xa0
  let mut v56: u64; // d0 | d1 | stack - 0x140 | stack - 0x98
  let mut v57: u64; // q0 | q1 | stack - 0x138 | stack - 0x90
  let mut v58: u64; // stack - 0x130 | stack - 0x88 | x8 | x9
  let mut v59: *mut *const (); // stack - 0x1d0 | stack - 0x78 | x9
  
  __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(&mut v6,a0,a1,_cli_sockTimedOutWorktreeNotFounddelta_idRejectedCanceledexpectedReadOnlyDatabaseNoRemoteTooLargeLoginUrlreceivedOverflowGoal_r_,8);
  __RINvMs_NtNtNtNtCs82bWklYMk3w_3std2os4unix3net6streamNtB5_10UnixStream7connectRNtNtBd_4path7PathBufECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v6);
  if v7 as i32 != 1 { // branch-flip
    v8 = v7._4_4_;
    v11 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(&mut v8,0x1e,0) as *mut [u8; 16];
    if v11 != core::ptr::null_mut__ { // branch-flip
// label_1006a2ed0:
      v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v11);
    }
    else {
      v11 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection17set_write_timeout(&mut v8,0x1e,0) as *mut [u8; 16];
      if v11 != core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1006a2ed0 */ panic!("kuna: unstructured goto to label_1006a2ed0");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1) as *mut [u8; 16];
      if v11 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v11 = dat_10776919f;
      v11[1] = dat_1077691af;
      *(v11[2] as *mut u64) = dat_1077691bf;
      v23 = 0xd;
      v7._4_4_ = 0;
      v7._0_4_ = 0x28;
      v21 = v11 as *mut *const ();
      v22 = 0x28 as *mut [u8; 16];
      v12 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs8hsSsqM5tuH_9delta_app(&mut v8,&mut v7);
      if v12 != 0 { // branch-flip
        v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v12);
        v16 = 0x28 as *mut [u8; 16];
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v16,1); // crossjump-dupe
      }
      else {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,0x28,1);
        __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v8);
        v16 = CONCAT44(v7._4_4_,v7 as i32) as *mut [u8; 16];
        v11 = v21 as *mut [u8; 16];
        if v16 == 0xffffffffffffffff as *mut [u8; 16] {
          /* kuna: unstructured goto to label_1006a2ed0 */ panic!("kuna: unstructured goto to label_1006a2ed0");
        }
        v18 = v16 as u64 ^ 0x8000000000000000;
        if 0 <= v7._4_4_ {
          v18 = 1;
        }
        if v18 == 0 {
          v2._0_16_ = a2[1];
          v22 = SUB168(*a2,8);
          v21 = SUB168(*a2,0);
          v25 = SUB168(v2._0_16_,8);
          v24 = SUB164(v2._0_16_,4);
          v23 = SUB164(v2._0_16_,0);
          v40 = 0;
          v7._4_4_ = -0x80000000;
          v7._0_4_ = 0;
          v12 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs8hsSsqM5tuH_9delta_app(&mut v8,&mut v7);
          if v12 != 0 { // branch-flip
            v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v12);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs8hsSsqM5tuH_9delta_app(&mut v7);
            close(v8);
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs8hsSsqM5tuH_9delta_app(&mut v7);
            v11 = __RNvMsa_CslVgUnQAawMN_9delta_ipcNtB5_10Connection16set_read_timeout(&mut v8,v15,0xffffffff) as *mut [u8; 16];
            if v11 == core::ptr::null_mut__ {
              __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v8);
              v16 = CONCAT44(v7._4_4_,v7 as i32) as *mut [u8; 16];
              v11 = v21 as *mut [u8; 16];
              if v16 != 0xffffffffffffffff as *mut [u8; 16] {
// label_1006a2cd4:
                loop {
                  v5 = v26;
                  v4 = v7._4_4_;
                  v3 = v7 as i32;
                  v54 = v35;
                  v55 = v36;
                  v56 = v37;
                  v57 = v38;
                  v58 = v39;
                  v46 = v27;
                  v47 = v28;
                  v48 = v29;
                  v49 = v30;
                  v50 = v31;
                  v51 = v32;
                  v52 = v33;
                  v53 = v34;
                  v2._8_4_ = v23;
                  v2._0_8_ = v22 as u64;
                  v2._12_4_ = v24;
                  v17 = &mut v16[0x7ffffffffffffff][3];
                  v1 = v17;
                  if v16 <= (0x800000000000000c as *mut [u8; 16]) {
                    v1 = 0x5 as *mut u8;
                  }
                  v43 = SUB168(v2._0_16_,8);
                  v42 = v22;
                  v45 = v26;
                  v44 = v25;
                  v7._0_4_ = v11 as i32;
                  v7._4_4_ = ((v11 as u64) >> 0x20) as i32;
                  v10 = v16;
                  v41 = v11 as *mut *const ();
                  if 2 < (v1 as i64) {
                    if v1 != 0x3 as *mut u8 { // branch-flip
                      if v1 != 0x4 as *mut u8 {
                        /* kuna: unstructured goto to label_1006a302c */ panic!("kuna: unstructured goto to label_1006a302c");
                      }
                      v21 = v22 as *mut *const ();
                      v24 = ((v25 as u64) >> 0x20) as u32;
                      v23 = SUB84(v25,0);
                      v22 = v43;
                      v26 = v27;
                      v25 = v5;
                      v13 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs8hsSsqM5tuH_9delta_app(&mut v7);
                      v17 = &mut v10[0x7ffffffffffffff][3];
                      if v10 <= (0x800000000000000c as *mut [u8; 16]) {
                        v17 = 0x5 as *mut u8;
                      }
                      if v17 < (0x5 as *mut u8) {
                        /* kuna: unstructured goto to label_1006a2e74 */ panic!("kuna: unstructured goto to label_1006a2e74");
                      }
// label_1006a2e88:
                      v14 = &mut v10;
// label_1006a2e8c:
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc11IpcResponseECs8hsSsqM5tuH_9delta_app(v14);
                    }
                    else {
                      v13 = 0;
                      if v16 <= (0x800000000000000c as *mut [u8; 16]) {
                        v17 = 0x5 as *mut u8;
                      }
                      v7._0_4_ = v3;
                      v7._4_4_ = v4;
                      if (0x4 as *mut u8) < v17 {
                        /* kuna: unstructured goto to label_1006a2e88 */ panic!("kuna: unstructured goto to label_1006a2e88");
                      }
// label_1006a2e74:
                      if 1 << (v17 as u64 & 0x3f) & 0x13 == 0 {
                        /* kuna: unstructured goto to label_1006a2e88 */ panic!("kuna: unstructured goto to label_1006a2e88");
                      }
                    }
                    close(v8);
                    if v6 == 0 {
                      return v13;
                    }
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1); // return-dupe
                    return v13;
                  }
                  v9 = &mut v7 as *mut i32; // branch-flip
                  if v1 != core::ptr::null_mut__ {
                    if v1 != 0x1 as *mut u8 {
// label_1006a302c:
                      v7._4_4_ = ((v16 as u64) >> 0x20) as i32;
                      v7._0_4_ = v16 as i32;
                      v9 = &mut v7 as *mut i32;
                      v59 = __RNvXsM_CslVgUnQAawMN_9delta_ipcNtB5_11IpcResponseNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
                      v21 = v11 as *mut *const ();
                      v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357c1d,&mut v9);
                      v14 = &mut v7 as *mut *mut [u8; 16];
                      /* kuna: unstructured goto to label_1006a2e8c */ panic!("kuna: unstructured goto to label_1006a2e8c");
                    }
                    v21 = v22 as *mut *const ();
                    v22 = v43;
                    v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio7__eprint(0x109457e24,&mut v9);
                    v12 = CONCAT44(v7._4_4_,v7 as i32);
                  }
                  else {
                    v21 = v22 as *mut *const ();
                    v22 = v43;
                    v59 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                    __RNvNtNtCs82bWklYMk3w_3std2io5stdio6__print(0x109457e24,&mut v9);
                    v12 = CONCAT44(v7._4_4_,v7 as i32);
                  }
                  if v12 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v12,1);
                  }
                  v17 = &mut v10[0x7ffffffffffffff][3];
                  if v10 <= (0x800000000000000c as *mut [u8; 16]) {
                    v17 = 0x5 as *mut u8;
                  }
                  if ((0x5 as *mut u8) > v17 && (1 << (v17 as u64 & 0x3f) & 0x13 != 0)) {
                    __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v8);
                    v16 = CONCAT44(v7._4_4_,v7 as i32) as *mut [u8; 16];
                    v11 = v21 as *mut [u8; 16];
                    if v16 == 0xffffffffffffffff as *mut [u8; 16] {
                      break;
                    }
                    /* kuna: unstructured goto to label_1006a2cd4 */ panic!("kuna: unstructured goto to label_1006a2cd4");
                  }
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc11IpcResponseECs8hsSsqM5tuH_9delta_app(&mut v10);
                  __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs8hsSsqM5tuH_9delta_app(&mut v7,&mut v8);
                  v16 = CONCAT44(v7._4_4_,v7 as i32) as *mut [u8; 16];
                  v11 = v21 as *mut [u8; 16];
                  if !(v16 != 0xffffffffffffffff as *mut [u8; 16]) {
                    break;
                  }
                }
              }
            }
            v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3newNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorECs8hsSsqM5tuH_9delta_app(v11);
            close(v8);
          }
          if v6 == 0 {
            return v13;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
          return v13;
        }
        if v18 != 1 { // branch-flip
          v10 = v21 as *mut [u8; 16];
          v7._4_4_ = ((&mut v10 as u64) >> 0x20) as i32;
          v7._0_4_ = &mut v10 as i32;
          v21 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357caa,&mut v7);
        }
        else {
          v9 = CONCAT44(v9._4_4_,v23) as *mut i32;
          v41 = v21;
          v42 = v22;
          v7._4_4_ = ((&mut v10 as u64) >> 0x20) as i32;
          v7._0_4_ = &mut v10 as i32;
          v21 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v22 = &mut v9 as *mut [u8; 16];
          v24 = 1;
          v23 = 0x6d3b438;
          v25 = 0x10776b50c as *mut *const ();
          v26 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
          v10 = v16;
          v13 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x109357c45,&mut v7);
          if v10 != core::ptr::null_mut__ {
            v11 = v41 as *mut [u8; 16];
            v16 = v10;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v16,1);
          }
        }
      }
    }
    close(v8);
  }
  else {
    v11 = v21 as *mut [u8; 16];
    v9 = v19;
    v59 = v20;
    v10 = &mut v9 as *mut [u8; 16];
    v41 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v7,0x109357817,&mut v10);
    v13 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(v11,&mut v7);
  }
  if v6 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
  }
  v6 = *(*a2 as *mut i64);
  if v6 == -1 {
    return v13;
  }
  if v6 == 0 {
    return v13;
  }
  v19 = *((*a2 as i64 + 8) as *mut *mut i32);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v6,1);
  return v13;
}
