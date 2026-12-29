// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017548; symbol: delta::exchange_request

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta16exchange_request(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut [u8; 16], mut a3: u64, mut a4: u64, mut a5: u8, mut a6: u64) // return-dupe x6
{
  let mut v1: i32; // w9
  let mut v2: [u8; 16]; // d1 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x2d4 | stack - 0x2d8 | stack - 0x2f0 | x1 | x8
  let mut v3: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2d8 | stack - 0x2e0 | stack - 0x80 | x2 | x23
  let mut v4: [u8; 16]; // q0 | q1 | stack - 0x2e0
  let mut v5: [u8; 16]; // q1
  let mut v6: [u8; 16]; // tmp
  let mut v7: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x2e0 | stack - 0x2e8 | x25
  let mut v8: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x190 | stack - 0x2d0
  let mut v9: [u8; 16]; // d0 | q0 | ram 0x10067e880 | stack - 0x108 | stack - 0x110 | stack - 0x240 | stack - 0x2e8 | stack - 0x2f0 | x0 | x1 | x19 | x20 | x24 | x26 | x8
  let mut v10: *mut u64; // stack - 0x248 | x0 | x8
  let mut v11: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x88 | x25 | x8
  let mut v12: i64; // stack - 0x1a8 | x1 | x8
  let mut v13: *mut u8; // d0 | stack - 0x240 | stack - 0x2f0 | x8 | x9
  let mut v14: u64; // stack - 0x300 | x0 | x3
  let mut v15: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x100 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x80 | x2 | x23 | x25 | x9
  let mut v16: *mut u8; // stack - 0x108 | x0 | x24 | x8 | x9
  let mut v17: i64; // x0
  let mut v18: u64; // stack - 0x2f0 | x0 | x19
  let mut v19: *mut *const (); // x0 | x20
  let mut v20: u64; // x0
  let mut v21: u64; // x0
  let mut v22: *mut u64; // stack - 0x248 | x8
  let mut v23: u64; // x9
  let mut v24: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | stack - 0xf8 | x0 | x20 | x22 | x23
  let mut v25: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | x20 | x22 | x23
  let mut v26: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | stack - 0x80 | x20 | x22 | x23
  let mut v27: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x310 | x8
  let mut v28: u64; // stack - 0x2f8 | x1 | x4
  let mut v29: u32; // stack - 0x2d8 | stack - 0x88 | w10
  let mut v30: u32; // stack - 0x2d4
  let mut v31: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | q0 | stack - 0x188 | stack - 0x190 | stack - 0x2c8 | stack - 0x2d0
  let mut v32: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | q0 | stack - 0x180 | stack - 0x188 | stack - 0x2c0 | stack - 0x2c8 | x8
  let mut v33: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x180 | stack - 0x2c0 | x8
  let mut v34: u64; // q0 | q1 | stack - 0x178 | stack - 0x2b8
  let mut v35: [u8; 16]; // d1 | q0 | q1 | stack - 0x170 | stack - 0x2b0
  let mut v36: [u8; 16]; // d1 | q1 | stack - 0x160 | stack - 0x2a0
  let mut v37: u64; // d0 | stack - 0x150 | stack - 0x290
  let mut v38: u64; // q0 | stack - 0x148 | stack - 0x288
  let mut v39: u64; // d0 | d1 | stack - 0x140 | stack - 0x280
  let mut v40: u64; // q0 | q1 | stack - 0x138 | stack - 0x278
  let mut v41: u64; // d0 | d1 | stack - 0x130 | stack - 0x270
  let mut v42: u64; // q0 | q1 | stack - 0x128 | stack - 0x268
  let mut v43: u64; // d1 | stack - 0x120 | stack - 0x260 | x8 | x9
  let mut v44: u64; // q1 | stack - 0x258
  let mut v45: u8; // stack - 0x250 | w23 | w5
  let mut v46: *mut *const (); // q0 | stack - 0x238 | stack - 0x2e8 | stack - 0x2f0 | x24
  let mut v47: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x230 | stack - 0x2e0 | stack - 0x2e8 | x0 | x25 | x8
  let mut v48: *mut *const (); // q1 | stack - 0x228 | x0 | x20
  let mut v49: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x100 | stack - 0x190 | stack - 0x220 | stack - 0x2d0 | x8
  let mut v50: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x218
  let mut v51: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | d1 | stack - 0x180 | stack - 0x210 | stack - 0x2c0 | stack - 0xf0 | x8
  let mut v52: u64; // q0 | q1 | stack - 0x178 | stack - 0x208 | stack - 0x2b8 | stack - 0xe8
  let mut v53: u64; // d0 | d1 | stack - 0x200 | stack - 0x2b0 | stack - 0xe0
  let mut v54: u64; // q0 | q1 | stack - 0x1f8 | stack - 0x2a8 | stack - 0xd8
  let mut v55: u64; // d1 | stack - 0x1f0 | stack - 0x2a0 | stack - 0xd0
  let mut v56: u64; // q1 | stack - 0x1e8 | stack - 0x298 | stack - 0xc8
  let mut v57: u64; // d0 | stack - 0x150 | stack - 0x1e0 | stack - 0x290 | stack - 0xc0
  let mut v58: u64; // q0 | stack - 0x148 | stack - 0x1d8 | stack - 0x288 | stack - 0xb8
  let mut v59: u64; // d0 | d1 | stack - 0x140 | stack - 0x1d0 | stack - 0x280 | stack - 0xb0
  let mut v60: u64; // q0 | q1 | stack - 0x138 | stack - 0x1c8 | stack - 0x278 | stack - 0xa8
  let mut v61: u64; // d0 | d1 | stack - 0x130 | stack - 0x1c0 | stack - 0x270 | stack - 0xa0
  let mut v62: u64; // q0 | q1 | stack - 0x128 | stack - 0x1b8 | stack - 0x268 | stack - 0x98
  let mut v63: u64; // stack - 0x120 | stack - 0x1b0 | stack - 0x260 | stack - 0x90 | x8 | x9
  let mut v64: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x1a0 | x8
  let mut v65: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | x20 | x22 | x23
  let mut v66: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x190 | stack - 0x2d0
  let mut v67: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x188 | stack - 0x2c8
  let mut v68: *mut *mut *mut *mut *mut *mut *mut u64; // d1 | stack - 0x180 | stack - 0x2c0 | x8
  let mut v69: u64; // q1 | stack - 0x178 | stack - 0x2b8
  let mut v70: [u8; 16]; // q0 | stack - 0x170 | stack - 0x2b0
  let mut v71: [u8; 16]; // q1 | stack - 0x160 | stack - 0x2a0
  let mut v72: u64; // d0 | stack - 0x150 | stack - 0x290
  let mut v73: u64; // q0 | stack - 0x148 | stack - 0x288
  let mut v74: u64; // d1 | stack - 0x140 | stack - 0x280
  let mut v75: u64; // q1 | stack - 0x138 | stack - 0x278
  let mut v76: u64; // d0 | stack - 0x130 | stack - 0x270
  let mut v77: u64; // q0 | stack - 0x128 | stack - 0x268
  let mut v78: u64; // stack - 0x120 | stack - 0x260 | x8 | x9
  let mut v79: [u8; 16]; // d0 | stack - 0x100 | stack - 0x2d0 | stack - 0x2e0 | x9
  let mut v80: *mut *mut *mut *mut *mut *mut *mut u64; // q0 | stack - 0x2c8 | stack - 0xf8 | x0 | x20
  let mut v81: *mut *mut *mut *mut *mut *mut *mut u64; // d0 | stack - 0x2c0 | stack - 0xf0
  let mut v82: u64; // q0 | stack - 0x2b8 | stack - 0xe8
  let mut v83: u64; // d1 | stack - 0x2b0 | stack - 0xe0
  let mut v84: u64; // q1 | stack - 0x2a8 | stack - 0xd8
  let mut v85: u64; // d1 | stack - 0x2a0 | stack - 0xd0
  let mut v86: u64; // q1 | stack - 0x298 | stack - 0xc8
  let mut v87: u64; // d0 | stack - 0x290 | stack - 0xc0
  let mut v88: u64; // q0 | stack - 0x288 | stack - 0xb8
  let mut v89: u64; // d0 | stack - 0x280 | stack - 0xb0
  let mut v90: u64; // q0 | stack - 0x278 | stack - 0xa8
  let mut v91: u64; // d1 | stack - 0x270 | stack - 0xa0
  let mut v92: u64; // q1 | stack - 0x268 | stack - 0x98
  let mut v93: u64; // stack - 0x260 | stack - 0x90 | x8
  let mut v94: *mut *mut *mut *mut *mut *mut *mut u64; // stack - 0x198 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x80 | x2 | x20 | x22 | x23
  let mut v95: u64; // stack - 0x78
  let mut v96: u64; // stack - 0x70
  
  v14 = a3;
  v28 = a4;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1) as *mut u8;
  if v16 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *(v16 as *mut [u8; 16]) = s_10067ae99._1366_16_;
  *(&mut v16[0x10] as *mut [u8; 16]) = s_10067ae99._1382_16_;
  *(&mut v16[0x20] as *mut u64) = s_10067ae99._1398_8_;
  v79 = CONCAT48(0xd,v79);
  v2._8_8_ = v16 as u64;
  v2._0_8_ = 0x28;
  v79 = 0x28 as *mut *mut *mut *mut *mut *mut *mut u64;
  v17 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_12IpcHandshakeECs40CL2fjZNU_5delta(a1,v2);
  if v17 != 0 { // branch-flip
    v19 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v17) as *mut *const ();
    v9._0_8_ = &mut v14 as *mut u64;
    v9._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v13,0x10072c8f3,v9);
    v48 = v19;
    v9._0_8_ = 0xffffffffffffffff as *mut u8;
    v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(&mut v13,v9);
    *(*a0 as *mut u64) = 0xfffffffffffffffe;
    *(&mut (*a0)[8] as *mut u64) = v18;
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x28,1);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x28,1);
    __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_20IpcHandshakeResponseECs40CL2fjZNU_5delta(v9,a1);
    if v9._0_8_ != 0xffffffffffffffff as *mut u8 { // branch-flip
      v23 = v9._0_8_ as u64 ^ 0x8000000000000000;
      if 0 <= (v9._0_8_ as i64) {
        v23 = 1;
      }
      if v23 == 0 {
        v37 = *(a2[6] as *mut u64);
        v38 = *(&mut a2[6][8] as *mut u64);
        v39 = *(a2[7] as *mut u64);
        v40 = *(&mut a2[7][8] as *mut u64);
        v41 = *(a2[8] as *mut u64);
        v42 = *(&mut a2[8][8] as *mut u64);
        v43 = *(a2[9] as *mut u64);
        v44 = *(&mut a2[9][8] as *mut u64);
        v31 = *(a2[2] as *mut *mut *mut *mut *mut *mut *mut *mut u64);
        v32 = *(&mut a2[2][8] as *mut *mut *mut *mut *mut *mut *mut *mut u64);
        v33 = *(a2[3] as *mut *mut *mut *mut *mut *mut *mut *mut u64);
        v34 = *(&mut a2[3][8] as *mut u64);
        v35._0_16_ = a2[4];
        v36._0_16_ = a2[5];
        v9._0_16_ = *a2;
        v4._0_16_ = a2[1];
        v30 = SUB164(v4._0_16_,0xc);
        v29 = SUB164(v4._0_16_,8);
        v15 = SUB168(v4._0_16_,0);
        v45 = a5;
        v17 = __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection4sendNtB6_10IpcRequestECs40CL2fjZNU_5delta(a1,v9);
        if v17 != 0 {
          v24 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v17) as *mut *mut *mut *mut *mut *mut *mut u64;
          v13 = &mut v14 as *mut u8;
          v46 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072c90f,&mut v13);
          v80 = v24;
          v13 = 0xffffffffffffffff as *mut u8;
          v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v2,&mut v13);
          *(*a0 as *mut u64) = 0xfffffffffffffffe;
          *(&mut (*a0)[8] as *mut u64) = v18;
          a2 = &mut v9;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a2); // return-dupe
          return;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(v9);
        v18 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
        v9._0_8_ = v18 as *mut u8;
        v10 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v9) as *mut u64;
        v13 = 0xffffffffffffffff as *mut u8;
        v12 = 0;
        v64 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
        v65 = core::ptr::null_mut__;
        __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs40CL2fjZNU_5delta(v9,a1);
        if v9._0_8_ != 0xffffffffffffffff as *mut u8 {
          v26 = core::ptr::null_mut__;
          v24 = core::ptr::null_mut__;
          v25 = core::ptr::null_mut__;
          v27 = 0x1 as *mut *mut *mut *mut *mut *mut *mut u64;
          loop {
            v8 = v31;
            v7 = v15;
            v18 = v9._8_8_ as u64;
            v3 = CONCAT44(v30,v29) as *mut *mut *mut *mut *mut *mut *mut u64;
            v72 = v37;
            v73 = v38;
            v74 = v39;
            v75 = v40;
            v76 = v41;
            v77 = v42;
            v78 = v43;
            v66 = v31;
            v67 = v32;
            v68 = v33;
            v69 = v34;
            v70._0_16_ = v35._0_16_;
            v71._0_16_ = v36._0_16_;
            v16 = &mut v9._0_8_[0x7ffffffffffffff3];
            if v9._0_8_ <= (0x800000000000000c as *mut u8) {
              v16 = 0x5 as *mut u8;
            }
            if 3 <= (v16 as i64) { // branch-flip
              if 6 <= (v16 as i64) { // branch-flip
                if (v13 != 0xffffffffffffffff as *mut u8 || (v24 = (v25 as i64 + v3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64, (0x1000001 as *mut *mut *mut *mut *mut *mut *mut u64) <= v24)) {
                  v20 = __RNvCs40CL2fjZNU_5delta17unexpected_result(v14,v28);
                  /* kuna: unstructured goto to label_100017b68 */ panic!("kuna: unstructured goto to label_100017b68");
                }
                if v3 <= ((v12 - v25 as i64) as *mut *mut *mut *mut *mut *mut *mut u64) { // branch-flip
                  if v3 != core::ptr::null_mut__ {
                    /* kuna: unstructured goto to label_100017808 */ panic!("kuna: unstructured goto to label_100017808");
                  }
                }
                else {
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs40CL2fjZNU_5delta(&mut v12,v25,v3,1,1);
                  v27 = v64;
                  v24 = (v65 as i64 + v3 as i64) as *mut *mut *mut *mut *mut *mut *mut u64;
                  v25 = v65;
// label_100017808:
                  memcpy((v27 as i64 + v25 as i64) as *mut u8,v7,v3 as u64);
                }
                v65 = v24;
                if v18 as *mut *const () != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
                }
                v25 = v24;
                v26 = v24;
              }
              else {
                if v16 != 0x5 as *mut u8 {
                  if v16 != 0x3 as *mut u8 {
                    v9._8_8_ = v15 as *mut *const ();
                    v9._0_8_ = v18 as *mut u8;
                    v31 = v32;
                    v30 = ((v8 as u64) >> 0x20) as u32;
                    v29 = SUB84(v8,0);
                    v32 = v33;
                    v15 = v3;
                    v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCslVgUnQAawMN_9delta_ipc15IpcCommandErrorE4fromCs40CL2fjZNU_5delta(v9);
                    /* kuna: unstructured goto to label_100017a00 */ panic!("kuna: unstructured goto to label_100017a00");
                  }
                  if v26 != core::ptr::null_mut__ {
                    v11 = v64;
                    v95 = 0;
                    v96 = 0;
                    v94 = v26;
                    __RINvNtCsiplOEWqr4uH_10serde_json2de10from_traitNtNtB4_4read9SliceReadNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(v9,&mut v11);
                    v18 = v9._0_8_ as u64;
                    v20 = v9._8_8_ as u64;
                    if v9._0_8_ == 0xffffffffffffffff as *mut u8 {
                      v18 = __RNCNvCs40CL2fjZNU_5delta16exchange_requests2_0B3_(v14,v28,v9._8_8_);
                      /* kuna: unstructured goto to label_100017a00 */ panic!("kuna: unstructured goto to label_100017a00");
                    }
                    v89 = v39;
                    v90 = v40;
                    v91 = v41;
                    v92 = v42;
                    v93 = v43;
                    v81 = v33;
                    v82 = v34;
                    v83 = v35._0_8_;
                    v84 = v35._8_8_;
                    v85 = v36._0_8_;
                    v86 = v36._8_8_;
                    v87 = v37;
                    v88 = v38;
                    v2._8_4_ = v29;
                    v2._0_8_ = v15 as u64;
                    v2._12_4_ = v30;
                    v79 = v31;
                    v80 = v32;
                    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtCslVgUnQAawMN_9delta_ipc9IpcResultEECs40CL2fjZNU_5delta(&mut v13);
                    v13 = v18 as *mut u8;
                    v46 = v20 as *mut *const ();
                    v59 = v89;
                    v60 = v90;
                    v61 = v91;
                    v62 = v92;
                    v63 = v93;
                    v51 = v81;
                    v52 = v82;
                    v53 = v83;
                    v54 = v84;
                    v55 = v85;
                    v56 = v86;
                    v57 = v87;
                    v58 = v88;
                    v47 = v2._0_8_ as *mut *mut *mut *mut *mut *mut *mut u64;
                    v48 = v2._8_8_ as *mut *const ();
                    v49 = v79;
                    v50 = v80 as *mut *const ();
                  }
                  *(a0[6] as *mut u64) = v57;
                  *(&mut a0[6][8] as *mut u64) = v58;
                  *(a0[7] as *mut u64) = v59;
                  *(&mut a0[7][8] as *mut u64) = v60;
                  *(a0[8] as *mut u64) = v61;
                  *(&mut a0[8][8] as *mut u64) = v62;
                  *(a0[9] as *mut u64) = v63;
                  *(a0[2] as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v49;
                  *(&mut a0[2][8] as *mut *mut *const ()) = v50;
                  *(a0[3] as *mut *mut *mut *mut *mut *mut *mut *mut u64) = v51;
                  *(&mut a0[3][8] as *mut u64) = v52;
                  *(a0[4] as *mut u64) = v53;
                  *(&mut a0[4][8] as *mut u64) = v54;
                  *(a0[5] as *mut u64) = v55;
                  *(&mut a0[5][8] as *mut u64) = v56;
                  v4._8_8_ = v46 as u64;
                  v4._0_8_ = v13 as u64;
                  v5._8_8_ = v48 as u64;
                  v5._0_8_ = v47 as u64;
                  *a0 = v4._0_16_;
                  a0[1] = v5._0_16_;
                  if v12 == 0 {
                    /* kuna: unstructured goto to label_100017cf8 */ panic!("kuna: unstructured goto to label_100017cf8");
                  }
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12,1);
                  v1 = *(&mut v10[2] as *mut i32);
                  *(&mut v10[2] as *mut i32) = v1 + -1;
                  v22 = v10;
                  if v1 + -1 != 0 {
                    return;
                  }
                  /* kuna: unstructured goto to label_100017d0c */ panic!("kuna: unstructured goto to label_100017d0c");
                }
                if (v13 != 0xffffffffffffffff as *mut u8 || (v24 != core::ptr::null_mut__)) {
                  v2._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
                  v2._0_8_ = &mut v14 as u64;
                  v18 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072bf64,v2);
                  *(*a0 as *mut u64) = 0xfffffffffffffffe;
                  *(&mut (*a0)[8] as *mut u64) = v18;
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc9IpcResultECs40CL2fjZNU_5delta(v9);
                  /* kuna: unstructured goto to label_100017df8 */ panic!("kuna: unstructured goto to label_100017df8");
                }
                v63 = v43;
                v57 = v37;
                v58 = v38;
                v59 = v39;
                v60 = v40;
                v61 = v41;
                v62 = v42;
                v49 = v31;
                v50 = v32 as *mut *const ();
                v51 = v33;
                v52 = v34;
                v53 = v35._0_8_;
                v54 = v35._8_8_;
                v55 = v36._0_8_;
                v56 = v36._8_8_;
                v46 = v9._8_8_;
                v47 = v15;
                v48 = CONCAT44(v30,v29) as *mut *const ();
                v25 = core::ptr::null_mut__;
                v13 = v9._0_8_;
              }
            }
            else {
              if v16 != core::ptr::null_mut__ { // branch-flip
                if v16 == 0x1 as *mut u8 {
                  v17 = __RNvXsn_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6StderrNtB7_5Write9write_all(a6,v15);
                  /* kuna: unstructured goto to label_1000177d0 */ panic!("kuna: unstructured goto to label_1000177d0");
                }
                v11 = v15;
                v2._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta as u64;
                v2._0_8_ = &mut v11 as u64;
                v94 = v3;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x10072bf93,v2);
                v20 = v9._8_8_ as u64;
                v17 = __RNvXsn_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6StderrNtB7_5Write9write_all(a6,v9._8_8_,v15);
                if v17 != 0 {
                  v21 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v17);
                  *(*a0 as *mut u64) = 0xfffffffffffffffe;
                  *(&mut (*a0)[8] as *mut u64) = v21;
                  if v9._0_8_ != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v9._0_8_,1);
                  }
                  /* kuna: unstructured goto to label_100017da4 */ panic!("kuna: unstructured goto to label_100017da4");
                }
                if v9._0_8_ != core::ptr::null_mut__ {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v9._0_8_,1);
                }
              }
              else {
                v17 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&mut v10,v15,v3);
