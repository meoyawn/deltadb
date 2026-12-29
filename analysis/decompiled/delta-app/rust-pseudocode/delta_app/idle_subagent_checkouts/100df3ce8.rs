// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::idle_subagent_checkouts::IdleSubagentCheckouts>::record_use
// Address: 0x100df3ce8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app23idle_subagent_checkoutsNtB4_21IdleSubagentCheckouts10record_use(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x250 | w8
  let mut v2: [u8; 256]; // stack - 0x1c8
  let mut v3: [u8; 16]; // q1 | stack - 0xb8
  let mut v4: u64; // d0 | stack - 0x210
  let mut v5: i64; // tmp_ldxn | x22 | x8
  let mut v6: i64; // tmp_ldxn | x20 | x8
  let mut v7: *mut (); // x0 | x21
  let mut v8: *mut u64; // x0
  let mut v9: i32; // w9
  let mut v10: i64; // d8 | x9
  let mut v11: i32; // w10
  let mut v12: u64; // stack - 0x1d8 | x21
  let mut v13: u64; // stack - 0x1d0 | x22
  let mut v14: [u8; 16]; // q0
  let mut v15: u64; // q0 | stack - 0x248 | w11
  let mut v16: [u8; 16]; // q1 | stack - 0x240
  let mut v17: [u8; 16]; // q0 | stack - 0x230
  let mut v18: u64; // stack - 0x220 | x10
  let mut v19: i64; // stack - 0x218 | x8
  let mut v20: u64; // q0 | stack - 0x208
  let mut v21: [u8; 16]; // q1 | stack - 0x200
  let mut v22: [u8; 16]; // q0 | stack - 0x1f0
  let mut v23: u64; // stack - 0x1e0 | x8
  let mut v24: u64; // stack - 0x1d8 | x21
  let mut v25: u64; // stack - 0x1d0 | x22
  let mut v26: u8; // stack - 0xc8
  let mut v27: [u8; 16]; // q2 | stack - 0xa8
  let mut v28: [u8; 16]; // q4 | stack - 0x98
  let mut v29: [u8; 16]; // q3 | stack - 0x88
  let mut v30: u64; // d1 | stack - 0x78
  let mut v31: u64; // q1 | stack - 0x70
  let mut v32: u64; // d2 | stack - 0x68
  let mut v33: u64; // q2 | stack - 0x60
  let mut v34: u64; // stack - 0x58 | x8
  
  (**((*((a0 as i64 + 0x60) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v1,*((a0 as i64 + 0x58) as *mut i64) + (*((*((a0 as i64 + 0x60) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
  v11 = ((v1 as u32) as i32) >> 0xd;
  v9 = v11 + -1;
  if 1 <= v11 { // branch-flip
    v11 = 0;
  }
  else {
    v11 = (1 - v11) as u32 / 400 + 1;
    v9 += v11 * 400;
    v11 *= -0x23ab1;
  }
  v19 = ((v1 >> 0x20) + ((((((v1 as u32) >> 4 & 0x1ff) + v11) - v9 / 100) + (v9 * 0x5b5 >> 2) + (v9 / 100 >> 2) + -0xaf93b) as i32) as i64 * 0x15180) * 1000 + (v15 as u32) as u64 / 1000000;
  v10 = *((*((a0 as i64 + 0x28) as *mut i64) + 0x10) as *mut i64);
  v1 = *a1;
  v15 = a1[1];
  v16._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
  v17._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
  v18 = a1[6];
  v5 = **((v10 + 0x548) as *mut *mut i64);
  **((v10 + 0x548) as *mut *mut i64) = v5 + 1;
  if 0 <= v5 {
    v12 = *((v10 + 0x548) as *mut u64);
    v5 = **((v10 + 0x558) as *mut *mut i64);
    **((v10 + 0x558) as *mut *mut i64) = v5 + 1;
    if 0 <= v5 {
      v13 = *((v10 + 0x558) as *mut u64);
      __RINvMs4_NtCs3D23YHuNlAj_7deltadb7storageNtB6_20TransactionalStorage13enqueue_writeTINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtB8_7history22HistoricalWorktreeFileNtCs6SvTSpOxgPN_6anyhow5ErrorEINtNtCshxvaOLs88l5_5alloc3vec3VecNtB1X_9HistoryIdEIB33_NtB6_32HistoryCheckpointBoundaryInstallEENCINvMsY_NtB8_6clientNtB4J_6Client5writeB1j_NCNCNCNCINvB4J_21read_history_snapshotB1V_NCNCINvB4J_22read_worktree_revisionB1V_NCNCNvB4J_27read_unloaded_worktree_file00NCB6D_s_0E0s2_0E0000E0ECs8hsSsqM5tuH_9delta_app(v2,v10 + 0x568,v10 + 0x590,0x1095602f0,&mut v1,0);
      v26 = 0;
      v4 = *a1;
      v20 = a1[1];
      v21._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
      v22._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
      v23 = a1[6];
      v10 = a2[1];
      v5 = a2[2];
      v24 = v12;
      v25 = v13;
      if (v5 == -1 || (v6 = *((v5 + 8) as *mut i64), *((v5 + 8) as *mut i64) = v6 + 1, 0 <= v6)) {
        v6 = *a2;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x109560308);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x620,8) as *mut ();
        if v7 != core::ptr::null_mut__ { // branch-flip
          memcpy(v7,&mut v4,0x150);
          *((v7 as i64 + 0x150) as *mut i64) = v10;
          v14 = *(&mut a2[3] as *mut [u8; 16]);
          *((v7 as i64 + 0x1a0) as *mut [u8; 16]) = v29._0_16_;
          *((v7 as i64 + 0x1b0) as *mut u64) = v30;
          *((v7 as i64 + 0x1b8) as *mut u64) = v31;
          *((v7 as i64 + 0x1c0) as *mut u64) = v32;
          *((v7 as i64 + 0x1c8) as *mut u64) = v33;
          *((v7 as i64 + 0x160) as *mut [u8; 16]) = v14;
          *((v7 as i64 + 0x170) as *mut [u8; 16]) = v3._0_16_;
          *((v7 as i64 + 0x158) as *mut i64) = v5;
          *((v7 as i64 + 0x1d0) as *mut u64) = v34;
          *((v7 as i64 + 0x180) as *mut [u8; 16]) = v27._0_16_;
          *((v7 as i64 + 400) as *mut [u8; 16]) = v28._0_16_;
          *((v7 as i64 + 0x618) as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v8 != core::ptr::null_mut__ {
            *v8 = v7 as u64;
            v8[1] = 0x1095576e0;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v1,v6 + 0x298,v8,0x109554500,0x109560308);
            __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCs8hsSsqM5tuH_9delta_app(&mut v1);
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x620);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x100df3f80) as *mut *const ()))(); // jump-as-call
  return;
}
