// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x00000001000188f0; symbol: delta::request_auth_attempt

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta20request_auth_attempt(mut a0: *mut i64, mut a1: *mut struct_0, mut a2: u64, mut a3: u64) // return-dupe x7
{
  let mut v1: *mut u8; // x8
  let mut v2: u8; // w25
  let mut v3: u64; // stack - 0x1a0 | x2 | x21
  let mut v4: *mut u8; // sp | stack - 0xf8 | x24 | x8
  let mut v5: i64; // stack - 0x188
  let mut v6: *mut u8; // stack - 0x190
  let mut v7: i64; // x0 | x8
  let mut v8: u64; // stack - 0x198 | x20 | x3
  let mut v9: [u8; 16]; // d0 | q1 | stack - 0x180 | stack - 0xe8
  let mut v10: [u8; 16]; // d1 | q0 | stack - 0x170 | stack - 0xd8
  let mut v11: i64; // d0 | q1 | stack - 0x160 | stack - 0xc8
  let mut v12: i64; // d2 | q0 | stack - 0x158 | stack - 0xc0
  let mut v13: i64; // d1 | q2 | stack - 0x150 | stack - 0xb8
  let mut v14: i64; // q1 | stack - 0x148 | stack - 0xb0 | x8
  let mut v15: u64; // d1 | stack - 0x140 | stack - 0xa8
  let mut v16: u64; // q1 | stack - 0x138 | stack - 0xa0
  let mut v17: u64; // d0 | stack - 0x130 | stack - 0x98
  let mut v18: u64; // q0 | stack - 0x128 | stack - 0x90
  let mut v19: u64; // d0 | stack - 0x120 | stack - 0x88
  let mut v20: u64; // q0 | stack - 0x118 | stack - 0x80
  let mut v21: u64; // d1 | stack - 0x110 | stack - 0x78
  let mut v22: u64; // q1 | stack - 0x108 | stack - 0x70
  let mut v23: u64; // stack - 0x100 | stack - 0x68 | x9
  let mut v24: *mut *const (); // d1 | stack - 0x188 | stack - 0xf0 | x0
  let mut v25: [u8; 16]; // q1 | stack - 0x180 | stack - 0xe8
  let mut v26: [u8; 16]; // q0 | stack - 0x170 | stack - 0xd8
  let mut v27: i64; // d0 | q1 | stack - 0x160 | stack - 0xc8
  let mut v28: i64; // d2 | q0 | stack - 0x158 | stack - 0xc0
  let mut v29: i64; // d1 | q2 | stack - 0x150 | stack - 0xb8
  let mut v30: i64; // q1 | stack - 0x148 | stack - 0xb0 | x8
  let mut v31: u64; // d1 | stack - 0xa8
  let mut v32: u64; // q1 | stack - 0xa0
  let mut v33: u64; // d0 | stack - 0x98
  let mut v34: u64; // q0 | stack - 0x90
  let mut v35: u64; // d0 | stack - 0x88
  let mut v36: u64; // q0 | stack - 0x80
  let mut v37: u64; // d1 | stack - 0x78
  let mut v38: u64; // q1 | stack - 0x70
  let mut v39: u64; // stack - 0x68 | x9
  
  v7 = (*a1).field_0x0;
  v2 = (*a1).field_0x29;
  v3 = a2;
  v8 = a3;
  __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v4);
  if v4 != 0xfffffffffffffffe as *mut u64 {
    v19 = v35;
    v20 = v36;
    v21 = v37;
    v22 = v38;
    v23 = v39;
    v11 = v27;
    v12 = v28;
    v13 = v29;
    v14 = v30;
    v15 = v31;
    v16 = v32;
    v17 = v33;
    v18 = v34;
    v9._0_16_ = v25._0_16_;
    v10._0_16_ = v26._0_16_;
    v6 = v4 as *mut u8;
    v5 = v24 as i64;
    if v4 != 0xffffffffffffffff as *mut u64 {
      if v4 != 0x8000000000000009 as *mut u64 { // branch-flip
        v7 = __RNvCs40CL2fjZNU_5delta17unexpected_result(a2,a3);
        *a0 = -1;
        a0[1] = v7;
        v1 = (v4 as i64 + 0x7ffffffffffffffa) as *mut u8;
        if v4 <= (0x8000000000000005 as *mut u8) {
          v1 = 0x5 as *mut u8;
        }
        if 3 < (v1 as i64) {
          if v1 == 0x4 as *mut u8 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&mut v5);
            return;
          }
          if v1 != 0x5 as *mut u8 {
            return;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v6);
          return;
        }
        if v1 == 0x2 as *mut u8 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&mut v5);
          return;
        }
        if v1 != 0x3 as *mut u8 {
          return;
        }
      }
      else {
        if (v24 as i64) <= -1 || (v7 == -0x7ffffffffffffff9) & (v2 ^ 1) != 0 {
          v9._8_8_ = SUB168(v25._0_16_,8);
          v10._0_8_ = SUB168(v26._0_16_,0);
          v10._8_8_ = SUB168(v26._0_16_,8);
          a0[4] = v10._8_8_;
          a0[5] = v27;
          a0[6] = v28;
          a0[7] = v29;
          a0[8] = v30;
          v9._0_8_ = SUB168(v25._0_16_,0);
          *a0 = v24 as i64;
          a0[1] = v9._0_8_;
          a0[2] = v9._8_8_;
          a0[3] = v10._0_8_;
          return;
        }
        v7 = __RNvCs40CL2fjZNU_5delta17unexpected_result(a2,a3);
        *a0 = -1;
        a0[1] = v7;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&mut v5);
      return;
    }
    v24 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v4 = &mut v3;
    v24 = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072c136,&mut v4) as i64;
  }
  *a0 = -1;
  a0[1] = v24 as i64;
  return;
}