// label_1000177d0:
                if v17 != 0 {
                  v20 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v17);
// label_100017b68:
                  *(*a0 as *mut u64) = 0xfffffffffffffffe;
                  *(&mut (*a0)[8] as *mut u64) = v20;
// label_100017da4:
                  if v18 as *mut *const () != core::ptr::null_mut__ {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
                  }
                  /* kuna: unstructured goto to label_100017df8 */ panic!("kuna: unstructured goto to label_100017df8");
                }
              }
              if v18 as *mut *const () != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v18,1);
              }
            }
            __RINvMsa_CslVgUnQAawMN_9delta_ipcNtB6_10Connection7receiveNtB6_11IpcResponseECs40CL2fjZNU_5delta(v9,a1);
            if !(v9._0_8_ != 0xffffffffffffffff as *mut u8) {
              break;
            }
          }
        }
        v24 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v9._8_8_) as *mut *mut *mut *mut *mut *mut *mut u64;
        v9._0_8_ = &mut v14 as *mut u64;
        v9._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v2,0x10072c92a,v9);
        v80 = v24;
        v9._0_8_ = 0xffffffffffffffff as *mut u8;
        v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorNtNtCshxvaOLs88l5_5alloc6string6StringBw_EECs40CL2fjZNU_5delta(v2,v9);
