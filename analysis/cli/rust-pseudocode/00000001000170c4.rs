// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x00000001000170c4; symbol: delta::run::{closure#0}

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNCNvCs40CL2fjZNU_5delta3run0B3_(mut a0: *mut u8, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64, mut a6: u64)
{
  let mut v1: i64; // x10 | x8
  let mut v2: u64; // stack - 0x158 | stack - 0xc0 | x8
  let mut v3: [*mut *const (); 2]; // stack - 0xc0
  let mut v4: u64; // stack - 0x150 | x8
  let mut v5: [u8; 16]; // q1 | stack - 0x148
  let mut v6: u64; // d0 | stack - 0x138
  let mut v7: u64; // q0 | stack - 0x130
  let mut v8: u64; // d1 | stack - 0x128
  let mut v9: u64; // q1 | stack - 0x120
  let mut v10: u64; // d0 | stack - 0x118
  let mut v11: u64; // q0 | stack - 0x110
  let mut v12: u64; // d1 | stack - 0x108
  let mut v13: u64; // q1 | stack - 0x100
  let mut v14: u64; // d0 | stack - 0xf8
  let mut v15: u64; // q0 | stack - 0xf0
  let mut v16: u64; // d1 | stack - 0xe8
  let mut v17: u64; // q1 | stack - 0xe0
  let mut v18: u64; // d0 | stack - 0xd8
  let mut v19: u64; // q0 | stack - 0xd0
  let mut v20: u64; // stack - 0xc8 | x9
  let mut v21: [u8; 16]; // q1 | stack - 0x148 | stack - 0xb0
  let mut v22: u64; // d0 | stack - 0x138 | stack - 0xa0
  let mut v23: u64; // q0 | stack - 0x130 | stack - 0x98
  let mut v24: u64; // d1 | stack - 0x128 | stack - 0x90
  let mut v25: u64; // q1 | stack - 0x120 | stack - 0x88
  let mut v26: u64; // d0 | stack - 0x118 | stack - 0x80
  let mut v27: u64; // q0 | stack - 0x110 | stack - 0x78
  let mut v28: u64; // d1 | stack - 0x108 | stack - 0x70
  let mut v29: u64; // q1 | stack - 0x100 | stack - 0x68
  let mut v30: u64; // d0 | stack - 0x60 | stack - 0xf8
  let mut v31: u64; // q0 | stack - 0x58 | stack - 0xf0
  let mut v32: u64; // d1 | stack - 0x50 | stack - 0xe8
  let mut v33: u64; // q1 | stack - 0x48 | stack - 0xe0
  let mut v34: u64; // d0 | stack - 0x40 | stack - 0xd8
  let mut v35: u64; // q0 | stack - 0x38 | stack - 0xd0
  let mut v36: u64; // stack - 0x30 | stack - 0xc8 | x9
  
  v3[0] = INSTANCE;
  __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&mut v2,a4,a5,a6,a1,a2,a3,v3);
  if v2 == 0xfffffffffffffffe {
    *(&mut a0[8] as *mut u64) = v4;
    *a0 = 1;
    return;
  }
  v30 = v14;
  v31 = v15;
  v32 = v16;
  v33 = v17;
  v34 = v18;
  v35 = v19;
  v36 = v20;
  v22 = v6;
  v23 = v7;
  v24 = v8;
  v25 = v9;
  v26 = v10;
  v27 = v11;
  v28 = v12;
  v29 = v13;
  v21._0_16_ = v5._0_16_;
  if v2 != 0xffffffffffffffff {
    v1 = v2 + 0x7ffffffffffffffa;
    if v2 <= 0x8000000000000005 {
      v1 = 5;
    }
    if 4 <= v1 { // branch-flip
      if v1 != 4 { // branch-flip
        if v1 == 5 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&mut v2);
        }
      }
      else {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(v3 as u64 | 8);
      }
    }
    else if v1 != 2 { // branch-flip
      if v1 == 3 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(v3 as u64 | 8);
      }
    }
    else {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(v3 as u64 | 8);
    }
  }
  a0[1] = 0;
  *a0 = 0;
  return;
}