// label_100017a00:
        *(*a0 as *mut u64) = 0xfffffffffffffffe;
        *(&mut (*a0)[8] as *mut u64) = v18;
// label_100017df8:
        if v12 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12,1);
        }
        if v13 != 0xffffffffffffffff as *mut u8 {
          v16 = &mut v13[0x7ffffffffffffffa];
          if v13 <= (0x8000000000000005 as *mut u8) {
            v16 = 0x5 as *mut u8;
          }
          if 4 <= (v16 as i64) { // branch-flip
            if v16 == 0x4 as *mut u8 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v13 as u64 | 8);
              v1 = *(&mut v10[2] as *mut i32);
              *(&mut v10[2] as *mut i32) = v1 + -1;
              v22 = v10;
              if v1 + -1 != 0 {
                return;
              }
              /* kuna: unstructured goto to label_100017d0c */ panic!("kuna: unstructured goto to label_100017d0c");
            }
            if v16 == 0x5 as *mut u8 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v13);
              v1 = *(&mut v10[2] as *mut i32);
              *(&mut v10[2] as *mut i32) = v1 + -1;
              v22 = v10;
              if v1 + -1 != 0 {
                return;
              }
              /* kuna: unstructured goto to label_100017d0c */ panic!("kuna: unstructured goto to label_100017d0c");
            }
          }
          else if v16 != 0x2 as *mut u8 { // branch-flip
            if v16 == 0x3 as *mut u8 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v13 as u64 | 8);
              v1 = *(&mut v10[2] as *mut i32);
              *(&mut v10[2] as *mut i32) = v1 + -1;
              v22 = v10;
              if v1 + -1 != 0 {
                return;
              }
              /* kuna: unstructured goto to label_100017d0c */ panic!("kuna: unstructured goto to label_100017d0c");
            }
          }
          else {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v13 as u64 | 8);
          }
        }
// label_100017cf8:
        v1 = *(&mut v10[2] as *mut i32);
        *(&mut v10[2] as *mut i32) = v1 + -1;
        v22 = v10;
        if v1 + -1 != 0 {
          return;
        }
// label_100017d0c:
        v22[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v22);
        return;
      }
      if v23 != 1 { // branch-flip
        v2._0_8_ = v9._8_8_ as u64;
        v13 = v2;
        v46 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x10072bea6,&mut v13);
        v32 = 0x10067eb38 as *mut *mut *mut *mut *mut *mut *mut u64;
        v33 = 0x8 as *mut *mut *mut *mut *mut *mut *mut u64;
        v34 = CONCAT62(v34._2_6_,0xe01);
        v9._0_16_ = dat_10067e880;
        v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
      }
      else {
        v11 = CONCAT44(v11._4_4_,v29) as *mut *mut *mut *mut *mut *mut *mut u64;
        v2._0_16_ = v9._0_16_;
        v79 = v15;
        v13 = __r_;
        v46 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        v47 = v2 as *mut *mut *mut *mut *mut *mut *mut u64;
        v48 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v49 = &mut v11 as *mut *mut *mut *mut *mut *mut *mut u64;
        v50 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&mut v15,0x10072be36,&mut v13);
        v33 = 0x10 as *mut *mut *mut *mut *mut *mut *mut u64;
        v34 = CONCAT62(v34._2_6_,0xd00);
        v32 = 0x10067ea00 as *mut *mut *mut *mut *mut *mut *mut u64;
        v6._8_8_ = 0;
        v6._0_8_ = v9._8_8_ as u64;
        v9._0_16_ = v6._0_16_ << 0x40;
        v18 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v9);
        if v2._0_8_ as *mut *mut *mut *mut *mut *mut u64 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2._8_8_,v2._0_8_,1);
        }
      }
    }
    else {
      v47 = __RINvMs3_Cs40CL2fjZNU_5deltaNtB6_14CommandFailure15app_unavailableNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorEB6_(v9._8_8_) as *mut *mut *mut *mut *mut *mut *mut u64;
      v13 = _Delta_app_did_not_complete_the_CLI_protocol_handshake__restart_Delta_and_retrya_sequence_;
      v46 = 0x4e as *mut *const ();
      v9._0_8_ = 0xffffffffffffffff as *mut u8;
      v18 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtB3_12ContextErrorReBw_EECs40CL2fjZNU_5delta(&mut v13,v9);
    }
    *(*a0 as *mut u64) = 0xfffffffffffffffe;
    *(&mut (*a0)[8] as *mut u64) = v18;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10IpcCommandECs40CL2fjZNU_5delta(a2);
  return;
}
