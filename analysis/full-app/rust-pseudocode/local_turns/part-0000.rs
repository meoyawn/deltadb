// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b7c30; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context
// Demangled: <local_turns::subagents::SubagentRuntime>::latest_context
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64) // return-dupe
{
  let mut v1: u64; // x17 | x2
  let mut v2: u8; // w14
  let mut v3: u8; // w19
  let mut v4: u64; // tmp
  let mut v5: i32; // tmp
  let mut v6: [u8; 1056]; // stack - 0x1470
  let mut v7: i64; // x0
  let mut v8: u64; // d0 | x10 | x11 | x12 | x13 | x14 | x16 | x9
  let mut v9: u64; // x14 | x17 | x9
  let mut v10: i64; // tmp_ldxn | x11 | x22 | x8 | x9
  let mut v11: *mut i64; // x10 | x11 | x21
  let mut v12: *mut i64; // x10 | x11
  let mut v13: *mut i64; // x11
  let mut v14: u8; // b0 | d0 | h0 | s0 | w12
  let mut v15: u64; // x1 | x12 | x16 | x2
  let mut v16: i64; // d0 | x14 | x20
  let mut v17: *mut i64; // x0 | x19
  let mut v18: [u8; 16]; // q0 | stack - 0x1480
  let mut v19: u64; // d2
  let mut v20: u64; // d0 | stack - 0x1480
  let mut v21: u64; // q0 | stack - 0x1478
  let mut v22: u64; // stack - 0x1050
  
  v22 = 0;
  if *((a1 as i64 + 0x140) as *mut i64) != 0 {
    v8 = a2[5] ^ (a2[4] * 0x517cc1b727220a95 >> 0x3b | a2[4] * 0x2f9836e4e44152a0);
    v9 = *a2;
    v8 = v9 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0);
    v2 = *(&mut a2[1] as *mut u8);
    v8 = v2 as u64 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0);
    if v2 != 1 { // branch-flip
      v8 = (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0) ^ 0x14;
      v8 = *((a2 as i64 + 9) as *mut u64) ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0);
      v8 = *((a2 as i64 + 0x11) as *mut u64) ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0);
      v15 = *((a2 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v8 = *((a2 as i64 + 9) as *mut u64) ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0);
      v15 = *((a2 as i64 + 0x11) as *mut u64);
    }
    v15 = (v15 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v10 = *((a1 as i64 + 0x128) as *mut i64);
    v8 = *((a1 as i64 + 0x130) as *mut u64);
    v14 = (v15 >> 0x39) as u8;
    if v2 & 1 != 0 { // branch-flip
      v16 = 0;
      v15 &= v8;
      v19 = *((v10 + v15) as *mut u64);
      v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == v14),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == v14),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == v14),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == v14),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == v14),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == v14),CONCAT11(-(((v19 as u64) >> 8) as u8 == v14),-(v19 as u8 == v14)))))))) & 0x8080808080808080;
// label_1013b7d20:
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(((v19 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v19 as u64) >> 8) as u8 == 0xff),-(v19 as u8 == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_1013b7f40 */ panic!("kuna: unstructured goto to label_1013b7f40");
        }
        v16 += 8;
        v15 = v15 + v16 & v8;
        v19 = *((v10 + v15) as *mut u64);
        v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == v14),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == v14),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == v14),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == v14),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == v14),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == v14),CONCAT11(-(((v19 as u64) >> 8) as u8 == v14),-(v19 as u8 == v14)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1013b7d20 */ panic!("kuna: unstructured goto to label_1013b7d20");
      }
      v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v7 = v10 + (v15 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v8) * -0x88;
      if ((!(a2[5] == *((v7 + -0x60) as *mut u64) && a2[4] == *((v7 + -0x68) as *mut u64)) || (v9 != *((v7 + -0x88) as *mut u64))) || ((*((v7 + -0x80) as *mut u8) == b'\0' || (!(*((a2 as i64 + 0x11) as *mut i64) == *((v7 + -0x77) as *mut i64) && *((a2 as i64 + 9) as *mut i64) == *((v7 + -0x7f) as *mut i64)))))) {
        v1 = v1 - 1 & v1;
        /* kuna: unstructured goto to label_1013b7d20 */ panic!("kuna: unstructured goto to label_1013b7d20");
      }
    }
    else {
      v16 = 0;
      v15 &= v8;
      v19 = *((v10 + v15) as *mut u64);
      v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == v14),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == v14),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == v14),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == v14),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == v14),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == v14),CONCAT11(-(((v19 as u64) >> 8) as u8 == v14),-(v19 as u8 == v14)))))))) & 0x8080808080808080;
// label_1013b7dd4:
      if v1 == 0 {
        if NEON_umaxv(CONCAT17(-(((v19 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v19 as u64) >> 8) as u8 == 0xff),-(v19 as u8 == 0xff)))))))),1) & 1 != 0 {
          /* kuna: unstructured goto to label_1013b7f40 */ panic!("kuna: unstructured goto to label_1013b7f40");
        }
        v16 += 8;
        v15 = v15 + v16 & v8;
        v19 = *((v10 + v15) as *mut u64);
        v1 = CONCAT17(-(((v19 as u64) >> 0x38) as u8 == v14),CONCAT16(-(((v19 as u64) >> 0x30) as u8 == v14),CONCAT15(-(((v19 as u64) >> 0x28) as u8 == v14),CONCAT14(-(((v19 as u64) >> 0x20) as u8 == v14),CONCAT13(-(((v19 as u64) >> 0x18) as u8 == v14),CONCAT12(-(((v19 as u64) >> 0x10) as u8 == v14),CONCAT11(-(((v19 as u64) >> 8) as u8 == v14),-(v19 as u8 == v14)))))))) & 0x8080808080808080;
        /* kuna: unstructured goto to label_1013b7dd4 */ panic!("kuna: unstructured goto to label_1013b7dd4");
      }
      v4 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
      v4 = (v4 & 0xffff0000ffff0000) >> 0x10 | (v4 & 0xffff0000ffff) << 0x10;
      v7 = v10 + (v15 + ((LZCOUNT(v4 >> 0x20 | v4 << 0x20) as u64) >> 3) & v8) * -0x88;
      if (((!(a2[5] == *((v7 + -0x60) as *mut u64) && a2[4] == *((v7 + -0x68) as *mut u64)) || (v9 != *((v7 + -0x88) as *mut u64))) || (*((v7 + -0x80) as *mut u8) & 1 != 0)) || (!((*((a2 as i64 + 9) as *mut i64) == *((v7 + -0x7f) as *mut i64) && *((a2 as i64 + 0x11) as *mut i64) == *((v7 + -0x77) as *mut i64)) && *((a2 as i64 + 0x19) as *mut i32) == *((v7 + -0x6f) as *mut i32)))) {
        v1 = v1 - 1 & v1;
        /* kuna: unstructured goto to label_1013b7dd4 */ panic!("kuna: unstructured goto to label_1013b7dd4");
      }
    }
    v10 = *((v7 + -0x28) as *mut i64);
    if v10 != 0 {
      v11 = *((v7 + -0x40) as *mut *mut i64);
      v16 = *v11;
      v8 = CONCAT17(-(0 <= v16),CONCAT16(-(b'\0' <= (((v16 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v16 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v16 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v16 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v16 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v16 as u64) >> 8) as u8)),-(b'\0' <= (v16 as u8)))))))));
      v12 = v11;
      loop {
        v8 &= 0x8080808080808080;
        v12 = &mut v12[1];
        if v8 != 0 {
          break;
        }
        v16 = *v12;
        v8 = CONCAT17(-(0 <= v16),CONCAT16(-(b'\0' <= (((v16 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v16 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v16 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v16 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v16 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v16 as u64) >> 8) as u8)),-(b'\0' <= (v16 as u8)))))))));
        v11 = &mut v11[-0x1460];
      }
      v9 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
      v9 = (v9 & 0xffff0000ffff0000) >> 0x10 | (v9 & 0xffff0000ffff) << 0x10;
      v5 = ((LZCOUNT(v9 >> 0x20 | v9 << 0x20) as u64) >> 3) as i32;
      v17 = &mut v11[-v5 as i64 * 0x28c + -0x28b];
      v8 = v8 - 1 & v8;
      v9 = v11[-v5 as i64 * 0x28c + -1];
      loop {
        v10 -= 1;
        if v8 == 0 {
          v13 = v12;
          if v10 == 0 {
            __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v6,v17);
            v10 = *(v17[0x284] as *mut i64);
            *(v17[0x284] as *mut i64) = v10 + 1;
            if v10 != -1 {
              v18 = *(&mut v17[0x284] as *mut [u8; 16]);
              v10 = *(v17[0x285] as *mut i64);
              *(v17[0x285] as *mut i64) = v10 + 1;
              if 0 <= v10 {
                v16 = v17[0x286];
                v11 = v17[0x287] as *mut i64;
                v10 = *v11;
                *v11 = v10 + 1;
                if 0 <= v10 {
                  v10 = v17[0x288];
                  v3 = *(&mut v17[0x289] as *mut u8);
                  memcpy(a0,v6,0x1420);
                  v20 = SUB168(v18,0);
                  v21 = SUB168(v18,8);
                  a0[0x284] = v20;
                  a0[0x285] = v21;
                  a0[0x286] = v16;
                  a0[0x287] = v11 as u64;
                  a0[0x288] = v10;
                  *(&mut a0[0x289] as *mut u8) = v3;
                  return;
                }
              }
            }
            (*(SoftwareBreakpoint(1,0x1013b7ff8) as *mut *const ()))(); // jump-as-call
            return;
          }
          loop {
            v12 = &mut v13[1];
            v16 = *v13;
            v11 = &mut v11[-0x1460];
            v8 = CONCAT17(-(0 <= v16),CONCAT16(-(b'\0' <= (((v16 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v16 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v16 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v16 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v16 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v16 as u64) >> 8) as u8)),-(b'\0' <= (v16 as u8))))))))) & 0x8080808080808080;
            v13 = v12;
            if !(v8 == 0) {
              break;
            }
          }
        }
        v15 = (v8 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v8 >> 7 & 0xff00ff00ff00ff) << 8;
        v15 = (v15 & 0xffff0000ffff0000) >> 0x10 | (v15 & 0xffff0000ffff) << 0x10;
        v8 = v8 - 1 & v8;
        v5 = ((LZCOUNT(v15 >> 0x20 | v15 << 0x20) as u64) >> 3) as i32;
        if v9 <= (v11[-v5 as i64 * 0x28c + -1] as u64) {
          v9 = v11[-v5 as i64 * 0x28c + -1];
          v17 = &mut v11[-v5 as i64 * 0x28c + -0x28b];
        }
      }
    }
  }
// label_1013b7f40:
  *a0 = 2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b7ff8; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14scheduled_wake
// Demangled: <local_turns::subagents::SubagentRuntime>::scheduled_wake
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14scheduled_wake(mut a0: *mut (), mut a1: *mut u64) -> u64 // return-dupe
{
  let mut v1: u64; // d0 | stack - 0x70
  let mut v2: u64; // x10 | x8 | x9
  let mut v3: u64; // x10 | x8 | x9
  let mut v4: u64; // q0 | stack - 0x68
  let mut v5: [u8; 16]; // q1 | stack - 0x60
  let mut v6: [u8; 16]; // q0 | stack - 0x50
  let mut v7: u64; // stack - 0x40 | x8
  
  v1 = *a1;
  v4 = a1[1];
  v5._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
  v6._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
  v7 = a1[6];
  if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator10is_running(a0,&mut v1) & 1 != 0 {
    return 1;
  }
  if *((a0 as i64 + 0x180) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x168,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 1;
    }
  }
  v1 = *a1;
  v4 = a1[1];
  v5._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
  v6._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
  v7 = a1[6];
  if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(a0,&mut v1) & 1 != 0 {
    return 3;
  }
  if *((a0 as i64 + 0x1a0) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x188,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 4;
    }
  }
  if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x1a8,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 0x12;
    }
  }
  if *((a0 as i64 + 0x1e0) as *mut i64) == 0 {
    return 0xff;
  }
  v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
  v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
  v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
  if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
    v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
    v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
  }
  else {
    v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v3 = *((a1 as i64 + 0x11) as *mut u64);
  }
  v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
  v2 = a1[6];
  if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1V_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB3S_(a0 as i64 + 0x1c8,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) == 0 {
    return 0xff;
  }
  return 0x12;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b8358; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime20start_admitted_turns
// Demangled: <local_turns::subagents::SubagentRuntime>::start_admitted_turns
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime20start_admitted_turns(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64) // return-dupe
{
  let mut v1: u64; // x0 | x16
  let mut v2: u32; // stack - 0x1dcd8 | stack - 0x27f54 | w1 | w10 | w9
  let mut v3: u32; // stack - 0x1dcd4 | stack - 0x27f58 | w2 | w8
  let mut v4: i64; // x11
  let mut v5: u8; // stack - 0x1c8b0 | stack - 0x26a10 | stack - 0x27e98 | stack - 0x27ed8 | w19
  let mut v6: u64; // tmp
  let mut v7: [u8; 16]; // q0 | stack - 0x1c860 | stack - 0x27eb7 | stack - 0x27ebf | stack - 0x27ec0
  let mut v8: [u8; 16]; // q1 | stack - 0x1c850 | stack - 0x27ea7 | stack - 0x27ea8 | stack - 0x27eaf | stack - 0x27eb0
  let mut v9: i64; // x13
  let mut v10: [u8; 16]; // q0 | stack - 0x1c878 | stack - 0x1c87c | stack - 0x1c880
  let mut v11: [u8; 16]; // q1 | stack - 0x1c868 | stack - 0x1c870
  let mut v12: i32; // stack - 0x1c880 | w8
  let mut v13: [i32; 2]; // stack - 0x1c880 | stack - 0x241d0 | w8
  let mut v14: u64; // stack - 0x1c8b8 | stack - 0x26a18 | stack - 0x27ea0 | stack - 0x27ee0 | x25 | x9
  let mut v15: u64; // d0 | stack - 0x1c880 | stack - 0x1c8b8 | stack - 0x26a18 | stack - 0x27ea0 | stack - 0x27ee0 | x25
  let mut v16: u64; // stack - 0x27f40 | x10 | x11 | x8
  let mut v17: [u8; 3592]; // stack - 0x27e68
  let mut v18: *mut i64; // stack - 0x26a48 | x8
  let mut v19: [*mut i64; 2]; // stack - 0x26a40 | x8
  let mut v20: [*mut i64; 3]; // stack - 0x26a30 | x8
  let mut v21: u32; // stack - 0x1dcd8 | stack - 0x27f54 | w1 | w10 | w9
  let mut v22: [u8; 5152]; // stack - 0x255f8
  let mut v23: [u8; 5152]; // stack - 0x241b0
  let mut v24: [u8; 5152]; // stack - 0x22d90
  let mut v25: [u8; 5200]; // stack - 0x21970
  let mut v26: [u8; 10312]; // stack - 0x20520
  let mut v27: [u8; 116704]; // stack - 0x1c840
  let mut v28: u64; // stack - 0x1c8b8 | stack - 0x26a18 | stack - 0x27ea0 | stack - 0x27ee0 | x25
  let mut v29: i64; // stack - 0x27f60 | x0 | x9
  let mut v30: *mut u64; // x0 | x27
  let mut v31: *mut (); // x0 | x28
  let mut v32: u64; // d2 | stack - 0x1c870 | stack - 0x1c890 | stack - 0x27e78 | x10 | x12 | x28 | x8
  let mut v33: i64; // stack - 0x1dcd0 | stack - 0x27f50 | x28 | x8 | x9
  let mut v34: *mut u64; // stack - 0x27f68 | x9
  let mut v35: *mut u64; // stack - 0x27f70 | x10 | x9
  let mut v36: u64; // stack - 0x27e8f | x1 | x10 | x15 | x17 | x9
  let mut v37: u64; // x10 | x9
  let mut v38: i64; // q0 | stack - 0x27f30 | tmp_ldxn | x10 | x8 | x9
  let mut v39: *mut u64; // stack - 0x27f90 | x10 | x8 | x9
  let mut v40: *mut u64; // stack - 0x27f98 | x11 | x8
  let mut v41: u8; // b0 | d0 | h0 | s0 | w12
  let mut v42: u64; // x14 | x9
  let mut v43: u64; // stack - 0x1c8b8 | stack - 0x26a18 | stack - 0x27ea0 | stack - 0x27ee0 | stack - 0x27f40 | x10 | x11 | x25
  let mut v44: i64; // x27
  let mut v45: *mut u64; // stack - 0x27fa0 | x27 | x8
  let mut v46: u64; // d1 | q0 | stack - 0x241d8 | x28
  let mut v47: [u8; 16]; // d1 | q1
  let mut v48: u8; // h1
  let mut v49: u8; // s1
  let mut v50: u8; // s1
  let mut v51: u8; // d1
  let mut v52: u8; // d1
  let mut v53: u8; // d1
  let mut v54: u8; // d1
  let mut v55: u64; // stack - 0x27f38 | x12 | x9
  let mut v56: i64; // stack - 0x27f30 | x10 | x9
  let mut v57: u64; // stack - 0x27f28 | x8
  let mut v58: [u8; 16]; // d0 | q0 | stack - 0x27f20
  let mut v59: u64; // d1 | stack - 0x27f10
  let mut v60: u64; // q1 | stack - 0x27f08
  let mut v61: u64; // d0 | stack - 0x27f00
  let mut v62: [u8; 7]; // stack - 0x27ef8
  let mut v63: u8; // stack - 0x27ef1
  let mut v64: [u8; 7]; // stack - 0x27ef0
  let mut v65: u8; // stack - 0x1c8b0 | stack - 0x26a10 | stack - 0x27e98 | stack - 0x27ed8 | w19
  let mut v66: [u8; 7]; // stack - 0x27ed7
  let mut v67: u8; // stack - 0x27ed0
  let mut v68: [u8; 7]; // stack - 0x27ecf
  let mut v69: u8; // stack - 0x27ec8
  let mut v70: [u8; 7]; // stack - 0x27ec7
  let mut v71: u8; // stack - 0x27ec0
  let mut v72: u64; // q0 | stack - 0x27ebf
  let mut v73: [u8; 7]; // stack - 0x27eb7
  let mut v74: u8; // stack - 0x27eb0
  let mut v75: [u8; 7]; // stack - 0x27eaf
  let mut v76: u8; // stack - 0x27ea8
  let mut v77: [u8; 7]; // stack - 0x27ea7
  let mut v78: u64; // stack - 0x1c8b8 | stack - 0x26a18 | stack - 0x27ea0 | stack - 0x27ee0 | x25
  let mut v79: u8; // stack - 0x1c8b0 | stack - 0x26a10 | stack - 0x27e98 | stack - 0x27ed8 | w19
  let mut v80: [u8; 16]; // q0 | stack - 0x1c8af | stack - 0x27e8f | stack - 0x27e97 | x0 | x1 | x10 | x11 | x15 | x16
  let mut v81: u32; // stack - 0x27e87
  let mut v82: u32; // stack - 0x27e80 | stack - 0x27e83
  let mut v83: [u8; 7]; // stack - 0x1c897 | stack - 0x27e7f
  let mut v84: u8; // stack - 0x1c890 | stack - 0x27e78
  let mut v85: [u8; 7]; // stack - 0x1c88f | stack - 0x27e77
  let mut v86: u64; // q2 | stack - 0x1c888 | stack - 0x27e70 | x9
  let mut v87: u64; // stack - 0x27060
  let mut v88: u8; // stack - 0x1c8b0 | stack - 0x26a10 | stack - 0x27e98 | stack - 0x27ed8 | w19
  let mut v89: [u8; 7]; // stack - 0x26a0f
  let mut v90: u8; // stack - 0x26a08
  let mut v91: [u8; 7]; // stack - 0x26a07
  let mut v92: u8; // stack - 0x26a00
  let mut v93: [u8; 15]; // stack - 0x269ff
  let mut v94: u8; // stack - 0x269f0
  let mut v95: [u8; 7]; // stack - 0x269ef
  let mut v96: u64; // stack - 0x241d8 | x28
  let mut v97: i64; // stack - 0x241c8 | x0
  let mut v98: u32; // stack - 0x1dcd4 | stack - 0x27f58 | w2 | w8
  let mut v99: i64; // q0 | stack - 0x1dcd0 | stack - 0x27f50 | x28 | x8 | x9
  let mut v100: [u8; 16]; // q0 | stack - 0x1dcc8
  let mut v101: u8; // stack - 0x1c8b0 | stack - 0x26a10 | stack - 0x27e98 | stack - 0x27ed8 | w19
  let mut v102: [u8; 16]; // q0 | stack - 0x1c8af | stack - 0x27e97
  let mut v103: u64; // d1 | stack - 0x1c89f | stack - 0x27e87
  let mut v104: [u8; 7]; // stack - 0x1c897 | stack - 0x27e7f
  let mut v105: u8; // stack - 0x1c890 | stack - 0x27e78
  let mut v106: [u8; 7]; // stack - 0x1c88f | stack - 0x27e77
  let mut v107: u64; // q2 | stack - 0x1c888 | stack - 0x27e70 | x9
  let mut v108: u32; // stack - 0x1c87c
  let mut v109: i64; // q0 | stack - 0x1c878 | stack - 0x1c880 | x8
  let mut v110: u64; // d1 | stack - 0x1c870 | stack - 0x26a18 | x28 | x9
  let mut v111: i64; // q1 | stack - 0x1c868 | x10
  
  v87 = 0;
  v16 = *a1;
  v55 = a1[1];
  v57 = a1[2];
  v56 = 0;
  v29 = *a2;
  v2 = *(&mut a2[1] as *mut u32);
  v3 = *((a2 as i64 + 0xc) as *mut u32);
  if v57 != 0 {
    v33 = a2[2];
    v34 = (&mut v12 as u64 | 4) as *mut u64;
    v35 = (v13 as u64 | 4) as *mut u64;
// label_1013b84f4:
    v43 = 0;
    if v16 <= v56 + 1 {
      v43 = v16;
    }
    v38 = (v56 + 1) - v43;
    v57 -= 1;
    v39 = (v55 + v56 * 0x40) as *mut u64;
    v43 = *v39;
    v5 = *(&mut v39[1] as *mut u8);
    v61 = *((v39 as i64 + 0x29) as *mut u64);
    v62 = *((v39 as i64 + 0x31) as *mut u64) as [u8; 7];
    v64 = (v39[7] >> 8) as [u8; 7];
    v63 = v39[7] as u8;
    v58._0_16_ = *((v39 as i64 + 9) as *mut [u8; 16]);
    v59 = *((v39 as i64 + 0x19) as *mut u64);
    v60 = *((v39 as i64 + 0x21) as *mut u64);
    v56 = v38;
    if v5 != 2 {
      v67 = ((*((v39 as i64 + 9) as *mut u64) as u64) >> 0x38) as u8;
      v66 = *((v39 as i64 + 9) as *mut u64) as [u8; 7];
      v69 = ((*((v39 as i64 + 0x11) as *mut u64) as u64) >> 0x38) as u8;
      v68 = *((v39 as i64 + 0x11) as *mut u64) as [u8; 7];
      v72 = *((v39 as i64 + 0x21) as *mut u64);
      v71 = ((*((v39 as i64 + 0x19) as *mut u64) as u64) >> 0x38) as u8;
      v70 = *((v39 as i64 + 0x19) as *mut u64) as [u8; 7];
      v74 = ((*((v39 as i64 + 0x29) as *mut u64) as u64) >> 0x38) as u8;
      v73 = *((v39 as i64 + 0x29) as *mut u64) as [u8; 7];
      v75 = *((v39 as i64 + 0x31) as *mut u64) as [u8; 7];
      v77 = (v39[7] >> 8) as [u8; 7];
      v76 = v39[7] as u8;
      v80._0_16_ = *((v39 as i64 + 9) as *mut [u8; 16]);
      v103 = *((v39 as i64 + 0x19) as *mut u64);
      v104 = *((v39 as i64 + 0x21) as *mut u64) as [u8; 7];
      v32 = v39[5];
      v86 = v39[6];
      v106 = (v32 >> 8) as [u8; 7];
      v105 = v32 as u8;
      v82 = (v103 >> 0x20) as u32;
      v81 = v103 as u32;
      v15 = v43;
      v65 = v5;
      v78 = v43;
      v79 = v5;
      v83 = v104;
      v84 = v105;
      v85 = v106;
      v28 = v43;
      v101 = v5;
      v102._0_16_ = v80._0_16_;
      v107 = v86;
      if *((a0 as i64 + 0x160) as *mut i64) != 0 {
        v82._3_1_ = (v103 >> 0x38) as u8;
        v42 = CONCAT71(v104,v82._3_1_);
        v36 = v32 ^ (((v42 * 0x517cc1b727220a95) as u64) >> 0x3b | v42 * 0x2f9836e4e44152a0);
        v36 = v43 ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0);
        v36 = v5 as u64 ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0);
        if v5 & 1 != 0 { // branch-flip
          v37 = v80._0_8_ ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0);
          v36 = v80._8_8_;
        }
        else {
          v36 = (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0) ^ 0x14;
          v36 = v80._0_8_ ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0);
          v37 = v80._8_8_ ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0);
          v36 = v103 & 0xffffffff;
        }
        v36 ^= v37 * 0x517cc1b727220a95 >> 0x3b | v37 * 0x2f9836e4e44152a0;
        v36 = (v86 ^ (v36 * 0x517cc1b727220a95 >> 0x3b | v36 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v4 = *((a0 as i64 + 0x148) as *mut i64);
        v37 = *((a0 as i64 + 0x150) as *mut u64);
        v41 = (v36 >> 0x39) as u8;
        v9 = CONCAT71(v104,v82._3_1_);
        v42 = 0;
        if v5 & 1 != 0 { // branch-flip
          v36 &= v37;
          v47._0_8_ = *((v4 + v36) as *mut u64);
          v47._8_8_ = 0;
          v1 = CONCAT17(-((v47._0_8_ >> 0x38) as u8 == v41),CONCAT16(-((v47._0_8_ >> 0x30) as u8 == v41),CONCAT15(-((v47._0_8_ >> 0x28) as u8 == v41),CONCAT14(-((v47._0_8_ >> 0x20) as u8 == v41),CONCAT13(-((v47._0_8_ >> 0x18) as u8 == v41),CONCAT12(-((v47._0_8_ >> 0x10) as u8 == v41),CONCAT11(-((v47._0_8_ >> 8) as u8 == v41),-(v47._0_8_ as u8 == v41)))))))) & 0x8080808080808080;
// label_1013b8650:
          if v1 != 0 {
            v6 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
            v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
            v44 = v4 + (v36 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v37) * -0x28a8;
            if ((v32 == *((v44 + -0x2880) as *mut u64) && v9 == *((v44 + -0x2888) as *mut i64) && (v43 == *((v44 + -0x28a8) as *mut u64))) && ((*((v44 + -0x28a0) as *mut u8) != b'\0' && ((v80._8_8_ == *((v44 + -0x2897) as *mut u64) && v80._0_8_ == *((v44 + -0x289f) as *mut u64) && (v86 == *((v44 + -0x2878) as *mut u64))))))) {
              /* kuna: unstructured goto to label_1013b8710 */ panic!("kuna: unstructured goto to label_1013b8710");
            }
            v1 = v1 - 1 & v1;
            /* kuna: unstructured goto to label_1013b8650 */ panic!("kuna: unstructured goto to label_1013b8650");
          }
          if NEON_umaxv(CONCAT17(-(SUB161(v47._0_16_,7) == 0xff),CONCAT16(-(SUB161(v47._0_16_,6) == 0xff),CONCAT15(-(SUB161(v47._0_16_,5) == 0xff),CONCAT14(-(SUB161(v47._0_16_,4) == 0xff),CONCAT13(-(SUB161(v47._0_16_,3) == 0xff),CONCAT12(-(SUB161(v47._0_16_,2) == 0xff),CONCAT11(-(SUB161(v47._0_16_,1) == 0xff),-(SUB161(v47._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v42 += 8;
            v36 = v36 + v42 & v37;
            v47._0_8_ = *((v4 + v36) as *mut u64);
            v47._8_8_ = 0;
            v1 = CONCAT17(-((v47._0_8_ >> 0x38) as u8 == v41),CONCAT16(-((v47._0_8_ >> 0x30) as u8 == v41),CONCAT15(-((v47._0_8_ >> 0x28) as u8 == v41),CONCAT14(-((v47._0_8_ >> 0x20) as u8 == v41),CONCAT13(-((v47._0_8_ >> 0x18) as u8 == v41),CONCAT12(-((v47._0_8_ >> 0x10) as u8 == v41),CONCAT11(-((v47._0_8_ >> 8) as u8 == v41),-(v47._0_8_ as u8 == v41)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1013b8650 */ panic!("kuna: unstructured goto to label_1013b8650");
          }
        }
        else {
          loop {
            v36 &= v37;
            v46 = *((v4 + v36) as *mut u64);
            v48 = ((v46 as u64) >> 8) as u8;
            v49 = ((v46 as u64) >> 0x10) as u8;
            v50 = ((v46 as u64) >> 0x18) as u8;
            v51 = ((v46 as u64) >> 0x20) as u8;
            v52 = ((v46 as u64) >> 0x28) as u8;
            v53 = ((v46 as u64) >> 0x30) as u8;
            v54 = ((v46 as u64) >> 0x38) as u8;
            v1 = CONCAT17(-(v54 == v41),CONCAT16(-(v53 == v41),CONCAT15(-(v52 == v41),CONCAT14(-(v51 == v41),CONCAT13(-(v50 == v41),CONCAT12(-(v49 == v41),CONCAT11(-(v48 == v41),-(v46 as u8 == v41)))))))) & 0x8080808080808080;
            while v1 != 0 {
              v6 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
              v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
              v44 = v4 + (v36 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v37) * -0x28a8;
              if (((v32 == *((v44 + -0x2880) as *mut u64) && v9 == *((v44 + -0x2888) as *mut i64) && (v43 == *((v44 + -0x28a8) as *mut u64))) && (*((v44 + -0x28a0) as *mut u8) & 1 == 0)) && (((v80._0_8_ == *((v44 + -0x289f) as *mut u64) && v80._8_8_ == *((v44 + -0x2897) as *mut u64)) && v103 & 0xffffffff == *((v44 + -0x288f) as *mut u32) as u64 && (v86 == *((v44 + -0x2878) as *mut u64))))) {
                /* kuna: unstructured goto to label_1013b8710 */ panic!("kuna: unstructured goto to label_1013b8710");
              }
              v1 = v1 - 1 & v1;
            }
            if NEON_umaxv(CONCAT17(-(v54 == 0xff),CONCAT16(-(v53 == 0xff),CONCAT15(-(v52 == 0xff),CONCAT14(-(v51 == 0xff),CONCAT13(-(v50 == 0xff),CONCAT12(-(v49 == 0xff),CONCAT11(-(v48 == 0xff),-(v46 as u8 == 0xff)))))))),1) & 1 != 0 {
              break;
            }
            v42 += 8;
            v36 += v42;
          }
        }
      }
      /* kuna: unstructured goto to label_1013b8768 */ panic!("kuna: unstructured goto to label_1013b8768");
    }
    v29 = *a2; // crossjump-dupe
    v2 = *(&mut a2[1] as *mut u32);
    v3 = *((a2 as i64 + 0xc) as *mut u32);
  }
// label_1013b8d14:
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v29,v2,v3);
  if v16 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v16 << 6,8);
  return;
// label_1013b8710:
  v90 = ((*((v39 as i64 + 9) as *mut u64) as u64) >> 0x38) as u8;
  v89 = *((v39 as i64 + 9) as *mut u64) as [u8; 7];
  v92 = ((*((v39 as i64 + 0x11) as *mut u64) as u64) >> 0x38) as u8;
  v91 = *((v39 as i64 + 0x11) as *mut u64) as [u8; 7];
  v93._0_15_ = SUB1615(*((v39 as i64 + 0x19) as *mut [u8; 16]),0);
  v95 = (v39[5] >> 8) as [u8; 7];
  v94 = v39[5] as u8;
  v14 = v43;
  v88 = v5;
  __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(&mut v12,a0,&mut v14);
  if CONCAT44(v108,v12) == 2 {
// label_1013b8768:
    __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator11finish_turn(&mut v14,a0,&mut v15);
    v109 = CONCAT71(v89,v88);
    v111 = v109 + CONCAT71(v91,v90) * 0x40;
    v108 = ((v89 as [u8; 7]) >> 0x18) as u32;
    v12 = v109 as i32;
    v110 = v14;
    __RNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque11spec_extendINtB7_8VecDequeNtNtCs9gzNNEMJy83_12delta_runner20subagent_coordinator21SubagentTurnAdmissionEINtB5_10SpecExtendB1k_INtNtNtBb_3vec9into_iter8IntoIterB1k_EE11spec_extendCsaMBZRxWanwt_11local_turns(&mut v16,&mut v12);
    /* kuna: unstructured goto to label_1013b87a4 */ panic!("kuna: unstructured goto to label_1013b87a4");
  }
  memcpy(v17,&mut v12,0x1450);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16pending_comments(&mut v12,v44 + -0x1450);
  v32 = v110;
  if CONCAT44(v108,v12) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v109,CONCAT44(v108,v12) << 4,1);
  }
  if (v32 == 0 && (__RNvNtCsaMBZRxWanwt_11local_turns9subagents24owns_runnable_activation(v44 + -0x1450) != 0)) {
    __RNvMsl_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread24pending_completion_merge(&mut v12,v44 + -0x2870);
    if v12 as u8 != 0x1 {
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v44 + -0x2870);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v12,v44 + -0x1450);
      v46 = *((v44 + -0x30) as *mut u64);
      memcpy(&mut v14,&mut v21,0x1420);
      memcpy(v22,&mut v12,0x1420);
      v39 = *((v44 + -0x18) as *mut *mut u64);
      v32 = *v39;
      *v39 = v32 + 1;
      v96 = v46;
      if 0xffffffffffffffff <= v32 {
        (*(SoftwareBreakpoint(1,0x1013b8d58) as *mut *const ()))(); // jump-as-call, return-dupe
        return;
      }
      v40 = *((v44 + -0x10) as *mut *mut u64);
      v32 = *v40;
      *v40 = v32 + 1;
      if 0xffffffffffffffff <= v32 {
        (*(SoftwareBreakpoint(1,0x1013b8d58) as *mut *const ()))();
        return;
      }
      v45 = *((v44 + -8) as *mut *mut u64);
      v32 = *v45;
      *v45 = v32 + 1;
      if (0xffffffffffffffff <= v32 || ((v33 != -1 && (v38 = *((v33 + 8) as *mut i64), *((v33 + 8) as *mut i64) = v38 + 1, v38 < 0)))) {
        (*(SoftwareBreakpoint(1,0x1013b8d58) as *mut *const ()))();
        return;
      }
      v100._0_16_ = *(&mut a2[3] as *mut [u8; 16]);
      v21 = v2;
      v98 = v3;
      v99 = v33;
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v12,&mut v21);
      if v12 == 0 {
        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextcapacity_overflowerror_outputdelta_runner::turn_,0x34,s_1095a4420); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v46 = v34[1];
      *v35 = *v34;
      v35[1] = v46;
      *((v35 as i64 + 0xc) as *mut [u8; 16]) = *((v34 as i64 + 0xc) as *mut [u8; 16]);
      v13[0] = v12;
      if v33 != -1 {
        v38 = *((v33 + 8) as *mut i64);
        *((v33 + 8) as *mut i64) = v38 + -1;
        LORelease();
        if v38 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,0x50,8);
        }
      }
      __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v12,v13);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v23,&mut v14);
      __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v24,v22);
      v46 = v96;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2878,8) as *mut u64;
      if v30 != core::ptr::null_mut__ { // branch-flip
        *v30 = 1;
        v30[1] = 1;
        memcpy(&mut v30[2],v23,0x2840);
        v30[0x50a] = v46;
        v10._4_4_ = v108;
        v10._0_4_ = v12;
        v10._8_8_ = v109;
        v11._8_8_ = v111;
        v11._0_8_ = v110;
        *(&mut v30[0x50b] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v30[0x50d] as *mut [u8; 16]) = v11._0_16_;
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v13);
        if v97 != -1 {
          v38 = *((v97 + 8) as *mut i64);
          *((v97 + 8) as *mut i64) = v38 + -1;
          LORelease();
          if v38 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v97,0x50,8);
          }
        }
        memcpy(v25,v17,0x1450);
        memcpy(v26,&mut v14,0x2848);
        if (v33 != -1 && (v38 = *((v33 + 8) as *mut i64), *((v33 + 8) as *mut i64) = v38 + 1, v38 < 0)) {
          (*(SoftwareBreakpoint(1,0x1013b8d58) as *mut *const ()))();
          return;
        }
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v21,v29,0x109597558);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v31 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x20550,0x10) as *mut ();
        if v31 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1013b8d64 */ panic!("kuna: unstructured goto to label_1013b8d64");
        }
        memcpy(v31,v25,0x3c98);
        *((v31 as i64 + 0x3c98) as *mut u64) = v43;
        *((v31 as i64 + 0x3ca0) as *mut u8) = v5;
        *((v31 as i64 + 0x3ca1) as *mut u64) = v58._0_8_;
        *((v31 as i64 + 0x3ca9) as *mut u64) = v58._8_8_;
        *((v31 as i64 + 0x3cb1) as *mut u64) = v59;
        *((v31 as i64 + 0x3cb9) as *mut u64) = v60;
        *((v31 as i64 + 0x3cc1) as *mut u64) = v61;
        *((v31 as i64 + 0x3cc9) as *mut u64) = CONCAT17(v63,v62);
        *((v31 as i64 + 0x3cd0) as *mut u64) = CONCAT71(v64,v63);
        *((v31 as i64 + 0x3cd8) as *mut *mut u64) = v30;
        *((v31 as i64 + 0x3ce0) as *mut u64) = 0x109597708;
        *((v31 as i64 + 0x3ce8) as *mut u64) = 0;
        *((v31 as i64 + 0x3cf8) as *mut u64) = 0;
        *((v31 as i64 + 0x3d08) as *mut *mut u64) = v39;
        *((v31 as i64 + 0x3d10) as *mut *mut u64) = v40;
        *((v31 as i64 + 0x3d18) as *mut *mut u64) = v45;
        *((v31 as i64 + 0x3d20) as *mut u32) = v2;
        *((v31 as i64 + 0x3d24) as *mut u32) = v3;
        *((v31 as i64 + 0x3d28) as *mut i64) = v33;
        v38 = a2[4];
        *((v31 as i64 + 0x3d30) as *mut i64) = a2[3];
        *((v31 as i64 + 0x3d38) as *mut i64) = v38;
        memcpy((v31 as i64 + 0x3d40) as *mut (),&mut v12,0x1c808);
        *((v31 as i64 + 0x20548) as *mut u8) = 0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v30 != core::ptr::null_mut__ {
          *v30 = v31 as u64;
          v30[1] = 0x109593778;
          __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v27,v29 + 0x298,v30,0x109593798,0x109597558);
          v109 = CONCAT71(v66,v65);
          v110 = CONCAT71(v68,v67);
          v111 = CONCAT71(v70,v69);
          v108 = (v15 >> 0x20) as u32;
          v12 = v15 as i32;
          v7._1_8_ = v72;
          v7[0] = v71;
          v7._9_7_ = v73;
          v8._1_7_ = v75;
          v8[0] = v74;
          v8[8] = v76;
          v8._9_7_ = v77;
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1R_(&mut v21,a0 as i64 + 0x168,&mut v28,&mut v12);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEEB11_(&mut v21);
          /* kuna: unstructured goto to label_1013b87a4 */ panic!("kuna: unstructured goto to label_1013b87a4");
        }
      }
      else {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2878);
// label_1013b8d64:
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x20550);
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_The_entity_must_be_alive_if_we_have_a_entity_contextcapacity_overflowerror_outputdelta_runner::turn_,0x34,s_1095a4420);
    }
  }
  __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator11finish_turn(&mut v14,a0,&mut v15);
  v109 = CONCAT71(v89,v88);
  v111 = v109 + CONCAT71(v91,v90) * 0x40;
  v108 = ((v89 as [u8; 7]) >> 0x18) as u32;
  v12 = v109 as i32;
  v110 = v14;
  __RNvXs0_NtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque11spec_extendINtB7_8VecDequeNtNtCs9gzNNEMJy83_12delta_runner20subagent_coordinator21SubagentTurnAdmissionEINtB5_10SpecExtendB1k_INtNtNtBb_3vec9into_iter8IntoIterB1k_EE11spec_extendCsaMBZRxWanwt_11local_turns(&mut v16,&mut v12);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v17);
  v38 = *v18;
  *v18 = v38 + -1;
  if v38 + -1 == 0 {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v18);
  }
  v38 = *v19[0];
  *v19[0] = v38 + -1;
  LORelease();
  if v38 != 1 { // branch-flip
    v38 = *v20[0];
    *v20[0] = v38 + -1;
    LORelease();
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v19);
    v38 = *v20[0];
    *v20[0] = v38 + -1;
    LORelease();
  }
  if v38 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
  }
// label_1013b87a4:
  if v57 == 0 {
    /* kuna: unstructured goto to label_1013b8d08 */ panic!("kuna: unstructured goto to label_1013b8d08");
  }
  /* kuna: unstructured goto to label_1013b84f4 */ panic!("kuna: unstructured goto to label_1013b84f4");
// label_1013b8d08:
  v29 = *a2;
  v2 = *(&mut a2[1] as *mut u32);
  v3 = *((a2 as i64 + 0xc) as *mut u32);
  /* kuna: unstructured goto to label_1013b8d14 */ panic!("kuna: unstructured goto to label_1013b8d14");
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b8d98; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime21child_has_active_work
// Demangled: <local_turns::subagents::SubagentRuntime>::child_has_active_work
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime21child_has_active_work(mut a0: *mut (), mut a1: *mut u64) -> bool
{
  let mut v1: u64; // d0 | stack - 0x70
  let mut v2: u64; // x8 | x9
  let mut v3: u64; // x8 | x9
  let mut v4: u64; // q0 | stack - 0x68
  let mut v5: [u8; 16]; // q1 | stack - 0x60
  let mut v6: [u8; 16]; // q0 | stack - 0x50
  let mut v7: u64; // stack - 0x40 | x8
  
  v1 = *a1;
  v4 = a1[1];
  v5._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
  v6._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
  v7 = a1[6];
  if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(a0,&mut v1) & 1 != 0 {
    return 1;
  }
  v1 = *a1;
  v4 = a1[1];
  v5._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
  v6._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
  v7 = a1[6];
  if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator10is_running(a0,&mut v1) & 1 != 0 {
    return 1;
  }
  if *((a0 as i64 + 0x180) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x168,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 1;
    }
  }
  if *((a0 as i64 + 0x1a0) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x188,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 1;
    }
  }
  if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x1a8,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0 {
      return 1;
    }
  }
  if *((a0 as i64 + 0x1e0) as *mut i64) != 0 {
    v2 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v2 = *a1 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    v2 = *(&mut a1[1] as *mut u8) as u64 ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v2 = (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0) ^ 0x14;
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v2 = *((a1 as i64 + 0x11) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v2 = *((a1 as i64 + 9) as *mut u64) ^ (v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0);
      v3 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v3 ^= v2 * 0x517cc1b727220a95 >> 0x3b | v2 * 0x2f9836e4e44152a0;
    v2 = a1[6];
    return __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1V_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB3S_(a0 as i64 + 0x1c8,(v2 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0;
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b9118; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge
// Demangled: <local_turns::subagents::SubagentRuntime>::retry_completion_merge
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(mut a0: *mut (), mut a1: *mut (), mut a2: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x11cc8 | x10
  let mut v2: [u8; 3104]; // stack - 0x11c80
  let mut v3: [u8; 16]; // q0 | stack - 0xf3f8
  let mut v4: [u64; 6]; // d0 | stack - 0x11cc8 | stack - 0xf390
  let mut v5: [u8; 16]; // stack - 0x11c90
  let mut v6: i64; // tmp_ldxn | x21 | x8
  let mut v7: *mut (); // x0 | x22
  let mut v8: *mut u64; // x0
  let mut v9: u64; // x9
  let mut v10: i64; // q0 | x24
  let mut v11: i64; // d8
  let mut v12: u8; // stack - 0x11cc0 | w10
  let mut v13: [u8; 7]; // stack - 0x11cbf
  let mut v14: u8; // stack - 0x11cb8
  let mut v15: u64; // stack - 0x11cb7 | x10
  let mut v16: u32; // stack - 0x11caf
  let mut v17: i64; // stack - 0x11ca8 | x9
  let mut v18: u64; // stack - 0x11ca0 | x10
  let mut v19: u64; // stack - 0x11c98 | x10 | x8
  let mut v20: u64; // stack - 0x11060
  let mut v21: u64; // d0 | stack - 0x11cc8 | stack - 0xf438
  let mut v22: u64; // stack - 0x11c98 | stack - 0xf408 | x8
  let mut v23: [u8; 16]; // q2 | stack - 0xf3e8
  let mut v24: [u8; 16]; // q1 | stack - 0xf3d8
  let mut v25: u64; // d0 | stack - 0xf3c8
  let mut v26: u64; // q0 | stack - 0xf3c0
  let mut v27: u64; // d0 | stack - 0xf3b8
  let mut v28: u64; // q0 | stack - 0xf3b0
  let mut v29: u64; // d2 | stack - 0xf3a8
  let mut v30: u64; // q2 | stack - 0xf3a0
  let mut v31: u64; // stack - 0xf398 | x9
  let mut v32: u64; // stack - 0x11c98 | stack - 0xf360 | x8
  let mut v33: [u8; 16]; // q0 | stack - 0xd0 | stack - 0xf3f8
  let mut v34: [u8; 16]; // q2 | stack - 0xc0 | stack - 0xf3e8
  let mut v35: [u8; 16]; // q1 | stack - 0xb0 | stack - 0xf3d8
  let mut v36: u64; // d0 | stack - 0xa0 | stack - 0xf3c8
  let mut v37: u64; // q0 | stack - 0x98 | stack - 0xf3c0
  let mut v38: u64; // d0 | stack - 0x90 | stack - 0xf3b8
  let mut v39: u64; // q0 | stack - 0x88 | stack - 0xf3b0
  let mut v40: u64; // d2 | stack - 0x80 | stack - 0xf3a8
  let mut v41: u64; // q2 | stack - 0x78 | stack - 0xf3a0
  let mut v42: u64; // stack - 0x70 | stack - 0xf398 | x9
  
  v20 = 0;
  __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v1,a1);
  if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
    v9 = v18 ^ (((v17 * 0x517cc1b727220a95) as u64) >> 0x3b | v17 * 0x2f9836e4e44152a0);
    v9 = v1 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = v12 as u64 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if v12 != 1 { // branch-flip
      v9 = (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0) ^ 0x14;
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
      v15 = v16 as u64;
    }
    else {
      v9 = CONCAT17(v14,v13) ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    }
    v9 = v15 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    v9 = v19 ^ (v9 * 0x517cc1b727220a95 >> 0x3b | v9 * 0x2f9836e4e44152a0);
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x1a8,v9 * 0x517cc1b727220a95,&mut v1) != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1 as i64 + 0x1420); // tail-call
      return;
    }
  }
  memcpy(v2,a1,0x2848);
  v21 = v1;
  v22 = v19;
  v11 = a2[1];
  v10 = a2[2];
  if (v10 == -1 || (v6 = *((v10 + 8) as *mut i64), *((v10 + 8) as *mut i64) = v6 + 1, 0 <= v6)) {
    v6 = *a2;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v6,0x109597570);
    v36 = v25;
    v37 = v26;
    v38 = v27;
    v39 = v28;
    v40 = v29;
    v41 = v30;
    v33._0_16_ = v3._0_16_;
    v34._0_16_ = v23._0_16_;
    v42 = v31;
    v35._0_16_ = v24._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x11bd0,0x10) as *mut ();
    if v7 != core::ptr::null_mut__ { // branch-flip
      memcpy(v7,v2,0x2880);
      *((v7 as i64 + 0x2880) as *mut i64) = v11;
      *((v7 as i64 + 0x2888) as *mut i64) = v10;
      v10 = a2[4];
      *((v7 as i64 + 0x2890) as *mut i64) = a2[3];
      *((v7 as i64 + 0x2898) as *mut i64) = v10;
      memcpy((v7 as i64 + 0x28a0) as *mut (),v4,0xf328);
      *((v7 as i64 + 0x11bc8) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v8 != core::ptr::null_mut__ {
        *v8 = v7 as u64;
        v8[1] = 0x1095937b8;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v5,v6 + 0x298,v8,0x109593798,0x109597570);
        v4[0] = v1;
        v32 = v19;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v3,a0 as i64 + 0x1a8,v4,v5);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v3);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x11bd0);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x1013b945c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b945c; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22wake_attached_subagent
// Demangled: <local_turns::subagents::SubagentRuntime>::wake_attached_subagent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22wake_attached_subagent(mut a0: *mut u16, mut a1: *mut (), mut a2: *mut u64, mut a3: u64, mut a4: u64) // return-dupe x3
{
  let mut v1: i64; // stack - 0x28b8 | stack - 0x6590 | x27
  let mut v2: i64; // stack - 0x28b8 | x27 | x8
  let mut v3: [u8; 1312]; // stack - 0x6580
  let mut v4: [i64; 1289]; // stack - 0x28a8 | x9
  let mut v5: u64; // d0 | stack - 0x5140 | x14 | x9
  let mut v6: [i64; 1289]; // stack - 0x5100 | x8
  let mut v7: *mut i64; // stack - 0x5170 | x8
  let mut v8: [*mut i64; 2]; // stack - 0x5168 | x8
  let mut v9: [*mut i64; 3]; // stack - 0x5158 | x8
  let mut v10: u64; // x11 | x8
  let mut v11: u64; // q0 | stack - 0x512f | stack - 0x5138 | x10 | x11 | x13 | x8 | x9
  let mut v12: i64; // stack - 0x28b0 | x24 | x28 | x8
  let mut v13: i64; // stack - 0x28b8 | tmp_ldxn | x27 | x8 | x9
  let mut v14: [u8; 16]; // q1 | stack - 0x5130
  let mut v15: i64; // stack - 0x28b0 | stack - 0x6588 | x28
  let mut v16: u64; // stack - 0x6060
  let mut v17: u8; // stack - 0x5138 | w12 | w9
  let mut v18: [u8; 7]; // stack - 0x5137
  let mut v19: u8; // stack - 0x5130
  let mut v20: u64; // stack - 0x512f | x9
  let mut v21: u32; // stack - 0x5127
  let mut v22: [u8; 3]; // stack - 0x5123
  let mut v23: [u8; 16]; // q0 | stack - 0x5120 | x10 | x11 | x13 | x8
  let mut v24: u64; // stack - 0x5110 | x2 | x22
  let mut v25: i64; // stack - 0x28b0 | x0 | x28
  
  v16 = 0;
  v1 = 0;
  __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(&mut v2);
  v13 = v2;
  if v2 == 2 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v6);
    *(&mut a0[4] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_the_destination_root_is_not_registered_in_this_processthe_destination_attached_subagent_no_longer_existssubagent_settlement_failedRetrythe_attached_subagent_s_root_is_not_registered_in_this_processthe_attached_subagent_s_previous_settlement_is_still_being_persistedFailed_to_load_an_active_subagent_refusaltransportlanguage_model_,0x36,v6);
    *(a0 as *mut u8) = 1;
    return;
  }
  v12 = v25;
  memcpy(v3,v4,0x1440);
  v1 = v13;
  v15 = v12;
  v5 = *a2;
  v11 = a2[1];
  v14 = *(&mut a2[2] as *mut [u8; 16]);
  v18 = (v11 >> 8) as [u8; 7];
  v17 = v11 as u8;
  v22 = SUB163(v14,0xd);
  v21 = SUB164(v14,9);
  v20 = SUB168(v14,1);
  v19 = SUB161(v14,0);
  v23._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
  v24 = a3; // branch-flip
  if *((a1 as i64 + 0x1e0) as *mut i64) != 0 {
    v10 = v23._8_8_ ^ (((v23._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v23._0_8_ * 0x2f9836e4e44152a0);
    v10 = v5 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    v11 = v11 & 0xff ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    if v17 != 1 { // branch-flip
      v11 = (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0) ^ 0x14;
      v11 = CONCAT17(v19,v18) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v10 = v20 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v11 = v21 as u64;
    }
    else {
      v10 = CONCAT17(v19,v18) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v11 = v20;
    }
    v11 ^= v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0;
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1V_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB3S_(a1 as i64 + 0x1c8,(a3 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,&mut v5) == 0 {
      /* kuna: unstructured goto to label_1013b95b0 */ panic!("kuna: unstructured goto to label_1013b95b0");
    }
// label_1013b9648:
    *a0 = 0x1200;
  }
  else {
// label_1013b95b0:
    if *((a1 as i64 + 0x1c0) as *mut i64) != 0 {
      v11 = v23._8_8_ ^ (((v23._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v23._0_8_ * 0x2f9836e4e44152a0);
      v11 = v5 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v11 = v17 as u64 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v10 = v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0;
      v11 = v10 ^ 0x14;
      v11 = CONCAT17(v19,v18) ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v11 = v20 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      v10 = CONCAT17(v19,v18) ^ v10;
      v11 = v21 as u64 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0);
      if v17 & 1 != 0 {
        v11 = v20 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      }
      if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a1 as i64 + 0x1a8,(a3 ^ (v11 * 0x517cc1b727220a95 >> 0x3b | v11 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,&mut v5) != 0 {
        /* kuna: unstructured goto to label_1013b9648 */ panic!("kuna: unstructured goto to label_1013b9648");
      }
    }
    __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread17attached_subagent(v6,&mut v1,a3);
    if v6[0] != 2 { // branch-flip
      memcpy(&mut v2,v6,0x2848);
      *((a0 as i64 + 1) as *mut u8) = __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime25enqueue_attached_subagent(a1,&mut v2,a4);
      *(a0 as *mut u8) = 0;
    }
    else {
      __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ids(&mut v2,&mut v1);
      v13 = 0;
      loop {
        v12 = v13;
        if v4[0] * 8 - v12 == 0 {
          break;
        }
        v13 = v12 + 8;
        if !(*((v25 + v12) as *mut u64) != a3) {
          break;
        }
      }
      if v2 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v2 << 3,8);
      }
      if v4[0] * 8 - v12 != 0 {
        memcpy(&mut v2,&mut v1,0x1420);
        __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38start_automatic_attached_subagent_load(a1,&mut v2,a3,a4);
        *a0 = 0x400;
        v13 = *v7;
        *v7 = v13 + -1;
        if v13 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v7);
        }
        v13 = *v8[0];
        *v8[0] = v13 + -1;
        LORelease();
        if v13 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
        }
        v13 = *v9[0];
        *v9[0] = v13 + -1;
        LORelease();
        if v13 != 1 {
          return;
        }
        DataMemoryBarrier(2,1); // return-dupe
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
        return;
      }
      *(&mut a0[4] as *mut u64) = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsaMBZRxWanwt_11local_turns(_the_destination_attached_subagent_no_longer_existssubagent_settlement_failedRetrythe_attached_subagent_s_root_is_not_registered_in_this_processthe_attached_subagent_s_previous_settlement_is_still_being_persistedFailed_to_load_an_active_subagent_refusaltransportlanguage_model_,0x32);
      *(a0 as *mut u8) = 1;
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(&mut v1);
  v13 = *v7;
  *v7 = v13 + -1;
  if v13 + -1 != 0 { // branch-flip
    v13 = *v8[0];
    *v8[0] = v13 + -1;
    LORelease();
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v7);
    v13 = *v8[0];
    *v8[0] = v13 + -1;
    LORelease();
  }
  if v13 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
  }
  v13 = *v9[0];
  *v9[0] = v13 + -1;
  LORelease();
  if v13 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b9898; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime25enqueue_attached_subagent
// Demangled: <local_turns::subagents::SubagentRuntime>::enqueue_attached_subagent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime25enqueue_attached_subagent(mut a0: i64, mut a1: *mut (), mut a2: u64) -> u64
{
  let mut v1: u8; // tmp
  let mut v2: [u8; 16]; // q1 | q3 | ram 0x109593888 | stack - 0x2821 | stack - 0x2858 | stack - 0x2860 | x1:x0
  let mut v3: [u8; 16]; // q2 | stack - 0x2831 | stack - 0x2840
  let mut v4: [u8; 16]; // q0 | ram 0x109593880 | stack - 0x2821 | stack - 0x2829 | stack - 0x2830
  let mut v5: [u8; 16]; // stack - 0x28a8
  let mut v6: u8; // stack - 0x5148 | w14 | w28
  let mut v7: u64; // d0 | stack - 0x5140 | stack - 0x5160 | x22 | x23
  let mut v8: [u8; 16]; // q1 | stack - 0x5140 | stack - 0x5160
  let mut v9: i64; // d0 | stack - 0x2908 | stack - 0x5150 | w8 | x24 | x8
  let mut v10: i64; // d0 | stack - 0x2908
  let mut v11: i64; // d0 | stack - 0x28b0 | stack - 0x2908
  let mut v12: [u8; 5160]; // stack - 0x3d30
  let mut v13: u64; // q0 | q1 | stack - 0x28a8 | stack - 0x2900
  let mut v14: u32; // w0 | w8 | w9
  let mut v15: *mut [u8; 16]; // x0 | x22
  let mut v16: *mut u64; // x0 | x23
  let mut v17: *mut i64; // x0 | x24 | x8
  let mut v18: *mut u64; // x0 | x24
  let mut v19: i64; // stack - 0x5168 | x8
  let mut v20: *mut i64; // x8
  let mut v21: u32; // w0 | w8 | w9
  let mut v22: u64; // d0 | x10
  let mut v23: u64; // d0 | x11 | x12
  let mut v24: u64; // x0 | x22 | x9
  let mut v25: u64; // q0 | ram 0x109593880 | stack - 0x2829 | x22
  let mut v26: *mut [u8; 16]; // x0 | x22
  let mut v27: *mut u64; // x23
  let mut v28: [u8; 16]; // d0 | q0
  let mut v29: i64; // d0 | stack - 0x5150 | x0 | x11 | x24
  let mut v30: i64; // d0 | x1
  let mut v31: i64; // stack - 0x5150 | stack - 0x5178 | x24 | x9
  let mut v32: i64; // q0 | stack - 0x5158
  let mut v33: u64; // q0 | stack - 0x28b8 | stack - 0x2900 | stack - 0x5148 | w14 | w28 | w8
  let mut v34: [u8; 16]; // d0 | q1 | stack - 0x28f8 | stack - 0x5140 | stack - 0x5160 | x22 | x23
  let mut v35: [u8; 16]; // q0 | stack - 0x28e8 | stack - 0x5130
  let mut v36: i64; // stack - 0x28d8 | stack - 0x5120 | x8
  let mut v37: *mut i64; // stack - 0x5118 | x27
  let mut v38: u64; // stack - 0x5110 | stack - 0x5170 | x13 | x8
  let mut v39: u64; // stack - 0x5060
  let mut v40: u64; // q0 | stack - 0x2900
  let mut v41: [u8; 16]; // q1 | stack - 0x28f8
  let mut v42: [u8; 16]; // q0 | stack - 0x28e8
  let mut v43: i64; // stack - 0x28d8 | x8
  let mut v44: [u8; 16]; // d0 | q0 | stack - 0x28d0 | stack - 0x5130
  let mut v45: i64; // stack - 0x28c0 | stack - 0x5120 | x8 | x9
  let mut v46: u32; // stack - 0x28b8 | stack - 0x5147 | w8 | w9
  let mut v47: u8; // stack - 0x28b5
  let mut v48: [u8; 3]; // stack - 0x28b4
  let mut v49: [u8; 16]; // d0 | q0 | q1 | q3 | stack - 0x28a0 | stack - 0x28f8
  let mut v50: [u8; 16]; // d0 | d3 | q0 | q3 | stack - 0x2890 | stack - 0x28e8
  let mut v51: i64; // d1 | d2 | d3 | stack - 0x2880 | stack - 0x28d8 | x8
  let mut v52: i64; // q1 | q2 | q3 | stack - 0x2878
  let mut v53: i64; // d0 | d2 | stack - 0x2870
  let mut v54: i64; // q0 | q2 | stack - 0x2868
  let mut v55: u64; // d1 | d3 | stack - 0x2860
  let mut v56: u64; // q1 | q3 | stack - 0x2858
  let mut v57: u64; // d0 | stack - 0x2850 | x8
  let mut v58: u64; // q0 | stack - 0x2848
  let mut v59: [u8; 15]; // stack - 0x2840
  let mut v60: u8; // stack - 0x2831
  let mut v61: [u8; 7]; // stack - 0x2830
  let mut v62: u64; // q0 | ram 0x109593880 | stack - 0x2829
  let mut v63: u8; // stack - 0x2821
  let mut v64: [u8; 15]; // stack - 0x2820
  
  v39 = 0;
  __RNvMsl_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread24pending_completion_merge(&mut v9,a1);
  if v9 as u8 != 0x1 { // branch-flip
    __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v10,a1);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16pending_comments(&mut v9,a1 as i64 + 0x1420);
    v7 = v34._0_8_;
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,v9 << 4,1);
    }
    if v7 != 0 { // branch-flip
      v24 = 10;
    }
    else if __RNvNtCsaMBZRxWanwt_11local_turns9subagents24owns_runnable_activation(a1 as i64 + 0x1420) & 1 != 0 { // branch-flip
      v11 = v10;
      v13 = v40;
      v49._0_16_ = v41._0_16_;
      v50._0_16_ = v42._0_16_;
      v51 = v43;
      v26 = &mut v9 as *mut [u8; 16];
      __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents17ScheduledSubagentINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB23_(&mut v9,a0 + 0x148,&mut v11);
      v8 = v34._0_16_;
      v29 = v9;
      v6 = v33 as u8;
      v7 = v34._0_8_;
      if v33 as u8 != 0x2 { // branch-flip
        v48 = (v33 >> 0x28) as [u8; 3];
        v44._0_16_ = v35._0_16_;
        v45 = v36;
        v46 = v33._1_4_;
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,a1);
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,a1 as i64 + 0x1420);
        v19 = *((a1 as i64 + 0x2840) as *mut i64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
        if v15 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1013b9df0:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
          v15 = v26;
          v16 = v27;
          /* kuna: unstructured goto to label_1013b9dfc */ panic!("kuna: unstructured goto to label_1013b9dfc");
        }
        __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v13);
        v11 = 0;
        v2._8_8_ = v56;
        v2._0_8_ = v55;
        *(v15[4] as *mut i64) = v51;
        *((v15[4] as i64 + 8) as *mut i64) = v52;
        *(v15[5] as *mut i64) = v53;
        *((v15[5] as i64 + 8) as *mut i64) = v54;
        v15[6] = v2._0_16_;
        v5._8_8_ = 0;
        v5._0_8_ = v13;
        v15[2] = v49._0_16_;
        *(v15[3] as *mut u64) = v50._0_8_;
        *((v15[3] as i64 + 8) as *mut u64) = v50._8_8_;
        v28._8_8_ = 1;
        v28._0_8_ = 1;
        *v15 = v28._0_16_;
        v15[1] = v5._0_16_ << 0x40;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
        v26 = v15;
        if v16 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1013b9df0 */ panic!("kuna: unstructured goto to label_1013b9df0");
        }
        v17 = (*dat_1099fcff8)() as *mut i64;
        v31 = v29;
        if *(&mut v17[2] as *mut u8) != 0x1 {
          /* kuna: unstructured goto to label_1013b9e08 */ panic!("kuna: unstructured goto to label_1013b9e08");
        }
        v29 = *v17;
        v30 = v17[1];
        loop {
          v2._0_16_ = dat_109593888;
          v25 = dat_109593880;
          v61 = ((dat_109593878 as u64) >> 8) as [u8; 7];
          v60 = dat_109593878 as u8;
          v62 = dat_109593880;
          *v16 = 1;
          v16[1] = 1;
          v3[0xf] = v60;
          v3._0_15_ = v59._0_15_;
          *((v16 as i64 + 0x79) as *mut u64) = v57;
          *((v16 as i64 + 0x81) as *mut u64) = v58;
          *((v16 as i64 + 0x39) as *mut u64) = v50._0_8_;
          *((v16 as i64 + 0x41) as *mut u64) = v50._8_8_;
          *((v16 as i64 + 0x49) as *mut i64) = v51;
          *((v16 as i64 + 0x51) as *mut i64) = v52;
          *((v16 as i64 + 0x59) as *mut i64) = v53;
          *((v16 as i64 + 0x61) as *mut i64) = v54;
          *((v16 as i64 + 0x69) as *mut u64) = v55;
          *((v16 as i64 + 0x71) as *mut u64) = v56;
          *((v16 as i64 + 0x19) as *mut i64) = v11;
          *((v16 as i64 + 0x21) as *mut u64) = v13;
          *((v16 as i64 + 0x29) as *mut [u8; 16]) = v49._0_16_;
          *v17 = v29 + 1;
          v64._0_15_ = SUB1615(v2._0_16_,1);
          v63 = SUB161(v2._0_16_,0);
          v16[2] = 0;
          *(&mut v16[3] as *mut u8) = 0xff;
          *(&mut v16[0x15] as *mut [u8; 16]) = v2._0_16_;
          *((v16 as i64 + 0x89) as *mut [u8; 16]) = v3._0_16_;
          v4._7_8_ = v25;
          v4._0_7_ = v61;
          v4[0xf] = v63;
          *((v16 as i64 + 0x99) as *mut [u8; 16]) = v4._0_16_;
          v16[0x17] = v29;
          v16[0x18] = v30;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
          if v18 != core::ptr::null_mut__ {
            break;
          }
// label_1013b9dfc:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
          v17 = v20;
// label_1013b9e08:
          v2._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
          v30 = SUB168(v2._0_16_,8);
          v29 = SUB168(v2._0_16_,0);
          v17[1] = v30;
          *(&mut v17[2] as *mut u8) = 1;
        }
        __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v13);
        v11 = 0;
        v18[8] = v51;
        v18[9] = v52;
        v18[10] = v53;
        v18[0xb] = v54;
        v18[0xc] = v55;
        v18[0xd] = v56;
        v18[4] = v49._0_8_;
        v18[5] = v49._8_8_;
        v18[6] = v50._0_8_;
        v18[7] = v50._8_8_;
        v18[0xe] = v57;
        *v18 = 1;
        v18[1] = 1;
        v18[2] = 0;
        v18[3] = v13;
        memcpy(&mut v11,&mut v9,0x2840);
        v17 = *v37 as *mut i64;
        v24 = v37[1];
        v22 = v24 & v38;
        v29 = *((v17 as i64 + v22) as *mut i64);
        v23 = CONCAT17(-(v29 < 0),CONCAT16(-((((v29 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v29 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v29 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v29 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v29 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v29 as u64) >> 8) as u8) < b'\0'),-((v29 as u8) < b'\0'))))))));
        if v23 == 0 {
          v29 = 8;
          loop {
            v22 = v22 + v29 & v24;
            v30 = *((v17 as i64 + v22) as *mut i64);
            v23 = CONCAT17(-(v30 < 0),CONCAT16(-((((v30 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v30 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v30 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v30 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v30 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v30 as u64) >> 8) as u8) < b'\0'),-((v30 as u8) < b'\0'))))))));
            v29 += 8;
            if !(v23 == 0) {
              break;
            }
          }
        }
        v23 = (v23 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v23 & 0x5555555555555555) << 1;
        v23 = (v23 & 0xcccccccccccccccc) >> 2 | (v23 & 0x3333333333333333) << 2;
        v23 = (v23 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v23 & 0xf0f0f0f0f0f0f0f) << 4;
        v23 = (v23 & 0xff00ff00ff00ff00) >> 8 | (v23 & 0xff00ff00ff00ff) << 8;
        v23 = (v23 & 0xffff0000ffff0000) >> 0x10 | (v23 & 0xffff0000ffff) << 0x10;
        v22 = v22 + ((LZCOUNT(v23 >> 0x20 | v23 << 0x20) as u64) >> 3) & v24;
        v23 = *((v17 as i64 + v22) as *mut u8) as u64;
        if b'\0' <= *((v17 as i64 + v22) as *mut u8) {
          v29 = *v17;
          v22 = CONCAT17(-(v29 < 0),CONCAT16(-((((v29 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v29 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v29 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v29 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v29 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v29 as u64) >> 8) as u8) < b'\0'),-((v29 as u8) < b'\0'))))))));
          v22 = (v22 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v22 & 0x5555555555555555) << 1;
          v22 = (v22 & 0xcccccccccccccccc) >> 2 | (v22 & 0x3333333333333333) << 2;
          v22 = (v22 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v22 & 0xf0f0f0f0f0f0f0f) << 4;
          v22 = (v22 & 0xff00ff00ff00ff00) >> 8 | (v22 & 0xff00ff00ff00ff) << 8;
          v22 = (v22 & 0xffff0000ffff0000) >> 0x10 | (v22 & 0xffff0000ffff) << 0x10;
          v22 = (LZCOUNT(v22 >> 0x20 | v22 << 0x20) as u64) >> 3;
          v23 = *((v17 as i64 + v22) as *mut u8) as u64;
        }
        v1 = (v38 >> 0x38) as u8;
        *((v17 as i64 + v22) as *mut u8) = v1 >> 1;
        *((v17 as i64 + (v22 - 8 & v24) + 8) as *mut u8) = v1 >> 1;
        v37[2] = v37[2] - (v23 & 1);
        v17[v22 * -0x515 + -0x515] = v31;
        *(&mut v17[v22 * -0x515 + -0x514] as *mut u8) = v6;
        *((v17 as i64 + v22 * -0x28a8 + -0x289f) as *mut u32) = v46;
        *((v17 as i64 + v22 * -0x28a8 + -0x289c) as *mut u32) = CONCAT31(v48,v47);
        v32 = SUB168(v8,8);
        v17[v22 * -0x515 + -0x513] = v7;
        v17[v22 * -0x515 + -0x512] = v32;
        v17[v22 * -0x515 + -0x511] = v44._0_8_;
        v17[v22 * -0x515 + -0x510] = v44._8_8_;
        v17[v22 * -0x515 + -0x50f] = v45;
        memcpy(&mut v17[v22 * -0x515 + -0x50e],&mut v11,0x2840);
        v17[v22 * -0x515 + -6] = v19;
        *(&mut v17[v22 * -0x515 + -5] as *mut u8) = 0xff;
        v17[v22 * -0x515 + -3] = v15 as i64;
        v17[v22 * -0x515 + -2] = v16 as i64;
        v17[v22 * -0x515 + -1] = v18 as i64;
        v37[3] = v37[3] + 1;
      }
      else {
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v9,a1);
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,a1 as i64 + 0x1420);
        v25 = *((a1 as i64 + 0x2840) as *mut u64);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v7 + -0x2870);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v7 + -0x1450);
        memcpy((v7 + -0x2870) as *mut (),&mut v9,0x2840);
        *((v7 + -0x30) as *mut u64) = v25;
      }
      v24 = __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14scheduled_wake(a0,&mut v10);
      if (v24 as u32 | 2) & 0xff != 3 {
        v9 = v10;
        v33 = v40;
        v34._0_16_ = v41._0_16_;
        v35._0_16_ = v42._0_16_;
        v36 = v43;
        __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator12enqueue_turn(&mut v11,a0,&mut v9);
        __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime20start_admitted_turns(a0,&mut v11,a2);
        v14 = __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14scheduled_wake(a0,&mut v10) & 0xff;
        v21 = 0;
        if v14 != 1 {
          v21 = 0xd;
        }
        if v14 != 3 {
          v14 = v21;
        }
        v24 = v14 as u64;
      }
    }
    else {
      v14 = __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14scheduled_wake(a0,&mut v10);
      if (v14 ^ 0xffffffff) & 0xff == 0 {
        v14 = __RNvNtCs9gzNNEMJy83_12delta_runner14agent_messages24agent_input_wake_blocker(a1 as i64 + 0x1420);
      }
      v21 = 0xd;
      if (v14 ^ 0xffffffff) & 0xff != 0 {
        v21 = v14;
      }
      v24 = v21 as u64;
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1 as i64 + 0x1420);
  }
  else {
    memcpy(&mut v9,a1,0x2848);
    __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(a0,&mut v9,a2);
    v24 = 0x13;
  }
  return v24;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013b9e6c; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime26recover_attached_subagents
// Demangled: <local_turns::subagents::SubagentRuntime>::recover_attached_subagents
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime26recover_attached_subagents(mut a0: i64, mut a1: *mut u64, mut a2: u64, mut a3: u64)
{
  let mut v1: u64; // stack - 0x2908 | stack - 0x51c0 | x0 | x2 | x25 | x26 | x8
  let mut v2: u64; // x12
  let mut v3: u64; // tmp
  let mut v4: *mut i64; // x25
  let mut v5: *mut i64; // stack - 0x51c8 | x0 | x8 | x9
  let mut v6: [u8; 16]; // q0 | q1 | ram 0x109593888 | stack - 0x51c0
  let mut v7: u64; // stack - 0x2910 | stack - 0x5178 | x23 | x27
  let mut v8: u64; // stack - 0x2900 | x1
  let mut v9: [u8; 16]; // q0 | q1 | ram 0x109593878 | stack - 0x2910 | stack - 0x51b0 | x0 | x23 | x25 | x26
  let mut v10: [u8; 16]; // q0 | q1 | ram 0x109593878 | stack - 0x2910 | stack - 0x5180 | stack - 0x51b0 | x27 | x28
  let mut v11: [u8; 16]; // q0 | q1 | ram 0x109593878 | stack - 0x2910 | stack - 0x51a0 | stack - 0x51b0 | x10 | x9
  let mut v12: [i64; 31]; // stack - 0x5158 | x8
  let mut v13: [u8; 32]; // stack - 0x80
  let mut v14: u64; // d0 | stack - 0xc0
  let mut v15: [u8; 10288]; // stack - 0x28f0
  let mut v16: *mut i64; // stack - 0x51c8 | x0 | x8 | x9
  let mut v17: i64; // x8
  let mut v18: u64; // x11
  let mut v19: u8; // b0 | d0 | h0 | s0 | w12
  let mut v20: u64; // x23
  let mut v21: *mut i64; // x25
  let mut v22: *mut u64; // x26
  let mut v23: *mut u64; // x26
  let mut v24: *mut i64; // x28
  let mut v25: i64; // d0 | stack - 0x5168 | x1 | x24
  let mut v26: i64; // d0 | stack - 0x90 | x26
  let mut v27: [u8; 16]; // d1 | q0 | q1 | ram 0x109593878 | stack - 0x51b0
  let mut v28: [u8; 16]; // q0 | q1 | ram 0x109593888 | stack - 0x2900 | stack - 0x5190 | stack - 0x51c0 | x8
  let mut v29: [u8; 16]; // q0 | q1 | ram 0x109593888 | stack - 0x2900 | stack - 0x5170 | stack - 0x51c0 | x24
  let mut v30: u64; // stack - 0x5060
  let mut v31: [u8; 16]; // q0 | q1 | ram 0x109593888 | stack - 0x2900 | stack - 0x51c0 | x1
  let mut v32: u64; // q0 | stack - 0xb8
  let mut v33: [u8; 16]; // q1 | stack - 0xb0
  let mut v34: [u8; 16]; // q0 | stack - 0xa0
  let mut v35: i64; // stack - 0x90 | x26
  
  v30 = 0;
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread36attached_subagent_ids_requiring_load(v9,a2);
  v6 = dat_109593888;
  v27._0_16_ = dat_109593878;
  v1 = v9._8_8_;
  v7 = v9._0_8_;
  v8 = v31._0_8_;
  v9._0_16_ = dat_109593878;
  v31._0_16_ = dat_109593888;
  if v8 != 0 {
    v25 = v8 << 3;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v9,v8,v15,1);
    v23 = v1 as *mut u64;
    loop {
      v22 = &mut v23[1];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v9,*v23);
      v25 -= 8;
      v23 = v22;
      if !(v25 != 0) {
        break;
      }
    }
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v7 << 3,8);
  }
  v11._0_16_ = v9._0_16_;
  v28._0_16_ = v31._0_16_;
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ids(v9,a2);
  v1 = v9._8_8_;
  v7 = v9._0_8_;
  v8 = v31._0_8_;
  v9._0_16_ = v27._0_16_;
  v31._0_16_ = v6;
  if v8 != 0 {
    v25 = v8 << 3;
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_uINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0EBU_(v9,v8,v15,1);
    v23 = v1 as *mut u64;
    loop {
      v22 = &mut v23[1];
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v9,*v23);
      v25 -= 8;
      v23 = v22;
      if !(v25 != 0) {
        break;
      }
    }
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1,v7 << 3,8);
  }
  v10._0_16_ = v9._0_16_;
  v29._0_16_ = v31._0_16_;
  v9._8_8_ = v10 as u64;
  v9._0_8_ = a1 as u64;
  v31._0_8_ = v11 as u64;
  __RINvMs0_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6retainNCNvMs1_B1Q_NtB1Q_15SubagentRuntime26recover_attached_subagents0EB1S_(a0 + 0x188,v9);
  v7 = v10._8_8_;
  v16 = (v10._0_8_ + (0xffffffffffffffff - v10._8_8_) * 8) as *mut i64;
  v5 = v16;
  if v10._8_8_ != 0 {
    v5 = (v10._8_8_ * 9 + 0x11) as *mut i64;
  }
  v1 = 0;
  if v10._8_8_ != 0 {
    v1 = 8;
  }
  if v29._8_8_ != 0 {
    v25 = *(v10._0_8_ as *mut i64);
    v4 = (v10._0_8_ + 8) as *mut i64;
    v20 = CONCAT17(-(0 <= v25),CONCAT16(-(b'\0' <= (((v25 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v25 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v25 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v25 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v25 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v25 as u64) >> 8) as u8)),-(b'\0' <= (v25 as u8))))))))) & 0x8080808080808080;
    v24 = v10._0_8_ as *mut i64;
    v25 = v29._8_8_;
    loop {
      while v20 == 0 {
        v21 = &mut v4[1];
        v26 = *v4;
        v24 = &mut v24[-8];
        v20 = CONCAT17(-(0 <= v26),CONCAT16(-(b'\0' <= (((v26 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v26 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v26 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v26 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v26 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v26 as u64) >> 8) as u8)),-(b'\0' <= (v26 as u8))))))))) & 0x8080808080808080;
        v4 = v21;
      }
      v2 = (v20 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v20 >> 7 & 0xff00ff00ff00ff) << 8;
      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
      v26 = *((v24 as i64 + (0xfffffffffffffff8 - (LZCOUNT(v2 >> 0x20 | v2 << 0x20) & 0x78))) as *mut i64);
      __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread17attached_subagent(v12,a2,v26);
      if v12[0] != 2 { // branch-flip
        memcpy(v9,v12,0x2848);
        v14 = *a1;
        v32 = a1[1];
        v33._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
        v34._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
        v35 = v26;
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EB1S_(v13,a0 + 0x188,&mut v14);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEEB11_(v13);
        __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime32recover_loaded_attached_subagent(a0,v9,a3);
      }
      else if v28._8_8_ != 0 {
        v17 = 0;
        v19 = (((v26 * 0x517cc1b727220a95) as u64) >> 0x39) as u8;
        v18 = v26 * 0x517cc1b727220a95 & v11._8_8_;
        v27._0_8_ = *((v11._0_8_ + v18) as *mut u64);
        v27._8_8_ = 0;
        v2 = CONCAT17(-((v27._0_8_ >> 0x38) as u8 == v19),CONCAT16(-((v27._0_8_ >> 0x30) as u8 == v19),CONCAT15(-((v27._0_8_ >> 0x28) as u8 == v19),CONCAT14(-((v27._0_8_ >> 0x20) as u8 == v19),CONCAT13(-((v27._0_8_ >> 0x18) as u8 == v19),CONCAT12(-((v27._0_8_ >> 0x10) as u8 == v19),CONCAT11(-((v27._0_8_ >> 8) as u8 == v19),-(v27._0_8_ as u8 == v19)))))))) & 0x8080808080808080;
// label_1013ba0c4:
        if v2 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v27._0_16_,7) == 0xff),CONCAT16(-(SUB161(v27._0_16_,6) == 0xff),CONCAT15(-(SUB161(v27._0_16_,5) == 0xff),CONCAT14(-(SUB161(v27._0_16_,4) == 0xff),CONCAT13(-(SUB161(v27._0_16_,3) == 0xff),CONCAT12(-(SUB161(v27._0_16_,2) == 0xff),CONCAT11(-(SUB161(v27._0_16_,1) == 0xff),-(SUB161(v27._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
            v17 += 8;
            v18 = v18 + v17 & v11._8_8_;
            v27._0_8_ = *((v11._0_8_ + v18) as *mut u64);
            v27._8_8_ = 0;
            v2 = CONCAT17(-((v27._0_8_ >> 0x38) as u8 == v19),CONCAT16(-((v27._0_8_ >> 0x30) as u8 == v19),CONCAT15(-((v27._0_8_ >> 0x28) as u8 == v19),CONCAT14(-((v27._0_8_ >> 0x20) as u8 == v19),CONCAT13(-((v27._0_8_ >> 0x18) as u8 == v19),CONCAT12(-((v27._0_8_ >> 0x10) as u8 == v19),CONCAT11(-((v27._0_8_ >> 8) as u8 == v19),-(v27._0_8_ as u8 == v19)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1013ba0c4 */ panic!("kuna: unstructured goto to label_1013ba0c4");
          }
          /* kuna: unstructured goto to label_1013ba028 */ panic!("kuna: unstructured goto to label_1013ba028");
        }
        v3 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
        v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
        if v26 != *((v11._0_8_ + (v18 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v11._8_8_) * -8 + -8) as *mut i64) {
          v2 = v2 - 1 & v2;
          /* kuna: unstructured goto to label_1013ba0c4 */ panic!("kuna: unstructured goto to label_1013ba0c4");
        }
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v9,a2);
        __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38start_automatic_attached_subagent_load(a0,v9,v26,a3);
      }
// label_1013ba028:
      v20 = v20 - 1 & v20;
      v25 -= 1;
      if !(v25 != 0) {
        break;
      }
    }
  }
  if (v7 != 0 && (v5 != core::ptr::null_mut__)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v5,v1);
  }
  if (v11._8_8_ != 0 && (v25 = v11._8_8_ * 9 + 0x11, v25 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11._0_8_ + v11._8_8_ * -8 + -8,v25,8);
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013ba23c; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime28retry_settlement_persistence
// Demangled: <local_turns::subagents::SubagentRuntime>::retry_settlement_persistence
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime28retry_settlement_persistence(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64, mut a3: *mut i64)
{
  let mut v1: u64; // x4 | x6
  let mut v2: u8; // w14
  let mut v3: u64; // tmp
  let mut v4: *mut i64; // stack - 0x2978 | x2 | x21
  let mut v5: [u8; 2272]; // stack - 0x2950
  let mut v6: [u8; 1216]; // stack - 0x1530
  let mut v7: u64; // d0 | stack - 0xd8
  let mut v8: [u8; 16]; // stack - 0x2970
  let mut v9: [u8; 16]; // stack - 0x2960
  let mut v10: u64; // d0 | stack - 0x110
  let mut v11: bool; // tmpzr | w8 | zr
  let mut v12: i64; // tmp_ldxn | x23 | x8
  let mut v13: *mut (); // x0 | x24
  let mut v14: *mut u64; // x0
  let mut v15: u64; // q0 | x10 | x8 | x9
  let mut v16: i64; // q0 | x11 | x25 | x8
  let mut v17: u64; // d1 | x8 | x9
  let mut v18: u64; // x9
  let mut v19: u64; // q1 | x10 | x3 | x5 | x9
  let mut v20: u8; // b0 | d0 | h0 | s0 | w12
  let mut v21: i64; // d8 | x14
  let mut v22: u64; // x26
  let mut v23: [u8; 16]; // d2 | q2
  let mut v24: [u8; 16]; // d2 | q2
  let mut v25: u64; // stack - 0x2070
  let mut v26: u64; // stack - 0x1070
  let mut v27: u64; // q0 | stack - 0x108
  let mut v28: [u8; 16]; // q1 | stack - 0x100
  let mut v29: [u8; 16]; // q0 | stack - 0xf0
  let mut v30: u64; // stack - 0xe0 | x8
  let mut v31: u64; // q0 | stack - 0xd0
  let mut v32: u64; // d1 | stack - 0xc8
  let mut v33: u64; // q1 | stack - 0xc0
  let mut v34: [u8; 16]; // q0 | stack - 0xb8
  let mut v35: [u8; 16]; // q1 | stack - 0xa8
  let mut v36: [u8; 16]; // q2 | stack - 0x98
  let mut v37: [u8; 16]; // q3 | stack - 0x88
  let mut v38: u64; // stack - 0x78 | x9
  
  v26 = 0;
  v25 = 0;
  v11 = 0;
  v4 = a2;
  if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
    v15 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
    v15 = *a1 ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
    v15 = *(&mut a1[1] as *mut u8) as u64 ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
    if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
      v15 = (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0) ^ 0x14;
      v15 = *((a1 as i64 + 9) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
      v15 = *((a1 as i64 + 0x11) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
      v17 = *((a1 as i64 + 0x19) as *mut u32) as u64;
    }
    else {
      v15 = *((a1 as i64 + 9) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
      v17 = *((a1 as i64 + 0x11) as *mut u64);
    }
    v17 ^= v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0;
    v15 = a1[6];
    v11 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 as i64 + 0x1a8,(v15 ^ (v17 * 0x517cc1b727220a95 >> 0x3b | v17 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1) != 0;
  }
  if (v11 || (*((a0 as i64 + 0x160) as *mut i64) == 0)) {
// label_1013ba5a0:
    if (a2 != core::ptr::null_mut__ && (v16 = *a2, *a2 = v16 + -1, v16 + -1 == 0)) {
      __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsjRfj4QlNGuc_5tools12ToolRegistryE9drop_slowCs9gzNNEMJy83_12delta_runner(&mut v4);
    }
    return;
  }
  v15 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
  v17 = *a1;
  v15 = v17 ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
  v2 = *(&mut a1[1] as *mut u8);
  v15 = v2 as u64 ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
  if v2 != 1 { // branch-flip
    v15 = (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0) ^ 0x14;
    v15 = *((a1 as i64 + 9) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
    v15 = *((a1 as i64 + 0x11) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
    v19 = *((a1 as i64 + 0x19) as *mut u32) as u64;
  }
  else {
    v15 = *((a1 as i64 + 9) as *mut u64) ^ (v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0);
    v19 = *((a1 as i64 + 0x11) as *mut u64);
  }
  v19 ^= v15 * 0x517cc1b727220a95 >> 0x3b | v15 * 0x2f9836e4e44152a0;
  v18 = a1[6];
  v19 = (v18 ^ (v19 * 0x517cc1b727220a95 >> 0x3b | v19 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v16 = *((a0 as i64 + 0x148) as *mut i64);
  v15 = *((a0 as i64 + 0x150) as *mut u64);
  v20 = (v19 >> 0x39) as u8;
  if v2 & 1 != 0 { // branch-flip
    v21 = 0;
    v19 &= v15;
    v23._0_8_ = *((v16 + v19) as *mut u64);
    v23._8_8_ = 0;
    v1 = CONCAT17(-((v23._0_8_ >> 0x38) as u8 == v20),CONCAT16(-((v23._0_8_ >> 0x30) as u8 == v20),CONCAT15(-((v23._0_8_ >> 0x28) as u8 == v20),CONCAT14(-((v23._0_8_ >> 0x20) as u8 == v20),CONCAT13(-((v23._0_8_ >> 0x18) as u8 == v20),CONCAT12(-((v23._0_8_ >> 0x10) as u8 == v20),CONCAT11(-((v23._0_8_ >> 8) as u8 == v20),-(v23._0_8_ as u8 == v20)))))))) & 0x8080808080808080;
// label_1013ba410:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v23._0_16_,7) == 0xff),CONCAT16(-(SUB161(v23._0_16_,6) == 0xff),CONCAT15(-(SUB161(v23._0_16_,5) == 0xff),CONCAT14(-(SUB161(v23._0_16_,4) == 0xff),CONCAT13(-(SUB161(v23._0_16_,3) == 0xff),CONCAT12(-(SUB161(v23._0_16_,2) == 0xff),CONCAT11(-(SUB161(v23._0_16_,1) == 0xff),-(SUB161(v23._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_1013ba5a0 */ panic!("kuna: unstructured goto to label_1013ba5a0");
      }
      v21 += 8;
      v19 = v19 + v21 & v15;
      v23._0_8_ = *((v16 + v19) as *mut u64);
      v23._8_8_ = 0;
      v1 = CONCAT17(-((v23._0_8_ >> 0x38) as u8 == v20),CONCAT16(-((v23._0_8_ >> 0x30) as u8 == v20),CONCAT15(-((v23._0_8_ >> 0x28) as u8 == v20),CONCAT14(-((v23._0_8_ >> 0x20) as u8 == v20),CONCAT13(-((v23._0_8_ >> 0x18) as u8 == v20),CONCAT12(-((v23._0_8_ >> 0x10) as u8 == v20),CONCAT11(-((v23._0_8_ >> 8) as u8 == v20),-(v23._0_8_ as u8 == v20)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1013ba410 */ panic!("kuna: unstructured goto to label_1013ba410");
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v16 + (v19 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v15) * -0x28a8;
    if ((a1[5] != *((v12 + -0x2880) as *mut u64) || a1[4] != *((v12 + -0x2888) as *mut u64) || (v17 != *((v12 + -0x28a8) as *mut u64))) || ((*((v12 + -0x28a0) as *mut u8) == b'\0' || ((*((a1 as i64 + 0x11) as *mut i64) != *((v12 + -0x2897) as *mut i64) || *((a1 as i64 + 9) as *mut i64) != *((v12 + -0x289f) as *mut i64) || (v18 != *((v12 + -0x2878) as *mut u64))))))) {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_1013ba410 */ panic!("kuna: unstructured goto to label_1013ba410");
    }
  }
  else {
    v21 = 0;
    v19 &= v15;
    v24._0_8_ = *((v16 + v19) as *mut u64);
    v24._8_8_ = 0;
    v1 = CONCAT17(-((v24._0_8_ >> 0x38) as u8 == v20),CONCAT16(-((v24._0_8_ >> 0x30) as u8 == v20),CONCAT15(-((v24._0_8_ >> 0x28) as u8 == v20),CONCAT14(-((v24._0_8_ >> 0x20) as u8 == v20),CONCAT13(-((v24._0_8_ >> 0x18) as u8 == v20),CONCAT12(-((v24._0_8_ >> 0x10) as u8 == v20),CONCAT11(-((v24._0_8_ >> 8) as u8 == v20),-(v24._0_8_ as u8 == v20)))))))) & 0x8080808080808080;
// label_1013ba4e8:
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v24._0_16_,7) == 0xff),CONCAT16(-(SUB161(v24._0_16_,6) == 0xff),CONCAT15(-(SUB161(v24._0_16_,5) == 0xff),CONCAT14(-(SUB161(v24._0_16_,4) == 0xff),CONCAT13(-(SUB161(v24._0_16_,3) == 0xff),CONCAT12(-(SUB161(v24._0_16_,2) == 0xff),CONCAT11(-(SUB161(v24._0_16_,1) == 0xff),-(SUB161(v24._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_1013ba5a0 */ panic!("kuna: unstructured goto to label_1013ba5a0");
      }
      v21 += 8;
      v19 = v19 + v21 & v15;
      v24._0_8_ = *((v16 + v19) as *mut u64);
      v24._8_8_ = 0;
      v1 = CONCAT17(-((v24._0_8_ >> 0x38) as u8 == v20),CONCAT16(-((v24._0_8_ >> 0x30) as u8 == v20),CONCAT15(-((v24._0_8_ >> 0x28) as u8 == v20),CONCAT14(-((v24._0_8_ >> 0x20) as u8 == v20),CONCAT13(-((v24._0_8_ >> 0x18) as u8 == v20),CONCAT12(-((v24._0_8_ >> 0x10) as u8 == v20),CONCAT11(-((v24._0_8_ >> 8) as u8 == v20),-(v24._0_8_ as u8 == v20)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1013ba4e8 */ panic!("kuna: unstructured goto to label_1013ba4e8");
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v16 + (v19 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v15) * -0x28a8;
    if (((a1[5] != *((v12 + -0x2880) as *mut u64) || a1[4] != *((v12 + -0x2888) as *mut u64) || (v17 != *((v12 + -0x28a8) as *mut u64))) || (*((v12 + -0x28a0) as *mut u8) & 1 != 0)) || (((*((a1 as i64 + 9) as *mut i64) != *((v12 + -0x289f) as *mut i64) || *((a1 as i64 + 0x11) as *mut i64) != *((v12 + -0x2897) as *mut i64)) || *((a1 as i64 + 0x19) as *mut i32) != *((v12 + -0x288f) as *mut i32) || (v18 != *((v12 + -0x2878) as *mut u64))))) {
      v1 = v1 - 1 & v1;
      /* kuna: unstructured goto to label_1013ba4e8 */ panic!("kuna: unstructured goto to label_1013ba4e8");
    }
  }
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v5,v12 + -0x2870);
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v6,v12 + -0x1450);
  v22 = *((v12 + -0x30) as *mut u64);
  v21 = a3[1];
  v16 = a3[2];
  if (v16 == -1 || (v12 = *((v16 + 8) as *mut i64), *((v16 + 8) as *mut i64) = v12 + 1, 0 <= v12)) {
    v12 = *a3;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v7,v12,0x109597588);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xae40,8) as *mut ();
    if v13 != core::ptr::null_mut__ { // branch-flip
      memcpy(v13,v5,0x2840);
      *((v13 as i64 + 0x2840) as *mut u64) = v22;
      v15 = a1[1];
      v17 = a1[2];
      v19 = a1[3];
      *((v13 as i64 + 0x2848) as *mut u64) = *a1;
      *((v13 as i64 + 0x2850) as *mut u64) = v15;
      *((v13 as i64 + 0x2858) as *mut u64) = v17;
      *((v13 as i64 + 0x2860) as *mut u64) = v19;
      v15 = a1[5];
      *((v13 as i64 + 0x2868) as *mut u64) = a1[4];
      *((v13 as i64 + 0x2870) as *mut u64) = v15;
      *((v13 as i64 + 0x2878) as *mut u64) = a1[6];
      *((v13 as i64 + 0x2880) as *mut *mut i64) = a2;
      *((v13 as i64 + 0x2888) as *mut i64) = v21;
      *((v13 as i64 + 0x2890) as *mut i64) = v16;
      v16 = a3[4];
      *((v13 as i64 + 0x2898) as *mut i64) = a3[3];
      *((v13 as i64 + 0x28a0) as *mut i64) = v16;
      *((v13 as i64 + 0x28a8) as *mut u64) = v7;
      *((v13 as i64 + 0x28b0) as *mut u64) = v31;
      *((v13 as i64 + 0x28b8) as *mut u64) = v32;
      *((v13 as i64 + 0x28c0) as *mut u64) = v33;
      *((v13 as i64 + 0x2908) as *mut u64) = v38;
      *((v13 as i64 + 0x28e8) as *mut [u8; 16]) = v36._0_16_;
      *((v13 as i64 + 0x28f8) as *mut [u8; 16]) = v37._0_16_;
      *((v13 as i64 + 0x28c8) as *mut [u8; 16]) = v34._0_16_;
      *((v13 as i64 + 0x28d8) as *mut [u8; 16]) = v35._0_16_;
      *((v13 as i64 + 0xae38) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v14 != core::ptr::null_mut__ {
        *v14 = v13 as u64;
        v14[1] = 0x1095937d8;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v8,v12 + 0x298,v14,0x109593798,0x109597588);
        v10 = *a1;
        v27 = a1[1];
        v28._0_16_ = *(&mut a1[2] as *mut [u8; 16]);
        v29._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
        v30 = a1[6];
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v9,a0 as i64 + 0x1a8,&mut v10,v8);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v9);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xae40);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x1013ba77c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013ba77c; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime32recover_loaded_attached_subagent
// Demangled: <local_turns::subagents::SubagentRuntime>::recover_loaded_attached_subagent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime32recover_loaded_attached_subagent(mut a0: i64, mut a1: *mut (), mut a2: *mut i64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x5170 | stack - 0xa300 | stack - 0xb74f | stack - 0xb750 | stack - 0xb758 | w9 | x9
  let mut v2: [u8; 16]; // q1 | stack - 0x5160 | stack - 0xa2f0 | stack - 0xb73b | stack - 0xb73f | stack - 0xb747 | stack - 0xb748 | x9
  let mut v3: [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x5158 | stack - 0x5160 | stack - 0x51e0 | stack - 0x7a50 | stack - 0xa2f0 | stack - 0xb73b | stack - 0xb73f | stack - 0xb747 | stack - 0xb748 | stack - 0xb780 | x10 | x22 | x8 | x9
  let mut v4: [u8; 16]; // q0 | q2 | stack - 0x5150 | stack - 0xa2e0 | stack - 0xb730 | stack - 0xb738 | x8 | x9
  let mut v5: [u8; 16]; // q3 | stack - 0x5128 | stack - 0x5130 | x1:x0
  let mut v6: [u8; 16]; // q2 | stack - 0x50f1 | stack - 0x5100
  let mut v7: [u8; 16]; // q0 | ram 0x109593880 | stack - 0x50e1 | stack - 0x50e9 | stack - 0x50f0
  let mut v8: [u8; 16]; // tmp
  let mut v9: [u8; 16]; // tmp
  let mut v10: u64; // q0 | ram 0x109593880 | stack - 0x50e9
  let mut v11: u64; // d1 | ram 0x109593888 | stack - 0x50e1
  let mut v12: u64; // q1 | ram 0x109593890
  let mut v13: [u8; 8]; // stack - 0x5170 | stack - 0xb788 | x8 | x9
  let mut v14: u8; // stack - 0x5168 | stack - 0xb764 | w8
  let mut v15: [u8; 16]; // q1 | stack - 0x5160
  let mut v16: u64; // stack - 0x5138 | stack - 0xb790 | x0 | x22
  let mut v17: u64; // stack - 0x5130 | stack - 0xb760 | x8
  let mut v18: u64; // d0 | stack - 0x5170 | stack - 0xb758 | x9
  let mut v19: [i64; 644]; // stack - 0xa2d0 | x8
  let mut v20: [u8; 8]; // d0 | q0 | q1 | stack - 0x5170 | stack - 0x5210 | stack - 0xa300 | stack - 0xb788 | w8 | x8 | x9
  let mut v21: u64; // d0 | stack - 0x28c0 | stack - 0xa300
  let mut v22: *mut i64; // stack - 0x3d50 | x8
  let mut v23: [*mut i64; 2]; // stack - 0x3d48 | x8
  let mut v24: [*mut i64; 648]; // stack - 0x3d38 | x8
  let mut v25: [u8; 1712]; // stack - 0xb720
  let mut v26: u64; // d0 | stack - 0x7a88 | x23
  let mut v27: [u8; 16]; // d0 | q0 | stack - 0x5160 | stack - 0x5168 | stack - 0x5170 | stack - 0x51e0 | x8 | x9
  let mut v28: [u8; 5152]; // stack - 0x8eb0
  let mut v29: i64; // stack - 0x5160 | stack - 0x7a48 | stack - 0x7a50 | x8 | x9
  let mut v30: [u8; 5152]; // stack - 0x6630
  let mut v31: [u8; 16]; // q0 | stack - 0x5210
  let mut v32: [u8; 5168]; // stack - 0x14a0
  let mut v33: u64; // q0 | q1 | stack - 0x5168 | stack - 0x51e4 | stack - 0x51e5 | stack - 0x51e8 | stack - 0xb74f | stack - 0xb750 | stack - 0xb764 | w8 | w9 | x9
  let mut v34: u64; // q1 | q2 | stack - 0x5138 | stack - 0xb790 | x0 | x22
  let mut v35: i64; // tmp_ldxn | x22 | x8
  let mut v36: *mut (); // x0 | x23
  let mut v37: *mut u64; // x0 | x25
  let mut v38: *mut [u8; 16]; // x0 | x24
  let mut v39: *mut u8; // x0
  let mut v40: u64; // stack - 0xb747 | x0 | x8 | x9
  let mut v41: u64; // x8
  let mut v42: i64; // d0 | q0 | stack - 0x5160 | stack - 0xb780 | tmp_ldxn | x0 | x22 | x23 | x26 | x8 | x9
  let mut v43: u64; // stack - 0x7a88 | stack - 0x7a90 | stack - 0xb798 | x22 | x23 | x24 | x8
  let mut v44: [u8; 16]; // d0 | q0
  let mut v45: i64; // d8 | stack - 0x7a50 | x9
  let mut v46: u8; // stack - 0xb750 | w9
  let mut v47: [u8; 7]; // stack - 0xb74f
  let mut v48: u8; // stack - 0xb748
  let mut v49: u64; // stack - 0xb747 | x9
  let mut v50: u32; // stack - 0xb73f
  let mut v51: [u8; 3]; // stack - 0xb73b
  let mut v52: i64; // stack - 0xb738 | x8
  let mut v53: u64; // stack - 0xb730 | x9
  let mut v54: *mut u64; // stack - 0xb728 | x8 | x9
  let mut v55: u64; // stack - 0xb070
  let mut v56: u64; // stack - 0x7a90 | stack - 0xb798 | x22 | x23 | x24 | x8
  let mut v57: u64; // q0 | stack - 0x7a80
  let mut v58: u64; // d1 | stack - 0x7a78
  let mut v59: u64; // q1 | stack - 0x7a70
  let mut v60: u64; // d0 | stack - 0x7a68
  let mut v61: u64; // q0 | stack - 0x7a60
  let mut v62: u64; // stack - 0x7a58 | x8
  let mut v63: i64; // stack - 0x5168 | stack - 0x5170 | stack - 0x7a48 | x8
  let mut v64: i64; // stack - 0x7a40 | stack - 0x7a50 | x10 | x9
  let mut v65: i64; // stack - 0x7a38 | x10
  let mut v66: *mut u64; // stack - 0x5140 | stack - 0x7a30 | x24
  let mut v67: *mut u8; // stack - 0x7a28 | x25
  let mut v68: *mut i64; // stack - 0x5148 | stack - 0x7a20 | x2 | x20
  let mut v69: *mut u8; // stack - 0x7a18 | x8
  let mut v70: [u8; 16]; // q0 | stack - 0x5150 | stack - 0x5200
  let mut v71: *mut u64; // stack - 0x5140 | stack - 0x51f0 | x8
  let mut v72: u32; // stack - 0x5167 | stack - 0x51e8 | w8
  let mut v73: [u8; 3]; // stack - 0x51e4
  let mut v74: i64; // d0 | stack - 0x5160 | stack - 0x51d0 | x10 | x8
  let mut v75: u64; // q0 | stack - 0x51c8
  let mut v76: u64; // d0 | stack - 0x51c0
  let mut v77: u64; // q0 | stack - 0x51b8
  let mut v78: [u8; 16]; // q0 | stack - 0x51b0
  let mut v79: [u8; 16]; // q1 | stack - 0x51a0
  let mut v80: [u8; 16]; // q2 | stack - 0x5190
  let mut v81: u64; // stack - 0x5180 | x8
  let mut v82: [u8; 16]; // d0 | d1 | d3 | q0 | q1 | q2 | q3 | stack - 0x5150 | stack - 0x5200 | stack - 0xa2e0 | stack - 0xb730 | stack - 0xb738 | x8 | x9
  let mut v83: *mut u64; // d1 | d2 | stack - 0x5140 | stack - 0x51f0 | stack - 0x7a30 | stack - 0xb728 | x24 | x8 | x9
  let mut v84: u64; // d0 | stack - 0x5130 | stack - 0xb760 | x8
  let mut v85: u64; // q0 | stack - 0x5128
  let mut v86: u64; // d1 | d2 | stack - 0x5120
  let mut v87: u64; // q1 | q2 | stack - 0x5118
  let mut v88: u64; // d0 | stack - 0x5110 | x8
  let mut v89: u64; // q0 | stack - 0x5108
  let mut v90: [u8; 15]; // stack - 0x5100
  let mut v91: u8; // stack - 0x50f1
  let mut v92: [u8; 7]; // stack - 0x50f0
  let mut v93: u64; // q0 | ram 0x109593880 | stack - 0x50e9
  let mut v94: u8; // stack - 0x50e1
  let mut v95: [u8; 7]; // stack - 0x50e0
  let mut v96: u64; // q1 | ram 0x109593890 | stack - 0x50d9
  let mut v97: u64; // stack - 0x28f8 | stack - 0x7a90 | stack - 0xb798 | x23 | x8
  let mut v98: u8; // stack - 0x28f0
  let mut v99: *mut [u8; 16]; // stack - 0x28e0 | x0 | x24
  let mut v100: *mut u64; // stack - 0x28d8 | x0 | x25
  let mut v101: *mut u64; // stack - 0x28d0 | x0 | x26
  let mut v102: u64; // q0 | stack - 0x28b8 | stack - 0xa2f8
  let mut v103: [u8; 16]; // q1 | stack - 0x28b0 | stack - 0xa2f0
  let mut v104: [u8; 16]; // q0 | stack - 0x28a0 | stack - 0xa2e0
  
  v55 = 0;
  __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v18,a1);
  if *((a0 + 0x1e0) as *mut i64) != 0 { // branch-flip
    v40 = v53 ^ (((v52 * 0x517cc1b727220a95) as u64) >> 0x3b | v52 * 0x2f9836e4e44152a0);
    v40 = v18 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
    v40 = v46 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
    if v46 != 1 { // branch-flip
      v40 = (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0) ^ 0x14;
      v40 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      v41 = v49 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      v40 = v50 as u64;
    }
    else {
      v41 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      v40 = v49;
    }
    v40 ^= v41 * 0x517cc1b727220a95 >> 0x3b | v41 * 0x2f9836e4e44152a0;
    v40 = v54 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1V_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB3S_(a0 + 0x1c8,v40 * 0x517cc1b727220a95,&mut v18) == 0 {
      /* kuna: unstructured goto to label_1013ba878 */ panic!("kuna: unstructured goto to label_1013ba878");
    }
  }
  else {
// label_1013ba878:
    if *((a0 + 0x1c0) as *mut i64) != 0 {
      v40 = v53 ^ (((v52 * 0x517cc1b727220a95) as u64) >> 0x3b | v52 * 0x2f9836e4e44152a0);
      v40 = v18 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      v40 = v46 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      if v46 != 1 { // branch-flip
        v40 = (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0) ^ 0x14;
        v40 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        v41 = v49 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        v40 = v50 as u64;
      }
      else {
        v41 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        v40 = v49;
      }
      v40 ^= v41 * 0x517cc1b727220a95 >> 0x3b | v41 * 0x2f9836e4e44152a0;
      v40 = v54 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
      if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a0 + 0x1a8,v40 * 0x517cc1b727220a95,&mut v18) != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1); // return-dupe
        v39 = (a1 as i64 + 0x1420) as *mut u8;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v39); // return-dupe
        return;
      }
    }
    v1[8] = v46;
    v1._0_8_ = v18;
    v1._9_7_ = v47;
    v2._1_8_ = v49;
    v2[0] = v48;
    v2._9_4_ = v50;
    v2._13_3_ = v51;
    v4._8_8_ = v53;
    v4._0_8_ = v52;
    v20._0_16_ = v1._0_16_;
    v3._0_16_ = v2._0_16_;
    v82._0_16_ = v4._0_16_;
    __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(v19,a0,v20);
    if v19[0] != 2 {
      memcpy(v20,v19,0x1450);
      memcpy(&mut v21,v19,0x1420);
      v42 = *v22;
      *v22 = v42 + -1;
      if v42 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v22);
      }
      v42 = *v23[0];
      *v23[0] = v42 + -1;
      LORelease();
      if v42 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v23);
      }
      v42 = *v24[0];
      *v24[0] = v42 + -1;
      LORelease();
      if v42 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v24);
      }
      memcpy(v25,&mut v21,0x1420);
      v43 = *((a1 as i64 + 0x2840) as *mut u64);
      v26 = v43;
      v42 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCsd3o7nXBhynO_6thread8ThreadIdNtNtCsaMBZRxWanwt_11local_turns9subagents14RegisteredRootINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EB1o_(a0 + 0x128,v1);
      if (v42 != 0 && (__RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsaMBZRxWanwt_11local_turns(v42 + 0x38,v43) & 1 == 0)) {
        __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread39loaded_attached_subagent_status_changes(v20,v25,v43);
        if v20._0_8_ == 0xffffffffffffffff {
          __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_ECsaMBZRxWanwt_11local_turns(v42 + 0x38,&mut v26);
          /* kuna: unstructured goto to label_1013bab00 */ panic!("kuna: unstructured goto to label_1013bab00");
        }
        v27._0_16_ = v20._0_16_;
        v74 = v3._0_8_;
        __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread17attached_subagent(v20,v25,v43);
        if v20._0_8_ != 2 {
          memcpy(v19,v20,0x2848);
          v21 = v1._0_8_;
          v102 = v1._8_8_;
          v103._0_16_ = v2._0_16_;
          v104._0_16_ = v4._0_16_;
          v3._8_8_ = v27._8_8_ + v74 * 8;
          v20._0_8_ = v27._8_8_ as [u8; 8];
          v33 = v27._8_8_ as *mut u64;
          v3._0_8_ = v27._0_8_;
          v82._8_8_ = a2 as u64;
          v82._0_8_ = v25 as u64;
          v83 = &mut v21;
          __RNvXs_NtNtCshxvaOLs88l5_5alloc3vec16in_place_collectINtB6_3VecINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEINtNtB6_14spec_from_iter12SpecFromIterBY_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEENCINvNtCsaMBZRxWanwt_11local_turns9subagents37attached_subagent_status_change_tasksIBP_B3C_EE0EE9from_iterB4A_(&mut v29,v20);
          v33 = v63 as *mut u64;
          v20._0_8_ = v63 as [u8; 8];
          v3._8_8_ = v63 + v64 * 0x10;
          v3._0_8_ = v29;
          __RNvXs0_NtNtCshxvaOLs88l5_5alloc3vec11spec_extendINtB7_3VecINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEINtB5_10SpecExtendBU_INtNtB7_9into_iter8IntoIterBU_EE11spec_extendCsaMBZRxWanwt_11local_turns(v42,v20);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v25);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,v28);
          __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16composer_changes(&mut v29,v28);
          v45 = v29;
          v65 = v63 + v64 * 8;
          v29 = v63;
          v64 = v45;
          v69 = v1;
          v66 = &mut v21;
          v67 = v20;
          v68 = a2;
          __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecINtNtCshe69um9x0vu_9scheduler8executor4TaskuEE14extend_trustedINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB6_9into_iter8IntoIterINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEENCNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB3U_15SubagentRuntime47observe_loaded_attached_subagent_status_changes0EEB3W_(v42,&mut v29);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v20);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(&mut v21);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v19);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v28);
          v40 = __RNvNtCsaMBZRxWanwt_11local_turns9subagents22owns_active_generation(a1 as i64 + 0x1420);
          /* kuna: unstructured goto to label_1013bb17c */ panic!("kuna: unstructured goto to label_1013bb17c");
        }
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents10SubagentIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_ECsaMBZRxWanwt_11local_turns(v42 + 0x38,&mut v26);
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtCs5IxHEF41lnq_15futures_channel4mpsc8ReceiveruEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v27);
        if v27._0_8_ == 0 {
          /* kuna: unstructured goto to label_1013bab00 */ panic!("kuna: unstructured goto to label_1013bab00");
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27._8_8_,v27._0_8_ << 3,8);
        if __RNvNtCsaMBZRxWanwt_11local_turns9subagents22owns_active_generation(a1 as i64 + 0x1420) & 1 != 0 {
          /* kuna: unstructured goto to label_1013bab10 */ panic!("kuna: unstructured goto to label_1013bab10");
        }
// label_1013bb180:
        v42 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents17ScheduledSubagentINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EB1S_(a0 + 0x148,&mut v18);
        if v42 != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v42 + 0x2848);
          *((v42 + 0x2848) as *mut u8) = 0xff;
        }
      }
      else {
// label_1013bab00:
        v40 = __RNvNtCsaMBZRxWanwt_11local_turns9subagents22owns_active_generation(a1 as i64 + 0x1420);
// label_1013bb17c:
        if v40 & 1 == 0 {
          /* kuna: unstructured goto to label_1013bb180 */ panic!("kuna: unstructured goto to label_1013bb180");
        }
// label_1013bab10:
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,a1);
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a1 as i64 + 0x1420);
        v43 = *((a1 as i64 + 0x2840) as *mut u64);
        memcpy(v19,&mut v21,0x1420);
        memcpy(v28,v20,0x1420);
        v56 = v43;
        if __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread32has_retained_attached_completion(v28) & 1 == 0 {
          __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v26,v19);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v29,v19);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v30,v28);
          v43 = v56;
          v45 = a2[1];
          v42 = a2[2];
          if (v42 != -1 && (v35 = *((v42 + 8) as *mut i64), *((v42 + 8) as *mut i64) = v35 + 1, v35 < 0)) {
            (*(SoftwareBreakpoint(1,0x1013bb468) as *mut *const ()))(); // jump-as-call, return-dupe
            return;
          }
          v35 = *a2;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v27,v35,0x1095975e0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x9020,8) as *mut ();
          if v36 != core::ptr::null_mut__ { // branch-flip
            memcpy(v36,&mut v29,0x2840);
            *((v36 as i64 + 0x2840) as *mut u64) = v43;
            *((v36 as i64 + 0x2848) as *mut u64) = v26;
            *((v36 as i64 + 0x2850) as *mut u64) = v57;
            *((v36 as i64 + 0x2858) as *mut u64) = v58;
            *((v36 as i64 + 0x2860) as *mut u64) = v59;
            *((v36 as i64 + 0x2868) as *mut u64) = v60;
            *((v36 as i64 + 0x2870) as *mut u64) = v61;
            *((v36 as i64 + 0x2878) as *mut u64) = v62;
            *((v36 as i64 + 0x2880) as *mut i64) = v45;
            *((v36 as i64 + 0x2888) as *mut i64) = v42;
            v42 = a2[4];
            *((v36 as i64 + 0x2890) as *mut i64) = a2[3];
            *((v36 as i64 + 0x2898) as *mut i64) = v42;
            *((v36 as i64 + 0x28a0) as *mut u64) = v27._0_8_;
            *((v36 as i64 + 0x28a8) as *mut u64) = v27._8_8_;
            *((v36 as i64 + 0x28b0) as *mut i64) = v74;
            *((v36 as i64 + 0x28b8) as *mut u64) = v75;
            *((v36 as i64 + 0x28c0) as *mut u64) = v76;
            *((v36 as i64 + 0x28c8) as *mut u64) = v77;
            *((v36 as i64 + 0x2900) as *mut u64) = v81;
            *((v36 as i64 + 0x28f0) as *mut [u8; 16]) = v80._0_16_;
            *((v36 as i64 + 0x28e0) as *mut [u8; 16]) = v79._0_16_;
            *((v36 as i64 + 0x28d0) as *mut [u8; 16]) = v78._0_16_;
            *((v36 as i64 + 0x9018) as *mut u8) = 0;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
            if v37 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1013bb434 */ panic!("kuna: unstructured goto to label_1013bb434");
            }
            *v37 = v36 as u64;
            v37[1] = 0x1095937f8;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v31,v35 + 0x298,v37,0x109593798,0x1095975e0);
            __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents17ScheduledSubagentINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB23_(v20,a0 + 0x148,&mut v26);
            v15 = v3._0_16_;
            v14 = v33 as u8;
            if v33 as u8 == 0x2 {
              v42 = v3._0_8_;
// label_1013bafa8:
              memcpy(v20,v19,0x2848);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v42 + -0x2870);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v42 + -0x1450);
              memcpy((v42 + -0x2870) as *mut (),v20,0x2848);
              v20._0_16_ = v31._0_16_;
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v42 + -0x28);
              *((v42 + -0x28) as *mut [u8; 16]) = v20._0_16_;
              /* kuna: unstructured goto to label_1013bb1a8 */ panic!("kuna: unstructured goto to label_1013bb1a8");
            }
            v17 = v84;
            v16 = v34;
            v73 = SUB163(v20._0_16_,0xd);
            v70._0_16_ = v82._0_16_;
            v13 = v20._0_8_;
            v71 = v83;
            v72 = v33._1_4_;
            __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v19);
            __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v32,v28);
            v43 = v56;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
            if v38 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1013bb440 */ panic!("kuna: unstructured goto to label_1013bb440");
            }
            __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v33);
            v8._8_8_ = 0;
            v8._0_8_ = v33 as u64;
            v20._0_16_ = v8._0_16_ << 0x40;
            v44._8_8_ = 1;
            v44._0_8_ = 1;
            v5._8_8_ = v85;
            v5._0_8_ = v84;
            *(v38[4] as *mut *mut u64) = v83;
            *(&mut v38[4][8] as *mut u64) = v34;
            v38[5] = v5._0_16_;
            *(v38[6] as *mut u64) = v86;
            *(&mut v38[6][8] as *mut u64) = v87;
            v38[2] = v3._0_16_;
            *(v38[3] as *mut u64) = v82._0_8_;
            *(&mut v38[3][8] as *mut u64) = v82._8_8_;
            *v38 = v44._0_16_;
            v38[1] = v20._0_16_;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v37 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
            if v37 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1013bb44c */ panic!("kuna: unstructured goto to label_1013bb44c");
            }
            v5._0_16_ = __RINvMs2_NtNtCs82bWklYMk3w_3std6thread5localINtB6_8LocalKeyINtNtCs8Mbv00yxnRz_4core4cell4CellTyyEEE4withNCNvMNtNtBa_4hash6randomNtB1I_11RandomState3new0B21_ECsaMBZRxWanwt_11local_turns(0x1095974b8);
            v12 = dat_109593890;
            v11 = dat_109593888;
            v10 = dat_109593880;
            v92 = ((dat_109593878 as u64) >> 8) as [u8; 7];
            v91 = dat_109593878 as u8;
            v93 = dat_109593880;
            v95 = ((dat_109593888 as u64) >> 8) as [u8; 7];
            v94 = dat_109593888 as u8;
            v96 = dat_109593890;
            *v37 = 1;
            v37[1] = 1;
            v6[0xf] = v91;
            v6._0_15_ = v90._0_15_;
            *((v37 as i64 + 0x79) as *mut u64) = v88;
            *((v37 as i64 + 0x81) as *mut u64) = v89;
            v37[0x15] = v11;
            v37[0x16] = v12;
            *((v37 as i64 + 0x39) as *mut u64) = v82._0_8_;
            *((v37 as i64 + 0x41) as *mut u64) = v82._8_8_;
            *((v37 as i64 + 0x49) as *mut *mut u64) = v83;
            *((v37 as i64 + 0x51) as *mut u64) = v34;
            *((v37 as i64 + 0x59) as *mut u64) = v84;
            *((v37 as i64 + 0x61) as *mut u64) = v85;
            *((v37 as i64 + 0x69) as *mut u64) = v86;
            *((v37 as i64 + 0x71) as *mut u64) = v87;
            *((v37 as i64 + 0x19) as *mut [u8; 8]) = v20._0_8_;
            *((v37 as i64 + 0x21) as *mut *mut u64) = v33;
            v37[2] = 0;
            *(&mut v37[3] as *mut u8) = 0xff;
            *((v37 as i64 + 0x29) as *mut [u8; 16]) = v3._0_16_;
            *((v37 as i64 + 0x89) as *mut [u8; 16]) = v6._0_16_;
            v7._7_8_ = v10;
            v7._0_7_ = v92;
            v7[0xf] = v94;
            *((v37 as i64 + 0x99) as *mut [u8; 16]) = v7._0_16_;
            v37[0x17] = SUB168(v5._0_16_,0);
            v37[0x18] = SUB168(v5._0_16_,8);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v101 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
            if v101 != core::ptr::null_mut__ {
              __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v33);
              v40 = v33 as u64;
              v9._8_8_ = 0;
              v9._0_8_ = v33 as u64;
              v20._0_16_ = v9._0_16_ << 0x40;
              v101[8] = v83 as u64;
              v101[9] = v34;
              v101[10] = v84;
              v101[0xb] = v85;
              v101[0xc] = v86;
              v101[0xd] = v87;
              v101[4] = v3._0_8_;
              v101[5] = v3._8_8_;
              v101[6] = v82._0_8_;
              v101[7] = v82._8_8_;
              v101[0xe] = v88;
              *v101 = 1;
              v101[1] = 1;
              v101[2] = 0;
              v101[3] = v40;
              memcpy(&mut v34,&mut v21,0x2840);
              v20._0_9_ = CONCAT18(v14,v20._0_8_);
              v33._5_3_ = v73;
              v33._4_1_ = v72._3_1_;
              v33._1_3_ = v72 as [u8; 3];
              v82._0_16_ = v70._0_16_;
              v20._0_16_ = CONCAT88(v33,v13);
              v83 = v71;
              v97 = v43;
              v98 = 0xff;
              v99 = v38;
              v100 = v37;
              v3._0_16_ = v15;
              v42 = __RNvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents17ScheduledSubagentEE14insert_no_growB1T_(v16,v17,v20);
              /* kuna: unstructured goto to label_1013bafa8 */ panic!("kuna: unstructured goto to label_1013bafa8");
            }
          }
          else {
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x9020);
// label_1013bb434:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1013bb440:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1013bb44c:
            __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
          }
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
          (*(SoftwareBreakpoint(1,0x1013bb468) as *mut *const ()))();
          return;
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v19);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v28);
      }
// label_1013bb1a8:
      if *((a0 + 0x180) as *mut i64) != 0 { // branch-flip
        v40 = v53 ^ (((v52 * 0x517cc1b727220a95) as u64) >> 0x3b | v52 * 0x2f9836e4e44152a0);
        v40 = v18 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        v40 = v46 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        if v46 != 1 { // branch-flip
          v40 = (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0) ^ 0x14;
          v40 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
          v41 = v49 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
          v40 = v50 as u64;
        }
        else {
          v41 = CONCAT17(v48,v47) ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
          v40 = v49;
        }
        v40 ^= v41 * 0x517cc1b727220a95 >> 0x3b | v41 * 0x2f9836e4e44152a0;
        v40 = v54 as u64 ^ (v40 * 0x517cc1b727220a95 >> 0x3b | v40 * 0x2f9836e4e44152a0);
        if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 + 0x168,v40 * 0x517cc1b727220a95,&mut v18) == 0 {
          /* kuna: unstructured goto to label_1013bb240 */ panic!("kuna: unstructured goto to label_1013bb240");
        }
      }
      else {
// label_1013bb240:
        v33._1_7_ = v47;
        v33._0_1_ = v46;
        v3._1_8_ = v49;
        v3[0] = v48;
        v3._9_4_ = v50;
        v3._13_3_ = v51;
        v20._0_8_ = v18 as [u8; 8];
        v82._8_8_ = v53;
        v82._0_8_ = v52;
        v83 = v54;
        if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator10is_running(a0,v20) & 1 == 0 {
          v33._1_7_ = v47;
          v33._0_1_ = v46;
          v3._1_8_ = v49;
          v3[0] = v48;
          v3._9_4_ = v50;
          v3._13_3_ = v51;
          v20._0_8_ = v18 as [u8; 8];
          v82._8_8_ = v53;
          v82._0_8_ = v52;
          v83 = v54;
          if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(a0,v20) & 1 == 0 {
            __RNvMsl_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread24pending_completion_merge(v20,a1);
            if v20[0] != 0x1 { // branch-flip
              __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v19,a1);
              __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v28,a1 as i64 + 0x1420);
              v56 = *((a1 as i64 + 0x2840) as *mut u64);
              v33 = &mut v18;
              v20._0_8_ = (a0 + 0x148) as [u8; 8];
              v3._0_8_ = v19 as u64;
              v40 = __RNvNtCsaMBZRxWanwt_11local_turns9subagents21recover_attached_turn(a1,v20,0x1095975b8);
              if v40 & 0xff != 0 { // branch-flip
                if v40 as u32 & 0xff != 1 { // branch-flip
                  memcpy(v20,a1,0x2848);
                  __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(a0,v20,a2);
                }
                else {
                  memcpy(v20,a1,0x2848);
                  __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime25enqueue_attached_subagent(a0,v20,a2);
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v19);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v28);
                v39 = v25;
              }
              else {
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v19);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v28);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v25);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
                v39 = (a1 as i64 + 0x1420) as *mut u8;
              }
            }
            else {
              memcpy(v20,a1,0x2848);
              __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime22retry_completion_merge(a0,v20,a2);
              v39 = v25;
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v39);
            return;
          }
        }
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v25);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
  v39 = (a1 as i64 + 0x1420) as *mut u8;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v39);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bb468; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38retry_automatic_attached_subagent_load
// Demangled: <local_turns::subagents::SubagentRuntime>::retry_automatic_attached_subagent_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38retry_automatic_attached_subagent_load(mut a0: *mut (), mut a1: *mut u64) // return-dupe x2
{
  let mut v1: i64; // x0
  let mut v2: i64; // x8
  let mut v3: u64; // x9
  let mut v4: u64; // x10 | x9
  
  if *((a0 as i64 + 0x1a0) as *mut i64) == 0 {
    return;
  }
  v3 = a1[5] ^ (a1[4] * 0x517cc1b727220a95 >> 0x3b | a1[4] * 0x2f9836e4e44152a0);
  v3 = *a1 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0);
  v3 = *(&mut a1[1] as *mut u8) as u64 ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0);
  if *(&mut a1[1] as *mut u8) != 1 { // branch-flip
    v3 = (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0) ^ 0x14;
    v3 = *((a1 as i64 + 9) as *mut u64) ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0);
    v3 = *((a1 as i64 + 0x11) as *mut u64) ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0);
    v4 = *((a1 as i64 + 0x19) as *mut u32) as u64;
  }
  else {
    v3 = *((a1 as i64 + 9) as *mut u64) ^ (v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0);
    v4 = *((a1 as i64 + 0x11) as *mut u64);
  }
  v4 ^= v3 * 0x517cc1b727220a95 >> 0x3b | v3 * 0x2f9836e4e44152a0;
  v1 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x188,(a1[6] ^ (v4 * 0x517cc1b727220a95 >> 0x3b | v4 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a1);
  if v1 == 0 {
    return;
  }
  v2 = *((v1 + -8) as *mut i64);
  *((v1 + -8) as *mut u64) = 0;
  if v2 == 0 {
    return;
  }
  __RNvMs1_NtCs5IxHEF41lnq_15futures_channel7oneshotINtB5_6SenderuE4sendCsaMBZRxWanwt_11local_turns(v2); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bb538; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38start_automatic_attached_subagent_load
// Demangled: <local_turns::subagents::SubagentRuntime>::start_automatic_attached_subagent_load
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38start_automatic_attached_subagent_load(mut a0: *mut (), mut a1: *mut (), mut a2: u64, mut a3: *mut i64)
{
  let mut v1: u64; // d0 | stack - 0x15c0 | x10
  let mut v2: [u8; 1320]; // stack - 0x1588
  let mut v3: u64; // d0 | stack - 0xc8
  let mut v4: [u8; 16]; // stack - 0x118
  let mut v5: [u8; 24]; // stack - 0x130
  let mut v6: [u64; 6]; // d0 | stack - 0x100 | stack - 0x15c0
  let mut v7: i64; // tmp_ldxn | x22 | x8
  let mut v8: *mut (); // x0 | x23
  let mut v9: *mut u64; // x0
  let mut v10: u64; // x9
  let mut v11: i64; // q0 | x25
  let mut v12: i64; // d8
  let mut v13: u8; // stack - 0x15b8 | w10
  let mut v14: [u8; 7]; // stack - 0x15b7
  let mut v15: u8; // stack - 0x15b0
  let mut v16: u64; // stack - 0x15af | x10
  let mut v17: u32; // stack - 0x15a7
  let mut v18: i64; // stack - 0x15a0 | x9
  let mut v19: u64; // stack - 0x1598 | x10
  let mut v20: u64; // stack - 0x1590 | x2 | x21 | x8
  let mut v21: u64; // stack - 0x1060
  let mut v22: u64; // d0 | stack - 0x15c0 | stack - 0x168
  let mut v23: u64; // stack - 0x138 | stack - 0x1590 | x8
  let mut v24: u64; // stack - 0x108
  let mut v25: u64; // stack - 0x1590 | stack - 0xd0 | x8
  let mut v26: u64; // q0 | stack - 0xc0
  let mut v27: u64; // d0 | stack - 0xb8
  let mut v28: u64; // q0 | stack - 0xb0
  let mut v29: [u8; 16]; // q0 | stack - 0xa8
  let mut v30: u64; // d0 | stack - 0x98
  let mut v31: u64; // q0 | stack - 0x90
  let mut v32: u64; // d0 | stack - 0x88
  let mut v33: u64; // q0 | stack - 0x80
  let mut v34: u64; // d0 | stack - 0x78
  let mut v35: u64; // q0 | stack - 0x70
  let mut v36: u64; // stack - 0x68 | x8
  
  v21 = 0;
  v1 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v1,a1);
  v20 = a2;
  if *((a0 as i64 + 0x1a0) as *mut i64) != 0 {
    v10 = v19 ^ (((v18 * 0x517cc1b727220a95) as u64) >> 0x3b | v18 * 0x2f9836e4e44152a0);
    v10 = v1 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    v10 = v13 as u64 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    if v13 != 1 { // branch-flip
      v10 = (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0) ^ 0x14;
      v10 = CONCAT17(v15,v14) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v10 = v16 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
      v16 = v17 as u64;
    }
    else {
      v10 = CONCAT17(v15,v14) ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    }
    v10 = v16 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0);
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a0 as i64 + 0x188,(a2 ^ (v10 * 0x517cc1b727220a95 >> 0x3b | v10 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,&mut v1) != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a1);
      return;
    }
  }
  memcpy(v2,a1,0x1420);
  v22 = v1;
  v23 = v20;
  v12 = a3[1];
  v11 = a3[2];
  if (v11 == -1 || (v7 = *((v11 + 8) as *mut i64), *((v11 + 8) as *mut i64) = v7 + 1, 0 <= v7)) {
    v7 = *a3;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v3,v7,0x1095975f8);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(16000,8) as *mut ();
    if v8 != core::ptr::null_mut__ { // branch-flip
      memcpy(v8,v2,0x1458);
      *((v8 as i64 + 0x1458) as *mut u64) = a2;
      *((v8 as i64 + 0x1460) as *mut i64) = v12;
      *((v8 as i64 + 0x1468) as *mut i64) = v11;
      v11 = a3[4];
      *((v8 as i64 + 0x1470) as *mut i64) = a3[3];
      *((v8 as i64 + 0x1478) as *mut i64) = v11;
      *((v8 as i64 + 0x14b0) as *mut u64) = v30;
      *((v8 as i64 + 0x14b8) as *mut u64) = v31;
      *((v8 as i64 + 0x14c0) as *mut u64) = v32;
      *((v8 as i64 + 0x14c8) as *mut u64) = v33;
      *((v8 as i64 + 0x14d0) as *mut u64) = v34;
      *((v8 as i64 + 0x14d8) as *mut u64) = v35;
      *((v8 as i64 + 0x14e0) as *mut u64) = v36;
      *((v8 as i64 + 0x1480) as *mut u64) = v3;
      *((v8 as i64 + 0x1488) as *mut u64) = v26;
      *((v8 as i64 + 0x1490) as *mut u64) = v27;
      *((v8 as i64 + 0x1498) as *mut u64) = v28;
      *((v8 as i64 + 0x14a0) as *mut [u8; 16]) = v29._0_16_;
      *((v8 as i64 + 0x3e78) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v9 != core::ptr::null_mut__ {
        *v9 = v8 as u64;
        v9[1] = 0x109593818;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(v4,v7 + 0x298,v9,0x109593798,0x1095975f8);
        v24 = 0;
        v6[0] = v1;
        v25 = v20;
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB1R_(v5,a0 as i64 + 0x188,v6,v4);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEEB11_(v5);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,16000);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  (*(SoftwareBreakpoint(1,0x1013bb7dc) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bb7dc; symbol: __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38stop_attached_subagent_with_completion
// Demangled: <local_turns::subagents::SubagentRuntime>::stop_attached_subagent_with_completion
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime38stop_attached_subagent_with_completion(mut a0: *mut u16, mut a1: *mut (), mut a2: *mut (), mut a3: *mut i64, mut a4: *mut u8, mut a5: *mut i64) // return-dupe x2
{
  let mut v1: u8; // stack - 0x28d8 | tmp_ldwn | w22 | w8
  let mut v2: u8; // tmp
  let mut v3: [u8; 16]; // q1 | stack - 0x28d0 | stack - 0xa4e3 | stack - 0xa4e7 | stack - 0xa4e8 | stack - 0xa4ef | stack - 0xa4f0
  let mut v4: [u8; 16]; // q1 | stack - 0x28d0 | stack - 0xa4e3 | stack - 0xa4e7 | stack - 0xa4e8 | stack - 0xa4ef | stack - 0xa4f0
  let mut v5: [u8; 16]; // d0 | d1 | q0 | q1 | q3 | stack - 0x28c0 | stack - 0x28c7 | stack - 0x5110 | stack - 0xa4e3 | stack - 0xa4e7 | stack - 0xa4e8 | stack - 0xa4ef | stack - 0xa4f0
  let mut v6: [u8; 16]; // q1 | stack - 0x28d0 | stack - 0xa4e3 | stack - 0xa4e7 | stack - 0xa4e8 | stack - 0xa4ef | stack - 0xa4f0
  let mut v7: [u8; 16]; // q0 | stack - 0x28c0 | stack - 0xa4d8 | stack - 0xa4e0
  let mut v8: [u8; 16]; // q0 | stack - 0x28c0 | stack - 0xa4d8 | stack - 0xa4e0
  let mut v9: [u8; 16]; // q0 | stack - 0x28c0 | stack - 0xa4d8 | stack - 0xa4e0
  let mut v10: [u8; 16]; // q3 | stack - 0x50c8 | stack - 0x50d0
  let mut v11: [u8; 16]; // q2 | stack - 0x50a1 | stack - 0x50b0
  let mut v12: [u8; 16]; // q0 | ram 0x109593880 | stack - 0x5091 | stack - 0x5099 | stack - 0x50a0
  let mut v13: [u8; 16]; // d0 | q0 | stack - 0x28b7 | stack - 0x28c0 | stack - 0x8e60
  let mut v14: *mut i64; // stack - 0x90 | x0 | x20 | x25
  let mut v15: [u8; 16]; // tmp
  let mut v16: u32; // stack - 0x28d8
  let mut v17: u64; // d0 | stack - 0xa500 | x9
  let mut v18: u64; // d0 | stack - 0x28e0 | stack - 0xa500 | stack - 0xa548 | x10 | x14 | x8 | x9
  let mut v19: [u8; 8]; // stack - 0xa4b8 | w8
  let mut v20: [u8; 592]; // stack - 0xa2c0
  let mut v21: i64; // stack - 0x98 | x8
  let mut v22: *mut [u8; 16]; // stack - 0xa4c0 | stack - 0xa4c8 | x0 | x25 | x8
  let mut v23: [u8; 8]; // stack - 0x51a0 | w8
  let mut v24: u64; // d0 | stack - 0x5120 | stack - 0xa500
  let mut v25: i64; // stack - 0x14c0 | stack - 0xa510 | x28 | x8
  let mut v26: *mut u64; // q0 | q1 | stack - 0x5118 | x0
  let mut v27: [u8; 10312]; // stack - 0x8e08
  let mut v28: [u8; 5152]; // stack - 0x65c0
  let mut v29: u64; // d2 | stack - 0x5188
  let mut v30: *mut [u8; 16]; // stack - 0xa4c0 | stack - 0xa4c8 | x0 | x20 | x25 | x8
  let mut v31: bool; // tmpzr | w8 | zr
  let mut v32: u64; // stack - 0x28e0 | stack - 0xa548 | tmp_ldxn | x10 | x14 | x8 | x9
  let mut v33: i64; // d0 | tmp_ldxn | x0 | x11 | x21 | x8
  let mut v34: *mut [u8; 16]; // stack - 0xa4c0 | stack - 0xa4c8 | x0 | x20 | x25
  let mut v35: i64; // q0 | q1 | stack - 0xa538 | tmp_ldxn | x0 | x1 | x19 | x22 | x26 | x8
  let mut v36: *mut [u8; 16]; // x0 | x25
  let mut v37: *mut i64; // x0 | x27 | x8
  let mut v38: *mut u64; // x0 | x27
  let mut v39: *mut u64; // stack - 0x88 | x0 | x20 | x26
  let mut v40: *mut (); // x0 | x24
  let mut v41: u64; // q0 | ram 0x109593880 | stack - 0x5099 | x0 | x2 | x20 | x22
  let mut v42: u64; // x0 | x8 | x9
  let mut v43: u64; // d0 | x10 | x8
  let mut v44: u64; // d0 | x11 | x12
  let mut v45: *mut u8; // stack - 0xa518 | x19 | x4 | x8
  let mut v46: i64; // d8 | stack - 0xa558 | x20 | x26 | x8
  let mut v47: *mut i64; // stack - 0x90 | stack - 0xa560 | x0 | x24 | x27 | x3 | x8
  let mut v48: u8; // wzr
  let mut v49: [u8; 16]; // d0 | q0 | q1 | ram 0x109593888 | stack - 0x5091 | x1:x0
  let mut v50: [u8; 16]; // d0 | q0
  let mut v51: i64; // d0 | q0 | x1
  let mut v52: u64; // q0
  let mut v53: i64; // d1
  let mut v54: i64; // q1
  let mut v55: u64; // stack - 0x28e0 | stack - 0xa528 | x8 | x9
  let mut v56: u8; // stack - 0xa4f8 | w9
  let mut v57: [u8; 7]; // stack - 0xa4f7
  let mut v58: u8; // stack - 0xa4f0
  let mut v59: [u8; 7]; // stack - 0xa4ef
  let mut v60: u8; // stack - 0xa4e8
  let mut v61: u32; // stack - 0xa4e7
  let mut v62: [u8; 3]; // stack - 0xa4e3
  let mut v63: u64; // d0 | stack - 0xa4e0 | x8
  let mut v64: u64; // q0 | stack - 0xa4d8 | x9
  let mut v65: u64; // stack - 0x28b0 | stack - 0x50f0 | stack - 0xa4d0 | x8 | x9
  let mut v66: i64; // stack - 0xa4b0 | x8
  let mut v67: u64; // stack - 0xa4a8 | x1
  let mut v68: u64; // stack - 0xa4a0 | x2
  let mut v69: u64; // stack - 0xa498 | x0
  let mut v70: [u8; 16]; // d0 | q0 | stack - 0x14b8 | stack - 0xa2f0
  let mut v71: [u8; 16]; // d1 | q1 | stack - 0x14a8 | stack - 0xa2e0
  let mut v72: u64; // stack - 0x1498 | stack - 0xa2d0 | x8
  let mut v73: u64; // stack - 0xa070
  let mut v74: u64; // d0 | stack - 0x5120 | stack - 0x8ea0
  let mut v75: *mut u64; // q0 | stack - 0x5118 | stack - 0x8e98
  let mut v76: u64; // d1 | stack - 0x5110 | stack - 0x8e90
  let mut v77: u64; // q1 | stack - 0x5108 | stack - 0x8e88
  let mut v78: u64; // d0 | stack - 0x5100 | stack - 0x8e80
  let mut v79: [u8; 7]; // stack - 0x28af | stack - 0x50f8 | stack - 0x8e78
  let mut v80: u8; // stack - 0x28a8 | stack - 0x50f1 | stack - 0x8e71
  let mut v81: [u8; 7]; // stack - 0x28a7 | stack - 0x50f0 | stack - 0x8e70
  let mut v82: i64; // stack - 0x8e50 | x8 | x9
  let mut v83: u32; // stack - 0x8e48 | w9
  let mut v84: [u8; 3]; // stack - 0x8e44
  let mut v85: u64; // d0 | stack - 0x8e40 | stack - 0xa500
  let mut v86: u64; // q0 | stack - 0x8e38
  let mut v87: u64; // d1 | stack - 0x8e30
  let mut v88: u64; // q1 | stack - 0x8e28
  let mut v89: u64; // d0 | d2 | stack - 0x8e20 | stack - 0xa4e0
  let mut v90: u64; // q0 | q2 | stack - 0x8e18 | stack - 0xa4d8
  let mut v91: u64; // stack - 0x8e10 | stack - 0xa4d0 | x8 | x9
  let mut v92: *mut i64; // q0 | stack - 0x2898 | stack - 0x5198 | x0 | x25 | x8
  let mut v93: u64; // q2 | stack - 0x5180
  let mut v94: u64; // d1 | stack - 0x5178
  let mut v95: u64; // q1 | stack - 0x5170
  let mut v96: [u8; 16]; // q0 | stack - 0x5168
  let mut v97: [u8; 16]; // q1 | stack - 0x5158
  let mut v98: [u8; 16]; // q2 | stack - 0x5148
  let mut v99: u64; // d1 | stack - 0x5138
  let mut v100: u64; // q1 | stack - 0x5130
  let mut v101: u64; // stack - 0x5128 | x9
  let mut v102: u64; // d0 | d3 | stack - 0x5100 | stack - 0xa4e0
  let mut v103: [u8; 7]; // stack - 0x28af | stack - 0x50f8
  let mut v104: u8; // stack - 0x28a8 | stack - 0x50f1
  let mut v105: [u8; 7]; // stack - 0x28a7 | stack - 0x50f0
  let mut v106: u8; // stack - 0x50e9
  let mut v107: u64; // q1 | q2 | q3 | stack - 0x50e8
  let mut v108: u64; // d0 | d2 | stack - 0x50e0
  let mut v109: u64; // q0 | q2 | stack - 0x50d8
  let mut v110: u64; // d1 | d3 | stack - 0x50d0
  let mut v111: u64; // q1 | q3 | stack - 0x50c8
  let mut v112: u64; // d0 | stack - 0x50c0 | x8
  let mut v113: u64; // q0 | stack - 0x50b8
  let mut v114: [u8; 15]; // stack - 0x50b0
  let mut v115: u8; // stack - 0x50a1
  let mut v116: [u8; 7]; // stack - 0x50a0
  let mut v117: u64; // q0 | ram 0x109593880 | stack - 0x5099
  let mut v118: u8; // stack - 0x5091
  let mut v119: [u8; 15]; // stack - 0x5090
  let mut v120: u32; // stack - 0x28d8 | w22
  let mut v121: u32; // stack - 0x28d4 | stack - 0x8e45 | w8
  let mut v122: u8; // stack - 0x28d0 | stack - 0xa4f0
  let mut v123: [u8; 7]; // stack - 0x28cf | stack - 0xa4ef
  let mut v124: u8; // stack - 0x28c8 | stack - 0xa4e8
  let mut v125: [u8; 7]; // stack - 0x28c7
  let mut v126: [u8; 9]; // stack - 0x28c0
  let mut v127: [u8; 7]; // stack - 0x28b7
  let mut v128: u8; // stack - 0x28b0
  let mut v129: [u8; 7]; // stack - 0x28af
  let mut v130: u8; // stack - 0x28a8
  let mut v131: [u8; 7]; // stack - 0x28a7
  let mut v132: u64; // stack - 0x28a0 | stack - 0xa550 | x15 | x8
  let mut v133: *mut i64; // stack - 0x2898 | stack - 0x5198 | stack - 0x90 | x0 | x25
  let mut v134: [u8; 16]; // q0 | stack - 0x14b8
  let mut v135: [u8; 16]; // q1 | stack - 0x14a8
  let mut v136: u64; // stack - 0x1498 | x8
  let mut v137: *mut i64; // stack - 0x90 | x0 | x24 | x25
  let mut v138: *mut u64; // stack - 0x88 | x20
  
  v73 = 0;
  __RNvMsh_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread10runtime_id(&mut v17,a2);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x60,8) as *mut [u8; 16];
  if v34 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x60);
// label_1013bc5e0:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,8);
// label_1013bc5ec:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xc5e0);
// label_1013bc5f8:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
    (*(SoftwareBreakpoint(1,0x1013bc608) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v49._8_8_ = 1;
  v49._0_8_ = 1;
  *v34 = v49._0_16_;
  v34[1][0] = 2;
  v34[2][0] = 0;
  *((v34[2] as i64 + 8) as *mut u64) = 0;
  *((v34[3] as i64 + 8) as *mut u8) = 0;
  *(v34[4] as *mut u64) = 0;
  v34[5][0] = 0;
  *((v34[5] as i64 + 8) as *mut u8) = 0;
  v32 = *(*v34 as *mut u64);
  *(*v34 as *mut u64) = v32 + 1;
  if (v32 as i64) < 0 {
    (*(SoftwareBreakpoint(1,0x1013bc608) as *mut *const ()))();
    return;
  }
  v30 = v34;
  v22 = v34;
  if *((a1 as i64 + 0x1e0) as *mut i64) != 0 {
    v32 = v64 ^ (v63 * 0x517cc1b727220a95 >> 0x3b | v63 * 0x2f9836e4e44152a0);
    v32 = v17 ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0);
    v32 = v56 as u64 ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0);
    if v56 != 1 { // branch-flip
      v32 = (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0) ^ 0x14;
      v32 = CONCAT17(v58,v57) ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0);
      v42 = CONCAT17(v60,v59) ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0);
      v32 = v61 as u64;
    }
    else {
      v42 = CONCAT17(v58,v57) ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0);
      v32 = CONCAT17(v60,v59);
    }
    v32 ^= v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0;
    v35 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1V_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB3S_(a1 as i64 + 0x1c8,(v65 ^ (v32 * 0x517cc1b727220a95 >> 0x3b | v32 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,&mut v17);
    if v35 != 0 {
      v46 = *((v35 + -8) as *mut i64);
      if v46 == *((v35 + -0x18) as *mut i64) {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB7_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEE8grow_oneB2h_(v35 + -0x18);
      }
      *((*((v35 + -0x10) as *mut i64) + v46 * 8) as *mut *mut [u8; 16]) = v34;
      *((v35 + -8) as *mut i64) = v46 + 1;
      __RNvNtCsaMBZRxWanwt_11local_turns9subagents18stop_response_task(a0,v34,a5);
      /* kuna: unstructured goto to label_1013bb974 */ panic!("kuna: unstructured goto to label_1013bb974");
    }
  }
  __RNvMsl_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread24pending_completion_merge(&mut v18,a2);
  v32 = v18;
  v47 = a3;
  if (v18 & 1 != 0 || (*((a1 as i64 + 0x1c0) as *mut i64) == 0)) {
// label_1013bba78:
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(v19,a2 as i64 + 0x1420);
    v3._1_7_ = v59;
    v3[0] = v58;
    v3[8] = v60;
    v3._9_4_ = v61;
    v3._13_3_ = v62;
    v18 = v17;
    v121 = SUB74((v57 as [u8; 7]) >> 0x18,0);
    v120 = CONCAT71(v57,v56) as u32;
    v125 = SUB167(v3._0_16_,9);
    v7._8_8_ = v64;
    v7._0_8_ = v63;
    v127 = (v64 >> 8) as [u8; 7];
    v126 = SUB169(v7._0_16_,0);
    v129 = (v65 >> 8) as [u8; 7];
    v128 = v65 as u8;
    if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(a1,&mut v18) & 1 != 0 { // branch-flip
// label_1013bbab8:
      __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(&mut v18,a1,&mut v17);
      if v18 != 2 {
        memcpy(v20,&mut v18,0x1420);
        v70._0_16_ = v134._0_16_;
        v71._0_16_ = v135._0_16_;
        v72 = v136;
        if v32 & 1 != 0 {
          __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_ECsaMBZRxWanwt_11local_turns(&mut v18,a1 as i64 + 0x1a8,&mut v17);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(&mut v18);
        }
        v4._1_7_ = v59;
        v4[0] = v58;
        v4[8] = v60;
        v4._9_4_ = v61;
        v4._13_3_ = v62;
        v18 = v17;
        v121 = SUB74((v57 as [u8; 7]) >> 0x18,0);
        v120 = CONCAT71(v57,v56) as u32;
        v125 = SUB167(v4._0_16_,9);
        v124 = v60;
        v123 = v59;
        v122 = v58;
        v8._8_8_ = v64;
        v8._0_8_ = v63;
        v127 = (v64 >> 8) as [u8; 7];
        v126 = SUB169(v8._0_16_,0);
        v129 = (v65 >> 8) as [u8; 7];
        v128 = v65 as u8;
        __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator18cancel_queued_turn(a1,&mut v18);
        __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6removeBO_EB1S_(&mut v18,a1 as i64 + 0x168,&mut v17);
        v16 = v120;
        if v120 & 0xff != 2 {
          v24 = CONCAT17(v122,CONCAT43(v121,v120._1_3_));
          v26 = CONCAT17(v124,v123) as *mut u64;
          v5._7_9_ = v126;
          v5._0_7_ = v125;
          v102 = CONCAT17(v128,v127);
          v103 = v129;
          v105 = v131;
          v104 = v130;
          v92 = v133;
          v23[0] = v132 as u8;
          v55 = v18;
          if 2 <= v23[0] { // branch-flip
            if v23[0] != 2 { // branch-flip
              __RNvXs2_NtCshe69um9x0vu_9scheduler8executorINtB5_18RendezvousReceiveruENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v23 as u64 | 8);
              v35 = *v92;
              *v92 = v35 + -1;
              LORelease();
              if v35 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api5mutex5MutexNtNtCs4pkbhdAeDpO_11parking_lot9raw_mutex8RawMutexINtNtCshe69um9x0vu_9scheduler8executor15RendezvousStateuEEE9drop_slowCsknDSj2gI8Pz_4gpui(v23 as u64 | 8);
              }
            }
            else {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCshe69um9x0vu_9scheduler8executor9TaskStateINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtB4_3any3AnyNtNtB4_6marker4SyncNtB2e_4SendEL_EEECsaMBZRxWanwt_11local_turns(v133);
              v35 = 0x18;
              v41 = 8;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v35,v41); // crossjump-dupe
            }
          }
          else if v23[0] != 0 {
            __RNvNtCsjoeLmEi3xZd_10async_task4task12set_canceled(v133);
            __RINvNtCsjoeLmEi3xZd_10async_task4task12set_detacheduECsrXWqrEs6uH_9async_std(&mut v21,v133);
            if v21 != 0 {
              v39 = v138;
              v14 = v137;
              if v137 != core::ptr::null_mut__ {
                if *v138 as *mut *const () != core::ptr::null_mut__ {
                  (*(*v138 as *mut *const ()))(v137);
                }
                v35 = v39[1];
                if v35 != 0 {
                  v41 = v39[2];
                  v133 = v14;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133,v35,v41);
                }
              }
            }
          }
          v74 = v24;
          v75 = v26;
          v76 = v5._0_8_;
          v77 = v5._8_8_;
          v78 = v102;
          v79 = v103;
          v81 = v105;
          v80 = v104;
        }
        v45 = v23;
        v26 = CONCAT71(v57,v56) as *mut u64;
        v5._1_7_ = v59;
        v5[0] = v58;
        v5[8] = v60;
        v5._9_4_ = v61;
        v5._13_3_ = v62;
        v24 = v17;
        v104 = (v64 >> 0x38) as u8;
        v103 = v64 as [u8; 7];
        v102 = v63;
        v106 = (v65 >> 0x38) as u8;
        v105 = v65 as [u8; 7];
        v34 = &mut v18 as *mut [u8; 16];
        __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents17ScheduledSubagentINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE11rustc_entryB23_(&mut v18,a1 as i64 + 0x148,&mut v24);
        v1 = v120 as u8;
        if v120 as u8 == 0x2 {
          v35 = CONCAT71(v123,v122);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,a2);
          __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25,a2 as i64 + 0x1420);
          v41 = *((a2 as i64 + 0x2840) as *mut u64);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v35 + -0x2870);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v35 + -0x1450);
          memcpy((v35 + -0x2870) as *mut (),&mut v18,0x2840);
          *((v35 + -0x30) as *mut u64) = v41;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v35 + -0x28);
          *((v35 + -0x28) as *mut u8) = 0xff;
// label_1013bc1f0:
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,8) as *mut u64;
          if v39 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1013bc5e0 */ panic!("kuna: unstructured goto to label_1013bc5e0");
          }
          *v39 = v30 as u64;
          v24 = 1;
          v26 = v39;
          v5._0_8_ = 1;
          v6._1_7_ = v59;
          v6[0] = v58;
          v6[8] = v60;
          v6._9_4_ = v61;
          v6._13_3_ = v62;
          v18 = v17;
          v121 = SUB74((v57 as [u8; 7]) >> 0x18,0);
          v120 = CONCAT71(v57,v56) as u32;
          v125 = SUB167(v6._0_16_,9);
          v9._8_8_ = v64;
          v9._0_8_ = v63;
          v127 = (v64 >> 8) as [u8; 7];
          v126 = SUB169(v9._0_16_,0);
          v129 = (v65 >> 8) as [u8; 7];
          v128 = v65 as u8;
          __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1S_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEINtNtB3e_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertB3P_(&mut v21,a1 as i64 + 0x1c8,&mut v18,&mut v24);
          if v21 != -1 {
            if v138 != core::ptr::null_mut__ {
              v39 = v138;
              v47 = v137;
              loop {
                v35 = *v47;
                *((v35 + 0x58) as *mut u8) = 1;
                LOAcquire();
                v1 = *((v35 + 0x38) as *mut u8);
                *((v35 + 0x38) as *mut u8) = 0x1;
                LORelease();
                if v1 == b'\0' {
                  v46 = *((v35 + 0x28) as *mut i64);
                  *((v35 + 0x28) as *mut u64) = 0;
                  *((v35 + 0x38) as *mut u8) = v48;
                  if v46 != 0 {
                    (**((v46 + 8) as *mut *mut *const ()))(*((v35 + 0x30) as *mut u64));
                  }
                }
                LOAcquire();
                v1 = *((v35 + 0x50) as *mut u8);
                *((v35 + 0x50) as *mut u8) = 0x1;
                LORelease();
                if v1 != b'\0' { // branch-flip
                  v35 = *(*v47 as *mut i64);
                  *(*v47 as *mut i64) = v35 + -1;
                  LORelease();
                }
                else {
                  v46 = *((v35 + 0x40) as *mut i64);
                  *((v35 + 0x40) as *mut u64) = 0;
                  if v46 != 0 {
                    (**((v46 + 0x18) as *mut *mut *const ()))(*((v35 + 0x48) as *mut u64));
                  }
                  *((v35 + 0x50) as *mut u8) = v48;
                  v35 = *(*v47 as *mut i64);
                  *(*v47 as *mut i64) = v35 + -1;
                  LORelease();
                }
                if v35 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEE9drop_slowB2a_(v47);
                }
                v47 = &mut v47[1];
                v39 = (v39 as i64 + -1) as *mut u64;
                if !(v39 != core::ptr::null_mut__) {
                  break;
                }
              }
            }
            if v21 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v21 << 3,8);
            }
          }
          v32 = **((v25 + 0x1528) as *mut *mut u64);
          **((v25 + 0x1528) as *mut *mut u64) = v32 + 1;
          if 0xffffffffffffffff <= v32 {
            (*(SoftwareBreakpoint(1,0x1013bc608) as *mut *const ()))();
            return;
          }
          v41 = *((v25 + 0x1528) as *mut u64);
          memcpy(v27,a2,0x2848);
          v86 = CONCAT71(v57,v56);
          v87 = CONCAT71(v59,v58);
          v88 = CONCAT35(v62,CONCAT41(v61,v60));
          v85 = v17;
          v89 = v63;
          v90 = v64;
          v91 = v65;
          memcpy(v28,v20,0x1420);
          v46 = a5[1];
          v35 = a5[2];
          if (v35 != -1 && (v33 = *((v35 + 8) as *mut i64), *((v35 + 8) as *mut i64) = v33 + 1, v33 < 0)) {
            (*(SoftwareBreakpoint(1,0x1013bc608) as *mut *const ()))();
            return;
          }
          v33 = *a5;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v29,v33,0x109597610);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v40 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xc5e0,8) as *mut ();
          if v40 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1013bc5ec */ panic!("kuna: unstructured goto to label_1013bc5ec");
          }
          memcpy(v40,v27,0x3c68);
          *((v40 as i64 + 0x3c68) as *mut i64) = v25;
          *((v40 as i64 + 0x3c70) as *mut u64) = v70._0_8_;
          *((v40 as i64 + 0x3c78) as *mut u64) = v70._8_8_;
          *((v40 as i64 + 0x3c80) as *mut u64) = v71._0_8_;
          *((v40 as i64 + 0x3c88) as *mut u64) = v71._8_8_;
          *((v40 as i64 + 0x3c90) as *mut u64) = v72;
          v51 = a3[1];
          v53 = a3[2];
          v54 = a3[3];
          *((v40 as i64 + 0x3c98) as *mut i64) = *a3;
          *((v40 as i64 + 0x3ca0) as *mut i64) = v51;
          *((v40 as i64 + 0x3ca8) as *mut i64) = v53;
          *((v40 as i64 + 0x3cb0) as *mut i64) = v54;
          *((v40 as i64 + 0x3cb8) as *mut i64) = a3[4];
          v52 = *(&mut a4[8] as *mut u64);
          *((v40 as i64 + 0x3cc0) as *mut u64) = *(a4 as *mut u64);
          *((v40 as i64 + 0x3cc8) as *mut u64) = v52;
          *((v40 as i64 + 0x3cd0) as *mut u64) = *(&mut a4[0x10] as *mut u64);
          *((v40 as i64 + 0x3d08) as *mut u64) = v91;
          *((v40 as i64 + 0x3ce8) as *mut u64) = v87;
          *((v40 as i64 + 0x3cf0) as *mut u64) = v88;
          *((v40 as i64 + 0x3cf8) as *mut u64) = v89;
          *((v40 as i64 + 0x3d00) as *mut u64) = v90;
          *((v40 as i64 + 0x3cd8) as *mut u64) = v85;
          *((v40 as i64 + 0x3ce0) as *mut u64) = v86;
          *((v40 as i64 + 0x3d18) as *mut u8) = v16 as u8;
          *((v40 as i64 + 0x3d10) as *mut u64) = v55;
          *((v40 as i64 + 0x3d19) as *mut u64) = v74;
          *((v40 as i64 + 0x3d21) as *mut *mut u64) = v75;
          *((v40 as i64 + 0x3d29) as *mut u64) = v76;
          *((v40 as i64 + 0x3d31) as *mut u64) = v77;
          *((v40 as i64 + 0x3d39) as *mut u64) = v78;
          *((v40 as i64 + 0x3d41) as *mut u64) = CONCAT17(v80,v79);
          *((v40 as i64 + 0x3d48) as *mut u64) = CONCAT71(v81,v80);
          *((v40 as i64 + 0x3d50) as *mut u64) = v41;
          *((v40 as i64 + 0x3d58) as *mut i64) = v46;
          *((v40 as i64 + 0x3d60) as *mut i64) = v35;
          v35 = a5[4];
          *((v40 as i64 + 0x3d68) as *mut i64) = a5[3];
          *((v40 as i64 + 0x3d70) as *mut i64) = v35;
          *((v40 as i64 + 0x3d78) as *mut u64) = v29;
          *((v40 as i64 + 0x3d80) as *mut u64) = v93;
          *((v40 as i64 + 0x3d88) as *mut u64) = v94;
          *((v40 as i64 + 0x3d90) as *mut u64) = v95;
          *((v40 as i64 + 0x3dd8) as *mut u64) = v101;
          *((v40 as i64 + 0x3db8) as *mut [u8; 16]) = v98._0_16_;
          *((v40 as i64 + 0x3dc8) as *mut u64) = v99;
          *((v40 as i64 + 0x3dd0) as *mut u64) = v100;
          *((v40 as i64 + 0x3d98) as *mut [u8; 16]) = v96._0_16_;
          *((v40 as i64 + 0x3da8) as *mut [u8; 16]) = v97._0_16_;
          *((v40 as i64 + 0xc5d8) as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v39 != core::ptr::null_mut__ {
            *v39 = v40 as u64;
            v39[1] = 0x109593838;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&mut v18,v33 + 0x298,v39,0x109593798,0x109597610);
            __RNvMs4_NtCshe69um9x0vu_9scheduler8executorINtB5_4TaskuE6detachCsaMBZRxWanwt_11local_turns(&mut v18);
            __RNvNtCsaMBZRxWanwt_11local_turns9subagents18stop_response_task(a0,v22,a5);
            if v19[0] == 0x7 {
              (**((v66 + 0x20) as *mut *mut *const ()))(v69,v67,v68);
              return;
            }
            return;
          }
          /* kuna: unstructured goto to label_1013bc5f8 */ panic!("kuna: unstructured goto to label_1013bc5f8");
        }
        v32 = v18;
        v84 = SUB43(v121,1);
        v83._0_3_ = (v120 >> 8) as [u8; 3];
        v83._3_1_ = v121 as u8;
        v35 = CONCAT71(v125,v124);
        v13._9_7_ = v127;
        v13._0_9_ = v126;
        v82 = CONCAT71(v129,v128);
        v14 = CONCAT71(v131,v130) as *mut i64;
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v18,a2);
        __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v25,a2 as i64 + 0x1420);
        v46 = *((a2 as i64 + 0x2840) as *mut i64);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
        if v36 != core::ptr::null_mut__ { // branch-flip
          __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v26);
          v24 = 0;
          v10._8_8_ = v111;
          v10._0_8_ = v110;
          *(v36[4] as *mut u64) = CONCAT17(v106,v105);
          *((v36[4] as i64 + 8) as *mut u64) = v107;
          *(v36[5] as *mut u64) = v108;
          *((v36[5] as i64 + 8) as *mut u64) = v109;
          v36[6] = v10._0_16_;
          v15._8_8_ = 0;
          v15._0_8_ = v26 as u64;
          v36[2] = v5._0_16_;
          *(v36[3] as *mut u64) = v102;
          *((v36[3] as i64 + 8) as *mut u64) = CONCAT17(v104,v103);
          v50._8_8_ = 1;
          v50._0_8_ = 1;
          *v36 = v50._0_16_;
          v36[1] = v15._0_16_ << 0x40;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
          v34 = v36;
          if v39 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1013bc654 */ panic!("kuna: unstructured goto to label_1013bc654");
          }
          v37 = (*dat_1099fcff8)() as *mut i64;
          if *(&mut v37[2] as *mut u8) != 0x1 { // branch-flip
            v49._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
            v51 = SUB168(v49._0_16_,8);
            v33 = SUB168(v49._0_16_,0);
            v37[1] = v51;
            *(&mut v37[2] as *mut u8) = 1;
            v47 = v37;
          }
          else {
            v33 = *v37;
            v51 = v37[1];
          }
          v49._0_16_ = dat_109593888;
          v41 = dat_109593880;
          v116 = ((dat_109593878 as u64) >> 8) as [u8; 7];
          v115 = dat_109593878 as u8;
          v117 = dat_109593880;
          *v39 = 1;
          v39[1] = 1;
          v11[0xf] = v115;
          v11._0_15_ = v114._0_15_;
          *((v39 as i64 + 0x79) as *mut u64) = v112;
          *((v39 as i64 + 0x81) as *mut u64) = v113;
          *((v39 as i64 + 0x39) as *mut u64) = v102;
          *((v39 as i64 + 0x41) as *mut u64) = CONCAT17(v104,v103);
          *((v39 as i64 + 0x49) as *mut u64) = CONCAT17(v106,v105);
          *((v39 as i64 + 0x51) as *mut u64) = v107;
          *((v39 as i64 + 0x59) as *mut u64) = v108;
          *((v39 as i64 + 0x61) as *mut u64) = v109;
          *((v39 as i64 + 0x69) as *mut u64) = v110;
          *((v39 as i64 + 0x71) as *mut u64) = v111;
          *((v39 as i64 + 0x19) as *mut u64) = v24;
          *((v39 as i64 + 0x21) as *mut *mut u64) = v26;
          *((v39 as i64 + 0x29) as *mut [u8; 16]) = v5._0_16_;
          *v37 = v33 + 1;
          v119._0_15_ = SUB1615(v49._0_16_,1);
          v118 = SUB161(v49._0_16_,0);
          v39[2] = 0;
          *(&mut v39[3] as *mut u8) = 0xff;
          *(&mut v39[0x15] as *mut [u8; 16]) = v49._0_16_;
          *((v39 as i64 + 0x89) as *mut [u8; 16]) = v11._0_16_;
          v12._7_8_ = v41;
          v12._0_7_ = v116;
          v12[0xf] = v118;
          *((v39 as i64 + 0x99) as *mut [u8; 16]) = v12._0_16_;
          v39[0x17] = v33;
          v39[0x18] = v51;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut u64;
          if v38 != core::ptr::null_mut__ {
            __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v26);
            v24 = 0;
            v38[8] = CONCAT17(v106,v105);
            v38[9] = v107;
            v38[10] = v108;
            v38[0xb] = v109;
            v38[0xc] = v110;
            v38[0xd] = v111;
            v38[4] = v5._0_8_;
            v38[5] = v5._8_8_;
            v38[6] = v102;
            v38[7] = CONCAT17(v104,v103);
            v38[0xe] = v112;
            *v38 = 1;
            v38[1] = 1;
            v38[2] = 0;
            v38[3] = v26 as u64;
            memcpy(&mut v24,&mut v18,0x2840);
            v47 = *v14 as *mut i64;
            v42 = v14[1];
            v43 = v42 & v132;
            v33 = *((v47 as i64 + v43) as *mut i64);
            v44 = CONCAT17(-(v33 < 0),CONCAT16(-((((v33 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v33 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v33 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v33 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v33 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v33 as u64) >> 8) as u8) < b'\0'),-((v33 as u8) < b'\0'))))))));
            if v44 == 0 {
              v33 = 8;
              loop {
                v43 = v43 + v33 & v42;
                v51 = *((v47 as i64 + v43) as *mut i64);
                v44 = CONCAT17(-(v51 < 0),CONCAT16(-((((v51 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v51 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v51 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v51 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v51 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v51 as u64) >> 8) as u8) < b'\0'),-((v51 as u8) < b'\0'))))))));
                v33 += 8;
                if !(v44 == 0) {
                  break;
                }
              }
            }
            v44 = (v44 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v44 & 0x5555555555555555) << 1;
            v44 = (v44 & 0xcccccccccccccccc) >> 2 | (v44 & 0x3333333333333333) << 2;
            v44 = (v44 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v44 & 0xf0f0f0f0f0f0f0f) << 4;
            v44 = (v44 & 0xff00ff00ff00ff00) >> 8 | (v44 & 0xff00ff00ff00ff) << 8;
            v44 = (v44 & 0xffff0000ffff0000) >> 0x10 | (v44 & 0xffff0000ffff) << 0x10;
            v43 = v43 + ((LZCOUNT(v44 >> 0x20 | v44 << 0x20) as u64) >> 3) & v42;
            v44 = *((v47 as i64 + v43) as *mut u8) as u64;
            if b'\0' <= *((v47 as i64 + v43) as *mut u8) {
              v33 = *v47;
              v43 = CONCAT17(-(v33 < 0),CONCAT16(-((((v33 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v33 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v33 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v33 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v33 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v33 as u64) >> 8) as u8) < b'\0'),-((v33 as u8) < b'\0'))))))));
              v43 = (v43 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v43 & 0x5555555555555555) << 1;
              v43 = (v43 & 0xcccccccccccccccc) >> 2 | (v43 & 0x3333333333333333) << 2;
              v43 = (v43 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v43 & 0xf0f0f0f0f0f0f0f) << 4;
              v43 = (v43 & 0xff00ff00ff00ff00) >> 8 | (v43 & 0xff00ff00ff00ff) << 8;
              v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
              v43 = (LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3;
              v44 = *((v47 as i64 + v43) as *mut u8) as u64;
            }
            v2 = (v132 >> 0x38) as u8;
            *((v47 as i64 + v43) as *mut u8) = v2 >> 1;
            *((v47 as i64 + (v43 - 8 & v42) + 8) as *mut u8) = v2 >> 1;
            v14[2] = v14[2] - (v44 & 1);
            v47[v43 * -0x515 + -0x515] = v32;
            *(&mut v47[v43 * -0x515 + -0x514] as *mut u8) = v1;
            *((v47 as i64 + v43 * -0x28a8 + -0x289f) as *mut u32) = v83;
            *((v47 as i64 + v43 * -0x28a8 + -0x289c) as *mut u32) = CONCAT31(v84,v83._3_1_);
            v47[v43 * -0x515 + -0x513] = CONCAT71(v123,v122);
            v47[v43 * -0x515 + -0x512] = v35;
            v47[v43 * -0x515 + -0x511] = v13._0_8_;
            v47[v43 * -0x515 + -0x510] = v13._8_8_;
            v47[v43 * -0x515 + -0x50f] = v82;
            memcpy(&mut v47[v43 * -0x515 + -0x50e],&mut v24,0x2840);
            v47[v43 * -0x515 + -6] = v46;
            *(&mut v47[v43 * -0x515 + -5] as *mut u8) = 0xff;
            v47[v43 * -0x515 + -3] = v36 as i64;
            v47[v43 * -0x515 + -2] = v39 as i64;
            v47[v43 * -0x515 + -1] = v38 as i64;
            v14[3] = v14[3] + 1;
            /* kuna: unstructured goto to label_1013bc1f0 */ panic!("kuna: unstructured goto to label_1013bc1f0");
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1013bc654:
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
        /* kuna: unstructured goto to label_1013bc66c */ panic!("kuna: unstructured goto to label_1013bc66c");
      }
      v41 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsaMBZRxWanwt_11local_turns(_the_attached_subagent_s_root_is_not_registered_in_this_processthe_attached_subagent_s_previous_settlement_is_still_being_persistedFailed_to_load_an_active_subagent_refusaltransportlanguage_model_,0x3e);
      *(a0 as *mut u8) = 1;
      *(&mut a0[4] as *mut u64) = v41;
      if v19[0] == 0x7 {
        (**((v66 + 0x20) as *mut *mut *const ()))(v69,v67,v68);
      }
    }
    else {
      v31 = 0;
      if *((a1 as i64 + 0x180) as *mut i64) != 0 {
        v42 = v64 ^ (v63 * 0x517cc1b727220a95 >> 0x3b | v63 * 0x2f9836e4e44152a0);
        v42 = v17 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
        v42 = v56 as u64 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
        if v56 != 1 { // branch-flip
          v42 = (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0) ^ 0x14;
          v42 = CONCAT17(v58,v57) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
          v43 = CONCAT17(v60,v59) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
          v42 = v61 as u64;
        }
        else {
          v43 = CONCAT17(v58,v57) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
          v42 = CONCAT17(v60,v59);
        }
        v42 ^= v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0;
        v42 = v65 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
        v31 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(a1 as i64 + 0x168,v42 * 0x517cc1b727220a95,&mut v17) != 0;
      }
      if ((v31 || (v19[0] != b'\0')) || (__RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread28has_unanswered_agent_message(a2 as i64 + 0x1420) != 0)) {
        /* kuna: unstructured goto to label_1013bbab8 */ panic!("kuna: unstructured goto to label_1013bbab8");
      }
      *a0 = 0x100;
    }
  }
  else {
    v42 = v64 ^ (v63 * 0x517cc1b727220a95 >> 0x3b | v63 * 0x2f9836e4e44152a0);
    v42 = v17 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    v42 = v56 as u64 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    if v56 != 1 { // branch-flip
      v42 = (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0) ^ 0x14;
      v42 = CONCAT17(v58,v57) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v43 = CONCAT17(v60,v59) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = v61 as u64;
    }
    else {
      v43 = CONCAT17(v58,v57) ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
      v42 = CONCAT17(v60,v59);
    }
    v42 ^= v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0;
    v42 = v65 ^ (v42 * 0x517cc1b727220a95 >> 0x3b | v42 * 0x2f9836e4e44152a0);
    v45 = a4;
    if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(a1 as i64 + 0x1a8,v42 * 0x517cc1b727220a95,&mut v17) == 0 {
      /* kuna: unstructured goto to label_1013bba78 */ panic!("kuna: unstructured goto to label_1013bba78");
    }
// label_1013bc66c:
    v41 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsaMBZRxWanwt_11local_turns(_the_attached_subagent_s_previous_settlement_is_still_being_persistedFailed_to_load_an_active_subagent_refusaltransportlanguage_model_,0x44);
    *(a0 as *mut u8) = 1;
    *(&mut a0[4] as *mut u64) = v41;
    a4 = v45;
    a3 = v47;
  }
  *((v34[5] as i64 + 8) as *mut u8) = 1;
  LOAcquire();
  v1 = *(((v34[3] as i64 + 8) as *mut u64) as *mut u8);
  *(((v34[3] as i64 + 8) as *mut u64) as *mut u8) = 0x1;
  LORelease();
  if v1 == b'\0' {
    v32 = *((v34[2] as i64 + 8) as *mut u64);
    v42 = *(v34[3] as *mut u64);
    *((v34[2] as i64 + 8) as *mut u64) = 0;
    *((v34[3] as i64 + 8) as *mut u8) = v48;
    if v32 != 0 {
      (**((v32 + 0x18) as *mut *mut *const ()))(v42);
    }
  }
  LOAcquire();
  v1 = v34[5][0];
  v34[5][0] = 1;
  LORelease();
  if v1 == b'\0' {
    v32 = *(v34[4] as *mut u64);
    v42 = *((v34[4] as i64 + 8) as *mut u64);
    *(v34[4] as *mut u64) = 0;
    v34[5][0] = v48;
    if v32 != 0 {
      (**((v32 + 8) as *mut *mut *const ()))(v42);
    }
  }
  v32 = *(*v22 as *mut u64);
  *(*v22 as *mut u64) = v32 - 1;
  LORelease();
  if v32 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEE9drop_slowB2a_(&mut v22);
  }
  v34 = v30;
  *((v30[5] as i64 + 8) as *mut u8) = 1;
  LOAcquire();
  v1 = *(((v30[3] as i64 + 8) as *mut u64) as *mut u8);
  *(((v30[3] as i64 + 8) as *mut u64) as *mut u8) = 0x1;
  LORelease();
  if v1 == b'\0' {
    v32 = *((v30[2] as i64 + 8) as *mut u64);
    v42 = *(v30[3] as *mut u64);
    *((v30[2] as i64 + 8) as *mut u64) = 0;
    *((v30[3] as i64 + 8) as *mut u8) = v48;
    if v32 != 0 {
      (**((v32 + 8) as *mut *mut *const ()))(v42);
    }
  }
  LOAcquire();
  v1 = v34[5][0];
  v34[5][0] = 1;
  LORelease();
  if v1 != b'\0' { // branch-flip
    v32 = *(*v30 as *mut u64);
    *(*v30 as *mut u64) = v32 - 1;
    LORelease();
  }
  else {
    v32 = *(v34[4] as *mut u64);
    v42 = *((v34[4] as i64 + 8) as *mut u64);
    *(v34[4] as *mut u64) = 0;
    if v32 != 0 {
      (**((v32 + 0x18) as *mut *mut *const ()))(v42);
    }
    v34[5][0] = v48;
    v32 = *(*v30 as *mut u64);
    *(*v30 as *mut u64) = v32 - 1;
    LORelease();
  }
  if v32 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEE9drop_slowB2a_(&mut v30);
  }
// label_1013bb974:
  if *(a4 as *mut i64) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(&mut a4[8] as *mut u64),*(a4 as *mut i64),1);
  }
  if *a3 == 3 {
    (**((a3[1] + 0x20) as *mut *mut *const ()))(a3[4],a3[2],a3[3]);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a2);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a2 as i64 + 0x1420);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bc6f8; symbol: __RNvMs_NtCsaMBZRxWanwt_11local_turns9subagentsNtB4_24SubagentExecutionContext13resolve_model
// Demangled: <local_turns::subagents::SubagentExecutionContext>::resolve_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCsaMBZRxWanwt_11local_turns9subagentsNtB4_24SubagentExecutionContext13resolve_model(mut a0: *mut u64, mut a1: i64, mut a2: u64, mut a3: i64) // return-dupe
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x368 | stack - 0x370 | x1:x0
  let mut v2: [u8; 16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x338 | stack - 0x340 | stack - 0x360 | x8
  let mut v3: [u8; 16]; // q1 | stack - 0x1a8 | stack - 0x328 | stack - 0x350 | x8
  let mut v4: u64; // d0 | stack - 0x1c0 | stack - 0x340 | x8
  let mut v5: u64; // d0 | stack - 0x1c0 | stack - 0x340 | x8
  let mut v6: u64; // d0 | stack - 0x1c0 | stack - 0x340 | x8
  let mut v7: [*mut i64; 3]; // stack - 0x1d8 | x8
  let mut v8: [*mut i64; 2]; // stack - 0x208 | x8
  let mut v9: [*mut i64; 2]; // stack - 0x1f8 | x8
  let mut v10: [*mut i64; 2]; // stack - 0x1e8 | x8
  let mut v11: i64; // tmp_ldxn | x0 | x21 | x8 | x9
  let mut v12: i64; // q0 | stack - 0x1b8 | stack - 0x338
  let mut v13: u64; // d1 | stack - 0x1b0 | stack - 0x330
  let mut v14: u64; // q1 | stack - 0x1a8 | stack - 0x328
  let mut v15: i64; // d0 | q0 | stack - 0x1b8 | stack - 0x338 | stack - 0x370 | x9
  let mut v16: u64; // d1 | q0 | stack - 0x1b0 | stack - 0x330 | stack - 0x368
  let mut v17: u64; // q1 | stack - 0x1a8 | stack - 0x328
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(&mut v5,a2);
  if v5 != 0 { // branch-flip
    v6 = v5;
    v12 = v15;
    v13 = v16;
    v14 = v17;
    v4 = v5;
  }
  else {
    v11 = *((a1 + 0x1420) as *mut i64);
    __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector17default_model_key(&mut v6,*((v11 + 0x1508) as *mut i64) + (*((*((v11 + 0x1510) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*((v11 + 0x1510) as *mut i64),v11 + 0x14c8,a3);
    v4 = v6;
  }
  if v4 == 0 {
    *a0 = 2;
    return;
  }
  v2._8_8_ = v12;
  v2._0_8_ = v6;
  v3._8_8_ = v14;
  v3._0_8_ = v13 as *mut i64;
  v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*((*((a1 + 0x1420) as *mut i64) + 0x14c8) as *mut u32),*((*((a1 + 0x1420) as *mut i64) + 0x14cc) as *mut u32));
  v11 = SUB168(v1._0_16_,0);
  if (v11 == 0 || ((**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v5), v15 != -0x4bf75b26fbd50ca1 || v5 != 0x7e7e69e1564a67fc)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107d836bd,4,0x107d836c1,0x33,0x109593720); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13resolve_model(&mut v5,v11,v2,a3);
  if 2 <= v5 {
    *a0 = 2;
    v11 = *(v2._0_8_ as *mut i64);
    *(v2._0_8_ as *mut i64) = v11 + -1;
    LORelease();
    /* kuna: unstructured goto to label_1013bc970 */ panic!("kuna: unstructured goto to label_1013bc970");
  }
  memcpy(&mut v6,&mut v5,0x178);
  __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry10client_for(&mut v5,v11,&mut v6,a3);
  if v5 == 0xffffffffffffffff {
    memcpy(a0,&mut v6,0x178);
    v1._8_8_ = v16;
    v1._0_8_ = v15;
    *(&mut a0[0x2f] as *mut [u8; 16]) = v1._0_16_;
    v11 = *(v2._0_8_ as *mut i64);
    *(v2._0_8_ as *mut i64) = v11 + -1;
    LORelease();
    /* kuna: unstructured goto to label_1013bc970 */ panic!("kuna: unstructured goto to label_1013bc970");
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs275vtTs9oZI_19language_model_core28LanguageModelCompletionErrorECsaMBZRxWanwt_11local_turns(&mut v5);
  *a0 = 2;
  v11 = *v8[0];
  *v8[0] = v11 + -1;
  LORelease();
  if v11 != 1 { // branch-flip
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if v11 != 1 {
      /* kuna: unstructured goto to label_1013bc82c */ panic!("kuna: unstructured goto to label_1013bc82c");
    }
// label_1013bc998:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
    v11 = *v10[0];
    *v10[0] = v11 + -1;
    LORelease();
    if v11 == 1 {
      /* kuna: unstructured goto to label_1013bc9b4 */ panic!("kuna: unstructured goto to label_1013bc9b4");
    }
// label_1013bc83c:
    v11 = *v7[0];
    *v7[0] = v11 + -1;
    LORelease();
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if v11 == 1 {
      /* kuna: unstructured goto to label_1013bc998 */ panic!("kuna: unstructured goto to label_1013bc998");
    }
// label_1013bc82c:
    v11 = *v10[0];
    *v10[0] = v11 + -1;
    LORelease();
    if v11 != 1 {
      /* kuna: unstructured goto to label_1013bc83c */ panic!("kuna: unstructured goto to label_1013bc83c");
    }
// label_1013bc9b4:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v10);
    v11 = *v7[0];
    *v7[0] = v11 + -1;
    LORelease();
  }
  if v11 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v7);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(&mut v6);
  v11 = *(v2._0_8_ as *mut i64);
  *(v2._0_8_ as *mut i64) = v11 + -1;
  LORelease();
// label_1013bc970:
  if v11 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2);
  }
  v11 = *v3._0_8_;
  *v3._0_8_ = v11 + -1;
  LORelease();
  if v11 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v3);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bc9f8; symbol: __RNvMs_NtCsaMBZRxWanwt_11local_turns9subagentsNtB4_24SubagentExecutionContext25system_prompt_preparation
// Demangled: <local_turns::subagents::SubagentExecutionContext>::system_prompt_preparation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCsaMBZRxWanwt_11local_turns9subagentsNtB4_24SubagentExecutionContext25system_prompt_preparation(mut a0: *mut u64, mut a1: i64, mut a2: *mut (), mut a3: u64)
{
  let mut v1: u64; // d2 | stack - 0x58 | stack - 0xd8 | x22
  let mut v2: u64; // d2 | stack - 0x148
  let mut v3: u64; // stack - 0x58 | x20 | x22
  let mut v4: i64; // x8
  let mut v5: u64; // q3 | stack - 0x58 | stack - 0xc0 | x20
  let mut v6: u64; // q2 | stack - 0x140
  let mut v7: u64; // d0 | stack - 0x138
  let mut v8: u64; // q0 | stack - 0x130
  let mut v9: u64; // d0 | stack - 0x128
  let mut v10: u64; // q0 | stack - 0x120
  let mut v11: u64; // d2 | stack - 0x118
  let mut v12: u64; // q2 | stack - 0x110
  let mut v13: u64; // d2 | stack - 0x108
  let mut v14: u64; // q2 | stack - 0x100
  let mut v15: u64; // d0 | stack - 0xf8
  let mut v16: u64; // q0 | stack - 0xf0
  let mut v17: u64; // d0 | stack - 0xe8
  let mut v18: u64; // q0 | stack - 0xe0
  let mut v19: i64; // stack - 0xd8 | x1
  let mut v20: u64; // stack - 0xd0
  let mut v21: i64; // stack - 0xc0 | x1
  let mut v22: u64; // stack - 0xb8
  let mut v23: u64; // d2 | stack - 0xa8
  let mut v24: u64; // q2 | stack - 0xa0
  let mut v25: u16; // stack - 0x98
  let mut v26: [u8; 6]; // stack - 0x96
  let mut v27: u64; // q0 | stack - 0x90
  let mut v28: u64; // stack - 0x88 | x8
  let mut v29: [u8; 16]; // d0 | d3 | q0 | q2 | stack - 0x50 | stack - 0x80 | stack - 0xc8 | stack - 0xd0
  let mut v30: [u8; 16]; // d1 | q0 | q1 | stack - 0x50 | stack - 0x70
  let mut v31: [u8; 16]; // q0 | stack - 0x50 | stack - 0x70 | stack - 0x80
  
  __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25system_prompt_preparation(&mut v2,*((a1 + 0x1420) as *mut i64) + 0x10,a3);
  v25 = 0x100;
  if *((a2 as i64 + 0x30) as *mut i64) != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,(a2 as i64 + 0x30) as *mut i64);
    v4 = *((a2 as i64 + 0x48) as *mut i64);
    v1 = v3;
    v29._0_16_ = v31._0_16_;
  }
  else {
    v4 = *((a2 as i64 + 0x48) as *mut i64);
    v1 = 0xffffffffffffffff;
  }
  if v4 != -1 { // branch-flip
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,a2 as i64 + 0x48);
    v30._0_16_ = v31._0_16_;
    v5 = v3;
  }
  else {
    v5 = 0xffffffffffffffff;
  }
  if v19 != -2 {
    if (v19 != -1 && (v19 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20,v19,1);
    }
    if (v21 != -1 && (v21 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v21,1);
    }
  }
  a0[0x14] = v23;
  a0[0x15] = v24;
  a0[0x16] = CONCAT62(v26,v25);
  a0[0x17] = v27;
  a0[4] = v9;
  a0[5] = v10;
  a0[6] = v11;
  a0[7] = v12;
  a0[8] = v13;
  a0[9] = v14;
  a0[10] = v15;
  a0[0xb] = v16;
  *a0 = v2;
  a0[1] = v6;
  a0[2] = v7;
  a0[3] = v8;
  a0[0xc] = v17;
  a0[0xd] = v18;
  a0[0xe] = v1;
  a0[0xf] = v29._0_8_;
  a0[0x18] = v28;
  a0[0x10] = v29._8_8_;
  a0[0x11] = v5;
  a0[0x12] = v30._0_8_;
  a0[0x13] = v30._8_8_;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bcce0; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents15defer_root_wake
// Demangled: local_turns::subagents::defer_root_wake
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents15defer_root_wake(mut a0: i64, mut a1: *mut u64)
{
  let mut v1: u64; // d0 | stack - 0x90
  let mut v2: [u32; 2]; // stack - 0x60
  let mut v3: i64; // tmp_ldxn | x8 | x9
  let mut v4: u64; // x20
  let mut v5: u64; // q0 | stack - 0x88
  let mut v6: [u8; 16]; // q1 | stack - 0x80
  let mut v7: [u8; 16]; // q0 | stack - 0x70
  let mut v8: *mut u64; // stack - 0x58 | x0
  let mut v9: u64; // stack - 0x50
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v1);
  v4 = *a1;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
  if v8 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v8 = v1;
  v8[1] = v5;
  *(&mut v8[2] as *mut [u8; 16]) = v6._0_16_;
  *(&mut v8[4] as *mut [u8; 16]) = v7._0_16_;
  v9 = 0x109597640;
  v2[0] = 4;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v4,v2);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(a0);
  v3 = **((a0 + 0x1420) as *mut *mut i64) + -1;
  **((a0 + 0x1420) as *mut *mut i64) = v3;
  if v3 != 0 { // branch-flip
    v3 = **((a0 + 0x1428) as *mut *mut i64);
    **((a0 + 0x1428) as *mut *mut i64) = v3 + -1;
    LORelease();
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(a0 + 0x1420);
    v3 = **((a0 + 0x1428) as *mut *mut i64);
    **((a0 + 0x1428) as *mut *mut i64) = v3 + -1;
    LORelease();
  }
  if v3 != 1 { // branch-flip
    v3 = **((a0 + 0x1438) as *mut *mut i64);
    **((a0 + 0x1438) as *mut *mut i64) = v3 + -1;
    LORelease();
  }
  else {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1428);
    v3 = **((a0 + 0x1438) as *mut *mut i64);
    **((a0 + 0x1438) as *mut *mut i64) = v3 + -1;
    LORelease();
  }
  if v3 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(a0 + 0x1438);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bce04; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents18register_root_turn
// Demangled: local_turns::subagents::register_root_turn
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents18register_root_turn(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut [u8; 16], mut a3: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x3d20 | stack - 0x5178
  let mut v2: [u8; 16]; // q0 | stack - 0x5178
  let mut v3: [u8; 16]; // q1 | stack - 0x28c0 | stack - 0x3d30
  let mut v4: u32; // stack - 0x5170 | w24
  let mut v5: u32; // stack - 0x516c | w25
  let mut v6: *mut u8; // stack - 0x5168 | x26
  let mut v7: *mut i64; // q0 | stack - 0x3d48 | stack - 0x65f8 | x8
  let mut v8: u64; // stack - 0x3d40 | stack - 0x6608 | x8
  let mut v9: *mut i64; // stack - 0x3d38 | x27
  let mut v10: u64; // stack - 0x3d30 | x20
  let mut v11: *mut *mut u8; // stack - 0x5170 | w24 | w25 | x8
  let mut v12: [u8; 1424]; // stack - 0x65f0
  let mut v13: [u8; 8]; // stack - 0x51a0
  let mut v14: *mut u8; // stack - 0x3d10 | x25
  let mut v15: u64; // d1 | stack - 0x1490
  let mut v16: *mut u64; // d0 | stack - 0x3d50 | stack - 0x6600 | x8 | x9
  let mut v17: i64; // stack - 0x28f0 | x1 | x8
  let mut v18: [u8; 16]; // q0 | stack - 0x28d0 | stack - 0x3d40
  let mut v19: [u8; 16]; // q1 | stack - 0x28c0 | stack - 0x3d30 | x8
  let mut v20: [u8; 5152]; // stack - 0x28b0
  let mut v21: i64; // tmp_ldxn | x8
  let mut v22: u8; // stack - 0x51a8 | w0
  let mut v23: *mut u64; // x0 | x22
  let mut v24: *mut u64; // x0 | x23
  let mut v25: u64; // x8 | x9
  let mut v26: *mut u64; // x0 | x21
  let mut v27: *mut u64; // d0 | stack - 0x3d50 | stack - 0x51d0 | stack - 0x6600 | x23 | x8
  let mut v28: u64; // stack - 0x6060
  let mut v29: *mut u64; // stack - 0x51d0 | x23
  let mut v30: [u8; 16]; // q0 | stack - 0x51c8
  let mut v31: [u8; 16]; // q1 | stack - 0x51b8
  let mut v32: u8; // stack - 0x51a8 | w0
  let mut v33: i64; // stack - 0x5198 | x0
  let mut v34: *mut u64; // d0 | stack - 0x5160 | stack - 0x5180
  let mut v35: u64; // q0 | stack - 0x5158 | stack - 0x5178
  let mut v36: *mut u8; // stack - 0x5168 | x22 | x26
  let mut v37: *mut u64; // d0 | stack - 0x5160 | x8
  let mut v38: u64; // q0 | stack - 0x5158
  let mut v39: *mut i64; // q0 | stack - 0x28d0 | stack - 0x3d48 | stack - 0x65f8 | x8
  let mut v40: u64; // stack - 0x3d40 | stack - 0x6608 | x8
  let mut v41: *mut i64; // stack - 0x3d38 | x27
  let mut v42: u64; // stack - 0x3d30 | x20
  let mut v43: u8; // stack - 0x3d28 | w23
  let mut v44: *mut u64; // stack - 0x3d08 | x0 | x21
  let mut v45: *mut i32; // stack - 0x28e8 | x8
  let mut v46: i64; // stack - 0x28e0 | x8
  let mut v47: *mut *mut u64; // stack - 0x28d8 | x22 | x28
  let mut v48: u64; // q1 | stack - 0x1488 | x8
  let mut v49: u64; // d2 | stack - 0x1480
  let mut v50: u64; // q2 | stack - 0x1478
  let mut v51: [u8; 16]; // q0 | stack - 0x1470 | stack - 0x28d0
  let mut v52: [u8; 16]; // d1 | q1 | stack - 0x1460 | stack - 0x28c0
  
  v28 = 0;
  v27 = *a1 as *mut u64;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v11,&mut v27[2]);
  v25 = *v27;
  *v27 = v25 + 1;
  if 0xffffffffffffffff <= v25 {
    (*(SoftwareBreakpoint(1,0x1013bd300) as *mut *const ()))(); // jump-as-call, return-dupe
    return;
  }
  v22 = __RNvCse8sEpx4w0MC_14delta_settings19subagent_delegation(a3);
  memcpy(v12,&mut v11,0x1420);
  v30._0_16_ = *a2;
  v31._0_16_ = a2[1];
  v29 = v27;
  v32 = v22;
  __RNvNtCsaMBZRxWanwt_11local_turns9subagents7runtime(v13,a3);
  v15 = 0;
  v11 = &mut v14;
  v37 = &mut v15;
  v36 = v13;
  v14 = v12;
  v44 = a1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,v13,0x107d836f4,0x27,&mut v11,0x109593fd8);
  if v15 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109593908); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v27[0x2a9] = 1;
  v27[0x2aa] = v48;
  __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v11,v13);
  v6 = v36;
  v4 = v11 as u32;
  v5 = v11._4_4_;
  v34 = v37;
  v35 = v38;
  memcpy(&mut v11,v12,0x1450);
  if (v6 != 0xffffffffffffffff as *mut u8 && (v21 = *(&mut v6[8] as *mut i64), *(&mut v6[8] as *mut i64) = v21 + 1, v21 < 0)) {
    (*(SoftwareBreakpoint(1,0x1013bd300) as *mut *const ()))();
    return;
  }
  v1._8_8_ = v35;
  v1._0_8_ = v34 as u64;
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut v11);
  v10 = v42;
  v9 = v41;
  v8 = v40;
  v7 = v39;
  v27 = v16;
  v25 = *v16;
  *v16 = v25 + 1;
  if (0xffffffffffffffff <= v25 || ((v21 = *v39, *v39 = v21 + 1, v21 < 0 || (v21 = *v41, *v41 = v21 + 1, v21 < 0)))) {
    (*(SoftwareBreakpoint(1,0x1013bd300) as *mut *const ()))();
    return;
  }
  memcpy(&mut v14,&mut v15,0x1420);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16agent_profile_id(&mut v17,&mut v11);
  v47 = &mut v16;
  if (v17 != -1 && (v46 == 5)) {
    v3._8_8_ = v42;
    v3._0_8_ = v41 as u64;
    v19._0_8_ = v41 as u64;
    if *v45 != 0x756f6373 || *(&mut v45[1] as *mut u8) != b't' {
      /* kuna: unstructured goto to label_1013bd110 */ panic!("kuna: unstructured goto to label_1013bd110");
    }
    v21 = *v39;
    *v39 = v21 + -1;
    LORelease();
    if v21 == 1 {
      DataMemoryBarrier(2,1);
      v19._0_16_ = v3._0_16_;
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v18);
    }
    v21 = *(v19._0_8_ as *mut i64);
    *(v19._0_8_ as *mut i64) = v21 + -1;
    LORelease();
    if v21 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v19);
    }
    v26 = core::ptr::null_mut__;
// label_1013bd180:
    if (v17 != -1 && (v17 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v17,1);
    }
    memcpy(v20,&mut v11,0x1420);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1480,8) as *mut u64;
    if v23 != core::ptr::null_mut__ { // branch-flip
      *v23 = 1;
      v23[1] = 1;
      memcpy(&mut v23[2],&mut v14,0x1420);
      v23[0x286] = v27 as u64;
      v23[0x287] = v7 as u64;
      v23[0x288] = v8;
      v23[0x289] = v9 as u64;
      *(&mut v23[0x28b] as *mut u8) = v43;
      v23[0x28a] = v10;
      *(&mut v23[0x28c] as *mut u32) = v4;
      *((v23 as i64 + 0x1464) as *mut u32) = v5;
      v23[0x28d] = v6 as u64;
      *(&mut v23[0x28e] as *mut [u8; 16]) = v1._0_16_;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1450,8) as *mut u64;
      if v24 != core::ptr::null_mut__ {
        *v24 = 1;
        v24[1] = 1;
        memcpy(&mut v24[2],v20,0x1420);
        *(&mut v24[0x286] as *mut u32) = v4;
        *((v24 as i64 + 0x1434) as *mut u32) = v5;
        v24[0x287] = v6 as u64;
        v2._8_8_ = v35;
        v2._0_8_ = v34 as u64;
        *(&mut v24[0x288] as *mut [u8; 16]) = v2._0_16_;
        a0[2] = v26 as u64;
        a0[3] = 0x1095976d8;
        a0[4] = v23 as u64;
        a0[5] = 0x109597660;
        *a0 = v24 as u64;
        a0[1] = 0x109597690;
        v25 = *v16;
        *v16 = v25 - 1;
        if v25 - 1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v16);
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v13);
        if v33 != -1 {
          v21 = *((v33 + 8) as *mut i64);
          *((v33 + 8) as *mut i64) = v21 + -1;
          LORelease();
          if v21 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v33,0x50,8);
            return;
          }
          return;
        }
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1480);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1450);
  }
  else {
// label_1013bd110:
    v19._8_8_ = v42;
    v19._0_8_ = v41 as u64;
    v18._8_8_ = v40;
    v18._0_8_ = v39 as u64;
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v15,&mut v16[0x299]);
    v51._0_16_ = v18._0_16_;
    v52._0_16_ = v19._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v26 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut u64;
    if v26 != core::ptr::null_mut__ {
      *v26 = 1;
      v26[1] = 1;
      v26[2] = v15;
      v26[3] = v48;
      v26[4] = v49;
      v26[5] = v50;
      *(&mut v26[6] as *mut [u8; 16]) = v51._0_16_;
      v26[8] = v52._0_8_;
      v26[9] = v52._8_8_;
      /* kuna: unstructured goto to label_1013bd180 */ panic!("kuna: unstructured goto to label_1013bd180");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109593908);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bd330; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents18stop_response_task
// Demangled: local_turns::subagents::stop_response_task
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents18stop_response_task(mut a0: u64, mut a1: u64, mut a2: *mut i64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0xb8
  let mut v2: i64; // tmp_ldxn | x20 | x8
  let mut v3: *mut u64; // x0 | x22
  let mut v4: *mut i64; // x0
  let mut v5: i64; // x24
  let mut v6: i64; // d8 | q0
  let mut v7: [u8; 16]; // q2 | stack - 0xa8
  let mut v8: [u8; 16]; // q1 | stack - 0x98
  let mut v9: u64; // d0 | stack - 0x88
  let mut v10: u64; // q0 | stack - 0x80
  let mut v11: u64; // d0 | stack - 0x78
  let mut v12: u64; // q0 | stack - 0x70
  let mut v13: u64; // d2 | stack - 0x68
  let mut v14: u64; // q2 | stack - 0x60
  let mut v15: u64; // stack - 0x58 | x8
  
  v6 = a2[1];
  v5 = a2[2];
  if v5 != -1 {
    v2 = *((v5 + 8) as *mut i64);
    *((v5 + 8) as *mut i64) = v2 + 1;
    if v2 < 0 {
      (*(SoftwareBreakpoint(1,0x1013bd470) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v2 = *a2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v1,v2,0x1095976c0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x130,8) as *mut u64;
  if v3 != core::ptr::null_mut__ { // branch-flip
    v3[1] = v6;
    v6 = a2[4];
    v3[3] = a2[3];
    v3[4] = v6;
    v3[0xb] = v9;
    v3[0xc] = v10;
    v3[0xd] = v11;
    v3[0xe] = v12;
    v3[0xf] = v13;
    v3[0x10] = v14;
    *(&mut v3[5] as *mut [u8; 16]) = v1._0_16_;
    *(&mut v3[7] as *mut [u8; 16]) = v7._0_16_;
    *v3 = a1;
    v3[2] = v5;
    v3[0x11] = v15;
    *(&mut v3[9] as *mut [u8; 16]) = v8._0_16_;
    *(&mut v3[0x25] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v4 != core::ptr::null_mut__ {
      *v4 = v3 as i64;
      v4[1] = 0x109593738;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEEB3c_(a0,v2 + 0x298,v4,0x109593758,0x1095976c0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x130);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x1013bd470) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bd470; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents21recover_attached_turn
// Demangled: local_turns::subagents::recover_attached_turn
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents21recover_attached_turn(mut a0: i64, mut a1: u64, mut a2: u64) -> u64 // return-dupe x16
{
  let mut v1: u8; // stack - 0x220 | w8
  let mut v2: u8; // stack - 0x55 | w9
  let mut v3: u32; // w8
  let mut v4: u8; // stack - 0x21f | w8
  let mut v5: [u8; 6]; // stack - 0x21e
  let mut v6: u16; // stack - 0x218
  let mut v7: [u8; 6]; // stack - 0x216
  let mut v8: u16; // stack - 0x210
  let mut v9: i32; // stack - 0x20e | w12
  let mut v10: u8; // stack - 0x20a | w8
  let mut v11: u8; // stack - 0x209
  let mut v12: [u8; 7]; // stack - 0x208
  let mut v13: u8; // stack - 0x201
  let mut v14: [u8; 7]; // stack - 0x200
  let mut v15: i32; // stack - 0x1f9 | w12
  let mut v16: i64; // stack - 0x54 | x10 | x9
  let mut v17: i64; // stack - 0x4c | x11
  let mut v18: i32; // stack - 0x44 | w13
  
  if __RNvMsl_NtCsd3o7nXBhynO_6thread9subagentsNtB5_22AttachedSubagentThread26completed_generation_epoch() == 1 {
    return 2;
  }
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v1,a0 + 0x1420);
  v3 = v1 as u32;
  if v1 <= 7 {
    if 1 << ((v3 & 0x1f) as u64) & 0xd8 != 0 {
      if v3 != 7 {
        return 0;
      }
      (**((CONCAT62(v7,v6) + 0x20) as *mut *mut *const ()))(CONCAT17(v15 as u8,v14),CONCAT17(v11,CONCAT16(v10,CONCAT42(v9,v8))),CONCAT17(v13,v12));
      return 0;
    }
    if v3 == 2 {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v2,a0 + 0x1420);
      if v10 != v2 {
        return 0;
      }
      if v10 & 1 != 0 {
        if CONCAT71(v14,v13) == v17 && CONCAT71(v12,v11) == v16 {
          return 1;
        }
        return 0;
      }
      if (CONCAT71(v12,v11) != v16 || CONCAT71(v14,v13) != v17) || v15 != v18 {
        return 0;
      }
      return 1;
    }
    if v3 == 5 {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v2,a0 + 0x1420);
      if v4 != v2 {
        return 0;
      }
      if v4 & 1 != 0 {
        if CONCAT26(v8,v7) != v17 || CONCAT26(v6,v5) != v16 {
          return 0;
        }
        return 1;
      }
      if (CONCAT26(v6,v5) != v16 || CONCAT26(v8,v7) != v17) || v9 != v18 {
        return 0;
      }
      return 1;
    }
  }
  if v3 == 0 {
    if __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread28has_unanswered_agent_message(a0 + 0x1420) & 1 == 0 {
      return 0;
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread24begin_pending_generation(a0 + 0x1420);
    return 1;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v2,a0 + 0x1420);
  if v10 != v2 {
    return 0;
  }
  if v10 & 1 != 0 { // branch-flip
    if CONCAT71(v14,v13) != v17 || CONCAT71(v12,v11) != v16 {
      return 0;
    }
  }
  else if (CONCAT71(v12,v11) != v16 || CONCAT71(v14,v13) != v17) || v15 != v18 {
    return 0;
  }
  if __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread35owns_settleable_attached_completion(a0 + 0x1420) & 1 != 0 {
    return 1;
  }
  return __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread32park_interrupted_turn_for_resume(a0 + 0x1420,a1,a2);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bd6dc; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents22fallback_subagent_name
// Demangled: local_turns::subagents::fallback_subagent_name
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents22fallback_subagent_name(mut a0: *mut i64, mut a1: *mut u8, mut a2: i64) // return-dupe
{
  let mut v1: *mut u8; // x0 | x20 | x8
  let mut v2: i64; // stack - 0x48 | stack - 0xa0 | x1 | x10 | x21 | x8 | x9
  let mut v3: i64; // stack - 0x48 | stack - 0xa0 | x8 | x9
  let mut v4: i64; // tmp
  let mut v5: u16; // stack - 0x60
  let mut v6: i64; // stack - 0x58 | x0 | x8
  let mut v7: *mut u8; // stack - 0x90 | x0 | x10 | x20
  let mut v8: i64; // d0 | stack - 0xb8 | x1
  let mut v9: *mut u64; // x0
  let mut v10: i64; // x10
  let mut v11: *mut u8; // stack - 0x90 | x0 | x10 | x20
  let mut v12: i64; // x10 | x21 | x8
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: i64; // q0 | stack - 0xb0
  let mut v15: i64; // stack - 0xa8 | x8
  let mut v16: i64; // stack - 0x48 | stack - 0xa0 | x8 | x9
  let mut v17: i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1 | x9
  let mut v18: i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v19: u64; // stack - 0x80
  let mut v20: i64; // stack - 0x78 | stack - 0x88 | stack - 0x98 | x1
  let mut v21: u64; // stack - 0x70
  let mut v22: u8; // stack - 0x68
  let mut v23: u16; // stack - 0x60 | w10
  let mut v24: i64; // stack - 0x50 | x8
  let mut v25: i64; // stack - 0x48 | stack - 0xa0 | x8
  
  v16 = 0;
  v19 = 0;
  v21 = 0xa0000000a;
  v22 = 1;
  v23 = 0;
  v17 = a2;
  v7 = a1;
  v18 = a2;
  v20 = a2;
  loop {
    v11 = v7;
    if v23 & 0x100 != 0 {
// label_1013bd7d4:
      v11 = core::ptr::null_mut__;
      break;
    }
    __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(&mut v6,&mut v7);
    v5 = v23;
    if v6 != 1 {
      if v23 & 0x100 == 0 {
        v23 = CONCAT11(1,v23 as u8);
        if (v5 & 1 != 0 || (v17 != v16)) {
          v12 = v17 - v16;
          v2 = v16;
          v3 = v16;
          v11 = v7;
          /* kuna: unstructured goto to label_1013bd7b0 */ panic!("kuna: unstructured goto to label_1013bd7b0");
        }
      }
      /* kuna: unstructured goto to label_1013bd7d4 */ panic!("kuna: unstructured goto to label_1013bd7d4");
    }
    v12 = v25 - v16;
    v2 = v25;
    v3 = v25;
// label_1013bd7b0:
    v11 = &mut v11[v16];
    v16 = v2;
    if v12 != 0 {
      v16 = v3;
      if v11[v12 + -1] == b'\n' {
        v2 = v12 + -1;
        if v2 != 0 { // branch-flip
          v4 = v12 + -2;
          v10 = v12 + -2;
          v12 = v2;
          if v11[v4] == b'\r' {
            v12 = v10;
          }
        }
        else {
          v12 = v2;
        }
      }
    }
    if !(SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsaMBZRxWanwt_11local_turns(v11,v12),8) == 0) {
      break;
    }
  }
  v2 = 8;
  if v11 != core::ptr::null_mut__ {
    v2 = v12;
  }
  v1 = _Subagent_;
  if v11 != core::ptr::null_mut__ {
    v1 = v11;
  }
  v13 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsaMBZRxWanwt_11local_turns(v1,v2);
  v6 = SUB168(v13,0);
  v24 = v6 + SUB168(v13,8);
  v25 = 0x40;
  __RINvXs5_NtCshxvaOLs88l5_5alloc6stringNtB6_6StringINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorcE9from_iterINtNtNtBS_8adapters4take4TakeNtNtNtBU_3str4iter5CharsEECsaMBZRxWanwt_11local_turns(&mut v8,&mut v6);
  if v15 != 0 {
    *a0 = v8;
    a0[1] = v14;
    a0[2] = v15;
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
  if v9 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v9 = 0x746e656761627553;
  *a0 = 8;
  a0[1] = v9 as i64;
  a0[2] = 8;
  if v8 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v8,1);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bd8ac; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents22owns_active_generation
// Demangled: local_turns::subagents::owns_active_generation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents22owns_active_generation(mut a0: u64) -> u64 // return-dupe x10
{
  let mut v1: u8; // stack - 0x1fd | w9
  let mut v2: u8; // stack - 0x1e8 | w8
  let mut v3: i64; // stack - 0x1fc | x10 | x9
  let mut v4: i64; // stack - 0x1f4 | x11
  let mut v5: i32; // stack - 0x1ec | w13
  let mut v6: u8; // stack - 0x1e7 | w8
  let mut v7: [u8; 6]; // stack - 0x1e6
  let mut v8: u16; // stack - 0x1e0
  let mut v9: [u8; 6]; // stack - 0x1de
  let mut v10: u16; // stack - 0x1d8
  let mut v11: i32; // stack - 0x1d6 | w12
  let mut v12: u8; // stack - 0x1d2 | w8
  let mut v13: u8; // stack - 0x1d1
  let mut v14: [u8; 7]; // stack - 0x1d0
  let mut v15: u8; // stack - 0x1c9
  let mut v16: [u8; 7]; // stack - 0x1c8
  let mut v17: i32; // stack - 0x1c1 | w12
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v1);
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v2,a0);
  if v2 != 0x1 { // branch-flip
    if v2 != 0x2 {
      if v2 != 0x5 {
        if v2 == 0x7 {
          (**((CONCAT62(v9,v8) + 0x20) as *mut *mut *const ()))(CONCAT17(v17 as u8,v16),CONCAT17(v13,CONCAT16(v12,CONCAT42(v11,v10))),CONCAT17(v15,v14));
          return 0;
        }
        return 0;
      }
      if v6 != v1 {
        return 0;
      }
      if v6 != b'\0' {
        if CONCAT26(v10,v9) != v4 || CONCAT26(v8,v7) != v3 {
          return 0;
        }
        return 1;
      }
      if (CONCAT26(v8,v7) == v3 && CONCAT26(v10,v9) == v4) && v11 == v5 {
        return 1;
      }
      return 0;
    }
    if v12 != v1 {
      return 0;
    }
  }
  else if v12 != v1 {
    return 0;
  }
  if v12 == b'\0' {
    if (CONCAT71(v14,v13) == v3 && CONCAT71(v16,v15) == v4) && v17 == v5 {
      return 1;
    }
    return 0;
  }
  if CONCAT71(v16,v15) == v4 && CONCAT71(v14,v13) == v3 {
    return 1;
  }
  return 0;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bda14; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents22stop_attached_subagent
// Demangled: local_turns::subagents::stop_attached_subagent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents22stop_attached_subagent(mut a0: *mut u8, mut a1: u64, mut a2: i64, mut a3: i64) // return-dupe x3
{
  let mut v1: [i64; 176]; // stack - 0x65d0 | x8
  let mut v2: i64; // stack - 0x28c0 | x8
  let mut v3: [u8; 5152]; // stack - 0x3d68
  let mut v4: [u8; 32]; // stack - 0x2948
  let mut v5: u64; // d0 | stack - 0x2928
  let mut v6: u8; // stack - 0x78 | w8
  let mut v7: [u8; 8]; // stack - 0x3d88
  let mut v8: *mut i64; // stack - 0x68 | x22
  let mut v9: [u8; 5160]; // stack - 0x14a0
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: *mut (); // x0 | x22
  let mut v12: *mut u64; // x0
  let mut v13: u64; // x0
  let mut v14: i64; // x25 | x8
  let mut v15: u64; // stack - 0x6050
  let mut v16: i64; // stack - 0x3d80 | x0
  let mut v17: u64; // q0 | stack - 0x2920
  let mut v18: u64; // d1 | stack - 0x2918
  let mut v19: u64; // q1 | stack - 0x2910
  let mut v20: [u8; 16]; // q1 | stack - 0x2908
  let mut v21: [u8; 16]; // q0 | stack - 0x28f8
  let mut v22: u64; // d0 | stack - 0x28e8
  let mut v23: u64; // q0 | stack - 0x28e0
  let mut v24: u64; // d1 | stack - 0x28d8
  let mut v25: u64; // q1 | stack - 0x28d0
  let mut v26: u64; // stack - 0x28c8 | x9
  let mut v27: i64; // stack - 0x28b8 | x0
  let mut v28: i64; // stack - 0x28b0 | x9
  let mut v29: [u8; 7]; // stack - 0x77
  let mut v30: u8; // stack - 0x70
  let mut v31: [u8; 7]; // stack - 0x6f
  let mut v32: *mut u8; // stack - 0x60 | x23
  let mut v33: *mut u8; // stack - 0x58 | x21
  
  v15 = 0;
  v1[0] = 0;
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread17attached_subagent(v1);
  if v1[0] != 2 {
    memcpy(&mut v2,v1,0x2848);
    __RNvNtCsaMBZRxWanwt_11local_turns9subagents7runtime(v7,a3);
    v6 = 0xff;
    v8 = &mut v2;
    v32 = v7;
    v33 = &mut v6;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,v7,0x107d836f4,0x27,&mut v8,0x109593fb0);
    if v6 == 0xff {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109593908); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    *a0 = v6;
    *(&mut a0[1] as *mut u64) = CONCAT17(v30,v29);
    *(&mut a0[8] as *mut u64) = CONCAT71(v31,v30);
    if v2 != 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(&mut v2);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v9);
    }
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v7);
    if v16 == -1 {
      return;
    }
    v10 = *((v16 + 8) as *mut i64);
    *((v16 + 8) as *mut i64) = v10 + -1;
    LORelease();
    if v10 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,0x50,8);
    return;
  }
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ids(&mut v2,a1);
  v10 = 0;
  loop {
    v14 = v10;
    if v28 * 8 - v14 == 0 {
      break;
    }
    v10 = v14 + 8;
    if !(*((v27 + v14) as *mut i64) != a2) {
      break;
    }
  }
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v2 << 3,8);
  }
  if v28 * 8 - v14 != 0 {
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,a1);
    __RNvNtCsaMBZRxWanwt_11local_turns9subagents7runtime(v4,a3);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v5,a3,0x109597738);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2960,8) as *mut ();
    if v11 != core::ptr::null_mut__ { // branch-flip
      memcpy(v11,v3,0x1440);
      *((v11 as i64 + 0x1440) as *mut i64) = a2;
      *((v11 as i64 + 0x1488) as *mut u64) = v22;
      *((v11 as i64 + 0x1490) as *mut u64) = v23;
      *((v11 as i64 + 0x1498) as *mut u64) = v24;
      *((v11 as i64 + 0x14a0) as *mut u64) = v25;
      *((v11 as i64 + 0x14a8) as *mut u64) = v26;
      *((v11 as i64 + 0x1448) as *mut u64) = v5;
      *((v11 as i64 + 0x1450) as *mut u64) = v17;
      *((v11 as i64 + 0x1458) as *mut u64) = v18;
      *((v11 as i64 + 0x1460) as *mut u64) = v19;
      *((v11 as i64 + 0x1468) as *mut [u8; 16]) = v20._0_16_;
      *((v11 as i64 + 0x1478) as *mut [u8; 16]) = v21._0_16_;
      *((v11 as i64 + 0x2958) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v12 != core::ptr::null_mut__ {
        *v12 = v11 as u64;
        v12[1] = 0x109593858;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEEB3c_(a0,a3 + 0x298,v12,0x109593758,0x109597738);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x2960);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsaMBZRxWanwt_11local_turns(0x107d83697,0x26);
  *a0 = 0x1;
  *(&mut a0[8] as *mut u64) = v13;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bdd08; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents24owns_runnable_activation
// Demangled: local_turns::subagents::owns_runnable_activation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents24owns_runnable_activation(mut a0: u64) -> u64 // return-dupe x2, early-return
{
  let mut v1: u8; // stack - 0x20d | w9
  let mut v2: u8; // stack - 0x1f8 | w20
  let mut v3: u64; // x0 | x19
  let mut v4: i64; // stack - 0x20c | x10 | x9
  let mut v5: i64; // stack - 0x204 | x11
  let mut v6: i32; // stack - 0x1fc | w13
  let mut v7: u8; // stack - 0x1f7 | w8
  let mut v8: [u8; 6]; // stack - 0x1f6
  let mut v9: u16; // stack - 0x1f0
  let mut v10: [u8; 6]; // stack - 0x1ee
  let mut v11: u16; // stack - 0x1e8
  let mut v12: i32; // stack - 0x1e6 | w12
  let mut v13: u8; // stack - 0x1e2 | w8
  let mut v14: u8; // stack - 0x1e1
  let mut v15: [u8; 7]; // stack - 0x1e0
  let mut v16: u8; // stack - 0x1d9
  let mut v17: [u8; 7]; // stack - 0x1d8
  let mut v18: i32; // stack - 0x1d1 | w12
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v1);
  __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread16generation_state(&mut v2,a0);
  if v2 != 0x2 { // branch-flip
    if v2 != 0x5 {
      v3 = __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread35owns_settleable_attached_completion(a0);
      if v2 != 0x7 {
        return v3;
      }
      (**((CONCAT62(v10,v9) + 0x20) as *mut *mut *const ()))(CONCAT17(v18 as u8,v17),CONCAT17(v14,CONCAT16(v13,CONCAT42(v12,v11))),CONCAT17(v16,v15));
      return v3;
    }
    if v7 == v1 {
      if v7 != b'\0' { // branch-flip
        if CONCAT26(v11,v10) == v5 && CONCAT26(v9,v8) == v4 {
          return 1;
        }
      }
      else if (CONCAT26(v9,v8) == v4 && CONCAT26(v11,v10) == v5) && v12 == v6 {
        return 1;
      }
    }
  }
  else if v13 == v1 {
    if v13 != b'\0' { // branch-flip
      if CONCAT71(v17,v16) == v5 && CONCAT71(v15,v14) == v4 {
        return 1;
      }
    }
    else if (CONCAT71(v15,v14) == v4 && CONCAT71(v17,v16) == v5) && v18 == v6 {
      return 1;
    }
  }
  return __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread35owns_settleable_attached_completion(a0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bde8c; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents25attached_subagent_profile
// Demangled: local_turns::subagents::attached_subagent_profile
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents25attached_subagent_profile(mut a0: u64, mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // x1
  let mut v2: i64; // stack - 0x78 | x1 | x21 | x8
  let mut v3: u64; // x2
  let mut v4: i64; // x8
  let mut v5: u64; // stack - 0x70 | x0 | x22
  let mut v6: u64; // stack - 0x68 | x1
  let mut v7: i64; // stack - 0x60 | x9
  let mut v8: i64; // stack - 0x58 | x9
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16agent_profile_id(&mut v2);
  if v2 != -1 { // branch-flip
    __RNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profile(a0,v5,v6,a2);
    if v2 == 0 {
      return;
    }
    v3 = 1;
  }
  else {
    __RNvCse8sEpx4w0MC_14delta_settings14agent_profiles(&mut v2,a2);
    __RNvNtCs9gzNNEMJy83_12delta_runner15subagent_models23requested_agent_profile(a0,&mut v2,0);
    if v8 != 0 {
      v4 = v8 * 8 + 8;
      v1 = v8 + v4 + 9;
      if v1 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7 - v4,v1,8);
      }
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtCsdUSM20XaA0S_8indexmap6BucketNtCshTRkAf01xzq_14agent_profiles14AgentProfileIdNtB1e_12AgentProfileEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v2);
    if v2 == 0 {
      return;
    }
    v2 *= 0xf0;
    v3 = 8;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v2,v3);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bdf68; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents25legacy_completion_message
// Demangled: local_turns::subagents::legacy_completion_message
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents25legacy_completion_message(mut a0: *mut i64, mut a1: *mut i64)
{
  let mut v1: *mut u64; // x9
  let mut v2: i64; // q0 | x1
  let mut v3: u64; // x9
  let mut v4: i64; // x10
  
  v2 = a1[2];
  v3 = *a1;
  if ((v3 - v2) as u64) < 0xe {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(a1,v2,0xe,1,1);
    v2 = a1[2];
    v3 = *a1;
  }
  v4 = a1[1];
  *((v4 + v2) as *mut u64) = CONCAT26(dat_107d968ed,dat_107d968e7);
  *((v4 + v2 + 6) as *mut u64) = CONCAT62(dat_107d968ef,dat_107d968ed);
  v2 += 0xe;
  a1[2] = v2;
  if ((v3 - v2) as u64) < 0xe0 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(a1,v2,0xe0,1,1);
    v4 = a1[1];
    v2 = a1[2];
  }
  v1 = (v4 + v2) as *mut u64;
  v1[0x14] = dat_107d96995;
  v1[0x15] = dat_107d9699d;
  v1[0x16] = dat_107d969a5;
  v1[0x17] = dat_107d969ad;
  v1[0x18] = dat_107d969b5;
  v1[0x19] = dat_107d969bd;
  v1[0x1a] = dat_107d969c5;
  v1[0x1b] = dat_107d969cd;
  v1[0xc] = dat_107d96955;
  v1[0xd] = dat_107d9695d;
  v1[0xe] = dat_107d96965;
  v1[0xf] = dat_107d9696d;
  v1[0x10] = dat_107d96975;
  v1[0x11] = dat_107d9697d;
  v1[0x12] = dat_107d96985;
  v1[0x13] = dat_107d9698d;
  v1[4] = dat_107d96915;
  v1[5] = dat_107d9691d;
  v1[6] = dat_107d96925;
  v1[7] = dat_107d9692d;
  v1[8] = dat_107d96935;
  v1[9] = dat_107d9693d;
  v1[10] = dat_107d96945;
  v1[0xb] = dat_107d9694d;
  *v1 = dat_107d968f5;
  v1[1] = dat_107d968fd;
  v1[2] = dat_107d96905;
  v1[3] = dat_107d9690d;
  a1[2] = v2 + 0xe0;
  a0[2] = v2 + 0xe0;
  v2 = a1[1];
  *a0 = *a1;
  a0[1] = v2;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013be074; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents25release_root_registration
// Demangled: local_turns::subagents::release_root_registration
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents25release_root_registration(mut a0: u64, mut a1: u64, mut a2: *mut ()) // return-dupe x4
{
  let mut v1: u64; // x12
  let mut v2: u64; // tmp
  let mut v3: i64; // stack - 0x90 | x8
  let mut v4: u64; // stack - 0x98 | x1
  let mut v5: u64; // stack - 0x70 | x0 | x20
  let mut v6: u8; // stack - 0x59 | w8
  let mut v7: *mut u64; // stack - 0x58 | x8
  let mut v8: i64; // tmp_ldxn | x8
  let mut v9: u64; // x9
  let mut v10: i64; // x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: u64; // d2 | x21
  let mut v14: i64; // stack - 0x88 | x0 | x9
  let mut v15: *mut u64; // stack - 0x68 | x8
  let mut v16: *mut i64; // stack - 0x50 | x24
  let mut v17: *mut u8; // stack - 0x48 | x8
  
  if *((a2 as i64 + 0x408) as *mut i64) == 0 {
    return;
  }
  v8 = 0;
  v9 = *((a2 as i64 + 0x3f8) as *mut u64);
  v10 = *((a2 as i64 + 0x3f0) as *mut i64);
  v11 = v9 & 0x38c939153294db83;
  v13 = *((v10 + v11) as *mut u64);
  v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0x1c),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0x1c),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0x1c),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0x1c),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0x1c),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0x1c),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0x1c),-(v13 as u8 == 0x1c)))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0xff),-(v13 as u8 == 0xff)))))))),1) & 1 == 0 {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v13 = *((v10 + v11) as *mut u64);
        v1 = CONCAT17(-(((v13 as u64) >> 0x38) as u8 == 0x1c),CONCAT16(-(((v13 as u64) >> 0x30) as u8 == 0x1c),CONCAT15(-(((v13 as u64) >> 0x28) as u8 == 0x1c),CONCAT14(-(((v13 as u64) >> 0x20) as u8 == 0x1c),CONCAT13(-(((v13 as u64) >> 0x18) as u8 == 0x1c),CONCAT12(-(((v13 as u64) >> 0x10) as u8 == 0x1c),CONCAT11(-(((v13 as u64) >> 8) as u8 == 0x1c),-(v13 as u8 == 0x1c)))))))) & 0x8080808080808080;
        continue;
      }
      return;
    }
    v2 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v12 + -0x18) as *mut i64) == 0x38c939153294db83 && *((v12 + -0x20) as *mut i64) == -0x2b18f502dea4e8b6 {
      v13 = *((v12 + -0x10) as *mut u64);
      v4 = a1;
      (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v13);
      if v14 != 0x38c939153294db83 || v3 != -0x2b18f502dea4e8b6 { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860);
      }
      else {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,v13);
        v15 = &mut v4;
        v6 = 0;
        v7 = &mut v5;
        v17 = &mut v6;
        v5 = a0;
        v16 = &mut v3;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,0x107d836f4,0x27,&mut v7,0x109594118);
        if v6 & 1 != 0 {
          __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
          if v14 == -1 {
            return;
          }
          v8 = *((v14 + 8) as *mut i64);
          *((v14 + 8) as *mut i64) = v8 + -1;
          LORelease();
          if v8 != 1 {
            return;
          }
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x50,8);
          return;
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x109593908); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013be234; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents25resolved_parent_worktrees
// Demangled: local_turns::subagents::resolved_parent_worktrees
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents25resolved_parent_worktrees(mut a0: *mut [u8; 16], mut a1: *mut u64) // return-dupe x2
{
  let mut v1: *mut u64; // stack - 0x1a8 | stack - 0x1b0 | x22 | x26
  let mut v2: u8; // stack - 0x170 | w8
  let mut v3: [u8; 16]; // q0 | q1 | stack - 0x120 | stack - 0x208 | stack - 0x210 | stack - 0xa8 | x1:x0
  let mut v4: [u8; 16]; // q0 | stack - 0x1f8 | stack - 0x200
  let mut v5: [u8; 16]; // q1 | stack - 0x130 | stack - 0xb0
  let mut v6: u64; // stack - 0x210
  let mut v7: *mut *mut u128; // d0 | stack - 0x140 | stack - 0x178 | x20 | x8 | x9
  let mut v8: [u8; 16]; // q0 | stack - 0x190
  let mut v9: [u8; 16]; // q0 | stack - 0x100
  let mut v10: *mut u128; // stack - 0xd0 | x1 | x8
  let mut v11: i64; // stack - 0x1c8 | x8
  let mut v12: i64; // q1 | stack - 0x1d8 | x0 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0x90
  let mut v14: [[u8; 16]; 2]; // q0 | stack - 0x80 | stack - 0x90
  let mut v15: *mut *mut u128; // stack - 0x140 | stack - 0x178 | x9
  let mut v16: [u8; 8]; // q0 | stack - 0x120 | stack - 0xa8 | x8
  let mut v17: *mut i64; // stack - 0x118 | x8
  let mut v18: [*mut i64; 2]; // stack - 0x110 | stack - 0x98 | x8
  let mut v19: *mut u64; // stack - 0x1a8 | stack - 0x1b0 | x22
  let mut v20: [u8; 24]; // stack - 0xe8
  let mut v21: bool; // tmpzr | zr
  let mut v22: *mut u128; // tmp_ldxn | x8
  let mut v23: *mut i64; // x0 | x21
  let mut v24: u64; // stack - 0x1a0 | x0 | x23
  let mut v25: i64; // x8
  let mut v26: *mut [u8; 16]; // x8
  let mut v27: i64; // x1 | x21 | x9
  let mut v28: i64; // stack - 0x1b8 | tmp_ldxn | x22 | x24 | x8 | x9
  let mut v29: *mut u64; // stack - 0x1a8 | x26
  let mut v30: u64; // stack - 0x208
  let mut v31: u64; // stack - 0x200
  let mut v32: u64; // stack - 0x1f8
  let mut v33: u64; // d0 | stack - 0x1f0
  let mut v34: [u8; 16]; // d1 | q0 | q1 | ram 0x109593888 | stack - 0x1e8
  let mut v35: i64; // stack - 0x1d0 | x1 | x9
  let mut v36: i64; // stack - 0x1c0 | x8
  let mut v37: i64; // stack - 0x1b8 | x1 | x22 | x8
  let mut v38: *mut u64; // stack - 0x1a8 | stack - 0x1b0 | x22 | x26
  let mut v39: u64; // stack - 0x1a0 | x23
  let mut v40: *mut u64; // stack - 0x198 | x8
  let mut v41: u8; // stack - 0x170 | w8
  let mut v42: u64; // d0 | stack - 0x16f
  let mut v43: u64; // q0 | stack - 0x167
  let mut v44: [u8; 15]; // stack - 0x15f
  let mut v45: u8; // stack - 0x150
  let mut v46: [u8; 7]; // stack - 0x14f
  let mut v47: u64; // q0 | stack - 0x148
  let mut v48: *mut *mut *mut u128; // q0 | stack - 0x138 | w8
  let mut v49: u64; // stack - 0xf0 | x9
  let mut v50: *mut *mut u128; // d0 | stack - 0x140 | stack - 0xc8
  let mut v51: *mut *mut *mut u128; // q0 | stack - 0x138 | stack - 0xc0 | x25
  let mut v52: *mut *const (); // stack - 0xb8
  let mut v53: u64; // stack - 0xb0
  let mut v54: [u8; 16]; // q0 | stack - 0x120 | stack - 0xa8
  let mut v55: *mut i64; // stack - 0x110 | stack - 0x98 | x8
  
  v23 = (*dat_1099fcff8)() as *mut i64;
  if *(&mut v23[2] as *mut u8) != 0x1 { // branch-flip
    v3._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v35 = SUB168(v3._0_16_,8);
    v12 = SUB168(v3._0_16_,0);
    v23[1] = v35;
    *(&mut v23[2] as *mut u8) = 1;
  }
  else {
    v12 = *v23;
    v35 = v23[1];
  }
  v34._0_16_ = dat_109593888;
  v33 = SUB168(dat_109593878,8);
  v32 = SUB168(dat_109593878,0);
  *v23 = v12 + 1;
  v6 = 0;
  v30 = 8;
  v31 = 0;
  v11 = 0;
  v36 = 8;
  v37 = 0;
  v24 = *a1;
  v1 = a1[1] as *mut u64;
  v28 = a1[2];
  v27 = a1[4];
  if v27 != 0 {
    v25 = v27 * 8 + 8;
    v27 = v27 + v25 + 9;
    if v27 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[3] - v25,v27,8);
    }
  }
  v27 = v28 * 0x50;
  v40 = &mut v1[v28 * 10];
  v19 = v1;
  v38 = v1;
  v39 = v24;
  if v28 != 0 {
    loop {
      v29 = &mut v1[10];
      v2 = *(&mut v1[1] as *mut u8);
      v38 = v29;
      if v2 == 0xff {
        break;
      }
      v8._0_16_ = *(&mut v1[8] as *mut [u8; 16]);
      if v2 != 0x2 { // branch-flip
        v42 = *((v1 as i64 + 9) as *mut u64);
        v43 = *((v1 as i64 + 0x11) as *mut u64);
        v44._0_15_ = SUB1615(*((v1 as i64 + 0x19) as *mut [u8; 16]),0);
        v47 = v1[6];
        v46 = ((v1[5] as u64) >> 8) as [u8; 7];
        v45 = v1[5] as u8;
        v13._0_16_ = *(&mut v1[8] as *mut [u8; 16]);
        v15 = *v1 as *mut *mut u128;
        v41 = v2;
        v24 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelECsaMBZRxWanwt_11local_turns(&mut v12,v13);
        v14[0]._0_16_ = v13._0_16_;
        __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtBO_6client7ReplicaNtBM_8WorktreeEE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v10,&mut v6,v24,v14,&mut v15);
        v7 = v50 as *mut *mut u128;
        v48 = v51 as *mut *const ();
        v5._8_8_ = v53;
        v5._0_8_ = v52 as u64;
        v16._0_16_ = v54._0_16_;
        v3._0_16_ = v16._0_16_;
        v18[0] = v55;
        v48._0_1_ = v51 as u8;
        v21 = v48 as u8 != 0x2;
        if v21 {
          v16._0_8_ = SUB168(v54._0_16_,0);
          v28 = *(v16._0_8_ as *mut i64);
          *(v16._0_8_ as *mut i64) = v28 + -1;
          LORelease();
          v16._0_16_ = v3._0_16_;
          if v28 != 1 { // branch-flip
            v17 = SUB168(v54._0_16_,8);
            v28 = *v17;
            *v17 = v28 + -1;
            if v28 + -1 != 0 {
              /* kuna: unstructured goto to label_1013be488 */ panic!("kuna: unstructured goto to label_1013be488");
            }
// label_1013be4bc:
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v17);
            v28 = *v18[0];
            *v18[0] = v28 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(v16);
            v28 = *v17;
            *v17 = v28 + -1;
            if v28 + -1 == 0 {
              /* kuna: unstructured goto to label_1013be4bc */ panic!("kuna: unstructured goto to label_1013be4bc");
            }
// label_1013be488:
            v28 = *v18[0];
            *v18[0] = v28 + -1;
            LORelease();
          }
          if v28 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(v18);
          }
        }
      }
      else {
        v10 = v8 as *mut u128;
        v50 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb8worktreeNtB5_13WorktreeLabelNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        v52 = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCsaMBZRxWanwt_11local_turns;
        v7 = *v1 as *mut *mut u128;
        v51 = &mut v7;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x107d96a81,&mut v10);
        v28 = v37;
        if v37 == v11 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs1OFh9V6MnaT_5gimli4read4unit14AttributeValueINtNtBR_12endian_slice11EndianSliceNtNtBT_9endianity12LittleEndianEjEE8grow_oneCs82bWklYMk3w_3std(&mut v11);
        }
        v26 = (v36 + v28 * 0x18) as *mut [u8; 16];
        *v26 = v9._0_16_;
        *(v26[1] as *mut u64) = v49;
        v37 = v28 + 1;
        v22 = *v7;
        *v7 = (v22 as i64 + -1) as *mut u128;
        LORelease();
        if v22 == 0x1 as *mut u128 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorE9drop_slowCsknDSj2gI8Pz_4gpui(&mut v7);
        }
      }
      v27 -= 0x50;
      v1 = v29;
      if !(v27 != 0) {
        break;
      }
    }
  }
  __RNvXse_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB5_8IntoIterINtCsdUSM20XaA0S_8indexmap6BucketNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB1x_6client7ReplicaNtB1v_8WorktreeEINtNtB9_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEENtNtNtB2m_3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v19);
  if v37 != 0 {
    __RINvNtCshxvaOLs88l5_5alloc3str17join_generic_copyehNtNtB4_6string6StringECsaMBZRxWanwt_11local_turns(&mut v10,v36,v37,0x107d969d5,2);
    v48 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    v7 = &mut v10;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v20,0x107d969d7,&mut v7);
    if v10 != core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v10,1);
    }
    v24 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCsjRfj4QlNGuc_5tools9ToolErrorE4fromCsaMBZRxWanwt_11local_turns(__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(v20),1);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v24;
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtB7_6string6StringENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v11);
    if v11 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v11 * 0x18,8);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCsdUSM20XaA0S_8indexmap3map8IndexMapNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1k_6client7ReplicaNtB1i_8WorktreeEEECsaMBZRxWanwt_11local_turns(&mut v6);
    return;
  }
  *(a0[2] as *mut u64) = v33;
  *(&mut a0[2][8] as *mut u64) = v34._0_8_;
  *(a0[3] as *mut u64) = v34._8_8_;
  *(&mut a0[3][8] as *mut i64) = v12;
  *(a0[4] as *mut i64) = v35;
  v3._8_8_ = v30;
  v3._0_8_ = v6;
  v4._8_8_ = v32;
  v4._0_8_ = v31;
  *a0 = v3._0_16_;
  a0[1] = v4._0_16_;
  if v11 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v11 * 0x18,8);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013be5fc; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents26attached_subagent_statuses
// Demangled: local_turns::subagents::attached_subagent_statuses
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents26attached_subagent_statuses(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut ())
{
  let mut v1: *mut u32; // x22
  let mut v2: [u8; 16]; // q1 | stack - 0x1510 | stack - 0x93 | stack - 0x97 | stack - 0x98 | stack - 0x9f | stack - 0xa0
  let mut v3: [u64; 290]; // stack - 0x2970
  let mut v4: u64; // d0 | stack - 0x1520 | stack - 0xb0 | x8 | x9
  let mut v5: *mut i64; // d0 | ram 0x109593878 | stack - 0xd0 | x26 | x27
  let mut v6: u64; // d0 | stack - 0x1520 | stack - 0xb0 | x9
  let mut v7: [*mut i64; 3]; // stack - 0x1538 | x8
  let mut v8: *mut i64; // stack - 0x1550 | x8
  let mut v9: [*mut i64; 2]; // stack - 0x1548 | x8
  let mut v10: u8; // w8
  let mut v11: i64; // tmp_ldxn | x0 | x21 | x8 | x9
  let mut v12: u64; // q0 | stack - 0x1518 | stack - 0xa8 | x8 | x9
  let mut v13: u64; // d1 | stack - 0xa0 | x8
  let mut v14: u64; // stack - 0x14f0 | stack - 0x80 | x23 | x8 | x9
  let mut v15: i64; // d0 | stack - 0xb8 | x10 | x24
  let mut v16: u64; // x11
  let mut v17: i64; // d0 | x13
  let mut v18: u64; // x12 | x22
  let mut v19: *mut i64; // stack - 0xd0 | x26 | x27
  let mut v20: *mut i64; // x27
  let mut v21: *mut i64; // x27
  let mut v22: u64; // q1 | stack - 0x98
  let mut v23: u64; // d2
  let mut v24: [u8; 16]; // q0 | x1:x0
  let mut v25: u64; // stack - 0x2060
  let mut v26: u64; // q0 | stack - 0x1518 | stack - 0xa8 | x9
  let mut v27: [u8; 16]; // q0 | stack - 0x1500 | stack - 0x90
  let mut v28: u64; // stack - 0x14f0 | stack - 0x80 | x23 | x8
  let mut v29: u64; // stack - 0x1060
  let mut v30: u64; // q0 | ram 0x109593880 | stack - 0xc8
  let mut v31: u64; // d1 | ram 0x109593888 | stack - 0xc0
  let mut v32: i64; // q1 | ram 0x109593890 | stack - 0xb8 | x24
  let mut v33: u8; // stack - 0xa8 | w9
  let mut v34: [u8; 7]; // stack - 0xa7
  let mut v35: u8; // stack - 0xa0
  let mut v36: [u8; 7]; // stack - 0x9f
  let mut v37: u8; // stack - 0x98
  let mut v38: u32; // stack - 0x97
  let mut v39: [u8; 3]; // stack - 0x93
  let mut v40: [u8; 16]; // q0 | stack - 0x1500 | stack - 0x90 | x10 | x8
  let mut v41: u64; // stack - 0x14f0 | stack - 0x80 | x23 | x8
  
  v29 = 0;
  v25 = 0;
  v3[0] = 0;
  if *((a2 as i64 + 0x408) as *mut i64) != 0 {
    v11 = 0;
    v14 = *((a2 as i64 + 0x3f8) as *mut u64);
    v15 = *((a2 as i64 + 0x3f0) as *mut i64);
    v24 = ZEXT816(0x1c1c1c1c1c1c1c1c);
    v16 = v14 & 0x38c939153294db83;
    v23 = *((v15 + v16) as *mut u64);
    v18 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == SUB161(v24,7)),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == SUB161(v24,6)),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == SUB161(v24,5)),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == SUB161(v24,4)),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == SUB161(v24,3)),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == SUB161(v24,2)),CONCAT11(-(((v23 as u64) >> 8) as u8 == SUB161(v24,1)),-(v23 as u8 == SUB161(v24,0))))))))) & 0x8080808080808080;
// label_1013be68c:
    if v18 != 0 {
      v12 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
      v12 = (v12 & 0xffff0000ffff0000) >> 0x10 | (v12 & 0xffff0000ffff) << 0x10;
      v17 = v15 + (v16 + ((LZCOUNT(v12 >> 0x20 | v12 << 0x20) as u64) >> 3) & v14) * -0x20;
      if *((v17 + -0x18) as *mut i64) == 0x38c939153294db83 && *((v17 + -0x20) as *mut i64) == -0x2b18f502dea4e8b6 {
        v1 = *((v17 + -0x10) as *mut *mut u32);
        (**((*((v17 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v1);
        if v26 != 0x38c939153294db83 || v4 != 0xd4e70afd215b174a { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860);
        }
        else {
          v24 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 as i64 + 0x28,*v1,v1[1]);
          v11 = SUB168(v24,0);
          if (v11 != 0 && ((**((SUB168(v24,8) + 0x18) as *mut *mut *const ()))(&mut v4), v26 == 0xb71ff3dc09168035 && v4 == 0x581cc5c3db726063)) {
            __RNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB5_15SubagentRuntime14latest_context(&mut v4,v11,a1);
            if v4 == 2 {
              v5 = dat_109593878;
              v30 = dat_109593880;
              v31 = dat_109593888;
              v32 = dat_109593890;
              /* kuna: unstructured goto to label_1013be9d0 */ panic!("kuna: unstructured goto to label_1013be9d0");
            }
            memcpy(v3,&mut v4,0x1450);
            __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread26attached_subagent_statuses(&mut v5,v3);
            if v32 == 0 {
              /* kuna: unstructured goto to label_1013be97c */ panic!("kuna: unstructured goto to label_1013be97c");
            }
            v20 = &mut v5[1];
            v15 = *v5;
            v18 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
            v19 = v5;
            v15 = v32;
            /* kuna: unstructured goto to label_1013be828 */ panic!("kuna: unstructured goto to label_1013be828");
          }
        }
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107d836bd,4,0x107d836f4,0x27,0x109593720); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v18 = v18 - 1 & v18;
      /* kuna: unstructured goto to label_1013be68c */ panic!("kuna: unstructured goto to label_1013be68c");
    }
    if NEON_umaxv(CONCAT17(-(((v23 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v23 as u64) >> 8) as u8 == 0xff),-(v23 as u8 == 0xff)))))))),1) & 1 == 0 {
      v11 += 8;
      v16 = v16 + v11 & v14;
      v23 = *((v15 + v16) as *mut u64);
      v18 = CONCAT17(-(((v23 as u64) >> 0x38) as u8 == SUB161(v24,7)),CONCAT16(-(((v23 as u64) >> 0x30) as u8 == SUB161(v24,6)),CONCAT15(-(((v23 as u64) >> 0x28) as u8 == SUB161(v24,5)),CONCAT14(-(((v23 as u64) >> 0x20) as u8 == SUB161(v24,4)),CONCAT13(-(((v23 as u64) >> 0x18) as u8 == SUB161(v24,3)),CONCAT12(-(((v23 as u64) >> 0x10) as u8 == SUB161(v24,2)),CONCAT11(-(((v23 as u64) >> 8) as u8 == SUB161(v24,1)),-(v23 as u8 == SUB161(v24,0))))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_1013be68c */ panic!("kuna: unstructured goto to label_1013be68c");
    }
  }
  v5 = dat_109593878;
  v30 = dat_109593880;
  v31 = dat_109593888;
  v32 = dat_109593890;
  /* kuna: unstructured goto to label_1013be9d4 */ panic!("kuna: unstructured goto to label_1013be9d4");
// label_1013be828:
  loop {
    while v18 == 0 {
      v21 = &mut v20[1];
      v17 = *v20;
      v19 = &mut v19[-0x10];
      v18 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
      v20 = v21;
    }
    v16 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
    v16 = (v16 & 0xffff0000ffff0000) >> 0x10 | (v16 & 0xffff0000ffff) << 0x10;
    v16 = LZCOUNT(v16 >> 0x20 | v16 << 0x20) & 0x78;
    v14 = *((v19 as i64 + v16 * -2 + -0x10) as *mut u64);
    v6 = *a1;
    v12 = a1[1];
    v13 = a1[2];
    v22 = a1[3];
    v34 = (v12 >> 8) as [u8; 7];
    v33 = v12 as u8;
    v36 = (v13 >> 8) as [u8; 7];
    v35 = v13 as u8;
    v39 = (v22 >> 0x28) as [u8; 3];
    v38 = (v22 >> 8) as u32;
    v37 = v22 as u8;
    v40._0_16_ = *(&mut a1[4] as *mut [u8; 16]);
    v41 = v14;
    if *((v19 as i64 + v16 * -2 + -8) as *mut u8) != 0x3 {
      v2._9_4_ = v38;
      v2._0_9_ = *(&mut a1[2] as *mut [u8; 9]);
      v2._13_3_ = v39;
      v4 = v6;
      v26 = v12;
      v27._0_16_ = v40._0_16_;
      v28 = v14;
      if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator10is_running(v11,&mut v4) & 1 != 0 { // branch-flip
// label_1013be810:
        v10 = 2;
      }
      else {
        if *((v11 + 0x180) as *mut i64) != 0 {
          v12 = v40._8_8_ ^ (((v40._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v40._0_8_ * 0x2f9836e4e44152a0);
          v12 = v6 ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0);
          v12 = v33 as u64 ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0);
          if v33 != 1 { // branch-flip
            v12 = (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0) ^ 0x14;
            v12 = CONCAT17(v35,v34) ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0);
            v13 = CONCAT17(v37,v36) ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0);
            v12 = v38 as u64;
          }
          else {
            v13 = CONCAT17(v35,v34) ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0);
            v12 = CONCAT17(v37,v36);
          }
          v12 ^= v13 * 0x517cc1b727220a95 >> 0x3b | v13 * 0x2f9836e4e44152a0;
          if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(v11 + 0x168,(v14 ^ (v12 * 0x517cc1b727220a95 >> 0x3b | v12 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,&mut v6) != 0 {
            /* kuna: unstructured goto to label_1013be810 */ panic!("kuna: unstructured goto to label_1013be810");
          }
        }
        v26 = CONCAT71(v34,v33);
        v2._1_7_ = v36;
        v2[0] = v35;
        v2[8] = v37;
        v2._9_4_ = v38;
        v2._13_3_ = v39;
        v4 = v6;
        v27._0_16_ = v40._0_16_;
        v28 = v41;
        if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(v11,&mut v4) & 1 == 0 {
          /* kuna: unstructured goto to label_1013be818 */ panic!("kuna: unstructured goto to label_1013be818");
        }
        v10 = 1;
      }
      *((v19 as i64 + v16 * -2 + -8) as *mut u8) = v10;
    }
// label_1013be818:
    v18 = v18 - 1 & v18;
    v15 -= 1;
    if !(v15 != 0) {
      break;
    }
  }
// label_1013be97c:
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCsd3o7nXBhynO_6thread6ThreadECsaMBZRxWanwt_11local_turns(v3);
  v11 = *v8;
  *v8 = v11 + -1;
  if v11 + -1 != 0 { // branch-flip
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if v11 == 1 {
      /* kuna: unstructured goto to label_1013bea24 */ panic!("kuna: unstructured goto to label_1013bea24");
    }
// label_1013be9b0:
    v11 = *v7[0];
    *v7[0] = v11 + -1;
    LORelease();
  }
  else {
    __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcNtCsaMBZRxWanwt_11local_turns14LocalTurnsHostE9drop_slowBF_(&mut v8);
    v11 = *v9[0];
    *v9[0] = v11 + -1;
    LORelease();
    if v11 != 1 {
      /* kuna: unstructured goto to label_1013be9b0 */ panic!("kuna: unstructured goto to label_1013be9b0");
    }
// label_1013bea24:
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v9);
    v11 = *v7[0];
    *v7[0] = v11 + -1;
    LORelease();
  }
  if v11 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v7);
  }
// label_1013be9d0:
// label_1013be9d4:
  *a0 = v5 as u64;
  a0[1] = v30;
  a0[2] = v31;
  a0[3] = v32;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bea78; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents26subagent_completion_result
// Demangled: local_turns::subagents::subagent_completion_result
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents26subagent_completion_result(mut a0: *mut [u8; 16], mut a1: u64, mut a2: u64)
{
  let mut v1: *mut u64; // x19
  let mut v2: [u8; 16]; // q0 | stack - 0x90 | stack - 0x98 | x1:x0 | x8
  let mut v3: u64; // stack - 0x240 | stack - 0x80 | x8
  let mut v4: *mut u64; // stack - 0x78 | x21 | x28
  let mut v5: *mut u64; // stack - 0x78 | x22
  let mut v6: [u8; 72]; // stack - 0x230
  let mut v7: i64; // stack - 0x240 | stack - 0x80 | x1 | x8
  let mut v8: i64; // stack - 0x98 | x8
  let mut v9: [u8; 280]; // stack - 0x1e8
  let mut v10: [u8; 56]; // stack - 0xd0
  let mut v11: u64; // x1 | x24
  let mut v12: i64; // stack - 0x88 | x23
  let mut v13: i64; // stack - 0x88 | x23
  let mut v14: i64; // stack - 0x90 | x26
  let mut v15: *mut u64; // stack - 0x78 | x21 | x28
  let mut v16: i64; // stack - 0x90 | x26
  let mut v17: i64; // stack - 0x88 | x23 | x8
  let mut v18: *mut u64; // stack - 0x78 | x21 | x22 | x28
  let mut v19: i64; // stack - 0x70 | x1 | x8
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread15buffer_snapshot(v6);
  v8 = 0;
  v16 = 1;
  v17 = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16request_messagesNtB7_6Thread36final_assistant_message_prose_ranges(&mut v7,a1,a2,v6);
  v4 = v18;
  v3 = v7;
  if v19 != 0 {
    v12 = 0;
    v14 = 1;
    v1 = &mut v18[v19 * 2];
    v15 = v18;
    loop {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13text_in_range(&mut v7,a1,*v15,v15[1]);
      v5 = v18;
      v2._0_16_ = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsaMBZRxWanwt_11local_turns(v18,v19);
      v11 = SUB168(v2._0_16_,8);
      if v11 != 0 {
        v13 = 0;
        if v12 != 0 {
          if ((v8 - v12) as u64) < 2 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(&mut v8,v12,2,1,1);
            v12 = v17;
            v14 = v16;
          }
          *((v14 + v12) as *mut u16) = 0xa0a;
          v13 = v12 + 2;
          v17 = v13;
        }
        if ((v8 - v13) as u64) < v11 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(&mut v8,v13,v11,1,1);
          v13 = v17;
        }
        v14 = v16;
        memcpy((v16 + v13) as *mut (),SUB168(v2._0_16_,0),v11);
        v12 = v13 + v11;
        v17 = v12;
      }
      if v7 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v7,1);
      }
      v15 = &mut v15[2];
      if !(v15 != v1) {
        break;
      }
    }
  }
  if v3 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v3 << 4,8);
  }
  v2._8_8_ = v16;
  v2._0_8_ = v8;
  *a0 = v2._0_16_;
  *(a0[1] as *mut i64) = v17;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v9);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsaMBZRxWanwt_11local_turns(v10);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bec2c; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents30completion_replay_error_report
// Demangled: local_turns::subagents::completion_replay_error_report
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents30completion_replay_error_report(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: u64; // stack - 0xa0 | x20
  let mut v2: u64; // stack - 0x98 | x21
  let mut v3: [u8; 16]; // stack - 0x350
  let mut v4: [i64; 2]; // stack - 0x1d0 | x8
  let mut v5: [u8; 16]; // q0 | ram 0x107805e60 | stack - 0xa0 | x20 | x21
  let mut v6: *mut u8; // stack - 0x300 | x21
  let mut v7: u8; // stack - 0x51
  let mut v8: *mut u8; // stack - 0x90 | x0 | x22
  let mut v9: *mut (); // stack - 0x2f0 | x0 | x23
  let mut v10: u64; // x24
  let mut v11: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x340
  let mut v12: u64; // d0 | stack - 0x1b0 | stack - 0x330
  let mut v13: u64; // q0 | stack - 0x1a8 | stack - 0x328
  let mut v14: u64; // d1 | stack - 0x1a0 | stack - 0x320
  let mut v15: u64; // q1 | stack - 0x198 | stack - 0x318
  let mut v16: u64; // stack - 0x190 | stack - 0x310 | x8
  let mut v17: u64; // stack - 0x2f8
  let mut v18: *mut (); // stack - 0x2f0 | x0 | x23
  let mut v19: u64; // stack - 0x2e8
  let mut v20: [u8; 16]; // q0 | stack - 0x1c0
  let mut v21: u64; // d0 | stack - 0x1b0
  let mut v22: u64; // q0 | stack - 0x1a8
  let mut v23: u64; // d1 | stack - 0x1a0
  let mut v24: u64; // q1 | stack - 0x198
  let mut v25: u64; // stack - 0x190 | x8
  let mut v26: *mut u8; // stack - 0x90 | x0 | x22
  let mut v27: u64; // stack - 0x88
  
  __RNvNtCsd3o7nXBhynO_6thread9worktrees34history_replay_diagnostic_metadata(v4);
  if v4[0] == -1 {
// label_1013bed60:
    *a0 = 2;
    a0[1] = 0;
    return;
  }
  v12 = v21;
  v13 = v22;
  v14 = v23;
  v15 = v24;
  v16 = v25;
  v11._0_16_ = v20._0_16_;
  __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newReECsaMBZRxWanwt_11local_turns(v4,_Delta_encountered_an_internal_error_loading_the_subagent_s_saved_changes__Its_work_has_been_retained__not_discarded__Continue_in_other_threads_or_contact_us_for_recovery_help_subagent_merge_invalid_historyissue_codehistory_replaysource_child_thread_idhistory_idtimeline_idpartial_jsonTimelineIdHistoryVersionFileIdworktree_idHistoryIdAttachedSubagentRuntimeIdroot_thread_idsubagent_idWorktreeIdReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupporteda_Display_implementation_returned_an_error_unexpectedlyAttachedSubagentRefErrorWorktreeLabelDeltaoverflow_when_adding_durations_,0xaf,0x109597750);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e,1) as *mut u8;
  if v8 != core::ptr::null_mut__ {
    *(v8 as *mut u64) = s_107d96aaa._175_8_;
    *(&mut v8[8] as *mut u64) = CONCAT26(s_107d96aaa._189_2_,s_107d96aaa._183_6_);
    *(&mut v8[0xe] as *mut u64) = CONCAT62(s_107d96aaa._191_6_,s_107d96aaa._189_2_);
    *(&mut v8[0x16] as *mut u64) = s_107d96aaa._197_8_;
    v5._0_16_ = dat_107805e60;
    v26 = v8;
    v27 = 0x1e;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(&mut v6,v4,_issue_codehistory_replaysource_child_thread_idhistory_idtimeline_idpartial_jsonTimelineIdHistoryVersionFileIdworktree_idHistoryIdAttachedSubagentRuntimeIdroot_thread_idsubagent_idWorktreeIdReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupporteda_Display_implementation_returned_an_error_unexpectedlyAttachedSubagentRefErrorWorktreeLabelDeltaoverflow_when_adding_durations_,10,v5);
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport36with_identifying_diagnostic_metadata(v4,&mut v6,_history_replaysource_child_thread_idhistory_idtimeline_idpartial_jsonTimelineIdHistoryVersionFileIdworktree_idHistoryIdAttachedSubagentRuntimeIdroot_thread_idsubagent_idWorktreeIdReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupporteda_Display_implementation_returned_an_error_unexpectedlyAttachedSubagentRefErrorWorktreeLabelDeltaoverflow_when_adding_durations_,0xe,v3);
    v5._0_16_ = ZEXT816(1) << 0x40;
    v26 = core::ptr::null_mut__;
    v18 = 0x60000020 as *mut ();
    v17 = 0x109597918;
    v6 = v5;
    if __RNvXs4_Csd3o7nXBhynO_6threadNtB5_8ThreadIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a2,&mut v6) == 0 {
      v8 = v26;
      if 0 <= (v26 as i64) { // branch-flip
        v1 = v5._0_8_;
        v2 = v5._8_8_;
        if v26 == core::ptr::null_mut__ {
          v9 = 0x1 as *mut ();
// label_1013beda4:
          v6 = 0x8000000000000003 as *mut u8;
          v17 = v8 as u64;
          v19 = v8 as u64;
          v18 = v9;
          __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport36with_identifying_diagnostic_metadata(a0,v4,_source_child_thread_idhistory_idtimeline_idpartial_jsonTimelineIdHistoryVersionFileIdworktree_idHistoryIdAttachedSubagentRuntimeIdroot_thread_idsubagent_idWorktreeIdReplicationPackDownloadsUnavailableUnsupportedReplicationPackFormatformat_versionReplicationPackPlanTooLargeUnsupporteda_Display_implementation_returned_an_error_unexpectedlyAttachedSubagentRefErrorWorktreeLabelDeltaoverflow_when_adding_durations_,0x16,&mut v6);
          if v1 == 0 {
            return;
          }
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = 1;
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,1) as *mut ();
        if v9 != core::ptr::null_mut__ {
          memcpy(v9,v2 as *mut (),v8 as u64);
          /* kuna: unstructured goto to label_1013beda4 */ panic!("kuna: unstructured goto to label_1013beda4");
        }
      }
      else {
        v10 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v8);
      /* kuna: unstructured goto to label_1013bed60 */ panic!("kuna: unstructured goto to label_1013bed60");
    }
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyAttachedSubagentRefErrorWorktreeLabelDeltaoverflow_when_adding_durations_,0x37,&mut v7,0x109597498,0x109597948);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1e); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bee2c; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents33attached_subagent_has_active_work
// Demangled: local_turns::subagents::attached_subagent_has_active_work
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents33attached_subagent_has_active_work(mut a0: *mut u64, mut a1: *mut ()) -> u64 // return-dupe x5
{
  let mut v1: *mut u32; // x21
  let mut v2: u64; // tmp
  let mut v3: u64; // d0 | stack - 0x80 | x8
  let mut v4: i64; // x0 | x20 | x8
  let mut v5: u64; // x12 | x8 | x9
  let mut v6: u64; // x9
  let mut v7: i64; // x10
  let mut v8: u64; // x11 | x8 | x9
  let mut v9: i64; // x13
  let mut v10: u64; // d2
  let mut v11: [u8; 16]; // q0 | x1:x0
  let mut v12: u64; // q0 | stack - 0x78 | x9
  let mut v13: [u8; 16]; // q1 | stack - 0x70
  let mut v14: [u8; 16]; // q0 | stack - 0x60
  let mut v15: u64; // stack - 0x50 | x8
  
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
    return 0;
  }
  v4 = 0;
  v6 = *((a1 as i64 + 0x3f8) as *mut u64);
  v7 = *((a1 as i64 + 0x3f0) as *mut i64);
  v11 = ZEXT816(0x1c1c1c1c1c1c1c1c);
  v8 = v6 & 0x38c939153294db83;
  v10 = *((v7 + v8) as *mut u64);
  v5 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == SUB161(v11,7)),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == SUB161(v11,6)),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == SUB161(v11,5)),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == SUB161(v11,4)),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == SUB161(v11,3)),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == SUB161(v11,2)),CONCAT11(-(((v10 as u64) >> 8) as u8 == SUB161(v11,1)),-(v10 as u8 == SUB161(v11,0))))))))) & 0x8080808080808080;
  loop {
    if v5 == 0 {
      if NEON_umaxv(CONCAT17(-(((v10 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v10 as u64) >> 8) as u8 == 0xff),-(v10 as u8 == 0xff)))))))),1) & 1 == 0 {
        v4 += 8;
        v8 = v8 + v4 & v6;
        v10 = *((v7 + v8) as *mut u64);
        v5 = CONCAT17(-(((v10 as u64) >> 0x38) as u8 == SUB161(v11,7)),CONCAT16(-(((v10 as u64) >> 0x30) as u8 == SUB161(v11,6)),CONCAT15(-(((v10 as u64) >> 0x28) as u8 == SUB161(v11,5)),CONCAT14(-(((v10 as u64) >> 0x20) as u8 == SUB161(v11,4)),CONCAT13(-(((v10 as u64) >> 0x18) as u8 == SUB161(v11,3)),CONCAT12(-(((v10 as u64) >> 0x10) as u8 == SUB161(v11,2)),CONCAT11(-(((v10 as u64) >> 8) as u8 == SUB161(v11,1)),-(v10 as u8 == SUB161(v11,0))))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v2 = (v5 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v5 >> 7 & 0xff00ff00ff00ff) << 8;
    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
    v9 = v7 + (v8 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v6) * -0x20;
    if *((v9 + -0x18) as *mut i64) == 0x38c939153294db83 && *((v9 + -0x20) as *mut i64) == -0x2b18f502dea4e8b6 {
      v1 = *((v9 + -0x10) as *mut *mut u32);
      (**((*((v9 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v3,v1);
      if v12 != 0x38c939153294db83 || v3 != 0xd4e70afd215b174a { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860);
      }
      else {
        v11 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,*v1,v1[1]);
        v4 = SUB168(v11,0);
        if (v4 != 0 && ((**((SUB168(v11,8) + 0x18) as *mut *mut *const ()))(&mut v3), v12 == -0x48e00c23f6e97fcb && v3 == 0x581cc5c3db726063)) {
          v3 = *a0;
          v12 = a0[1];
          v13._0_16_ = *(&mut a0[2] as *mut [u8; 16]);
          v14._0_16_ = *(&mut a0[4] as *mut [u8; 16]);
          v15 = a0[6];
          if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator9is_queued(v4,&mut v3) & 1 != 0 {
            return 1;
          }
          v3 = *a0;
          v12 = a0[1];
          v13._0_16_ = *(&mut a0[2] as *mut [u8; 16]);
          v14._0_16_ = *(&mut a0[4] as *mut [u8; 16]);
          v15 = a0[6];
          if __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator10is_running(v4,&mut v3) & 1 == 0 {
            if *((v4 + 0x180) as *mut i64) != 0 {
              v5 = a0[5] ^ (a0[4] * 0x517cc1b727220a95 >> 0x3b | a0[4] * 0x2f9836e4e44152a0);
              v5 = *a0 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              v5 = *(&mut a0[1] as *mut u8) as u64 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              if *(&mut a0[1] as *mut u8) != 1 { // branch-flip
                v5 = (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0) ^ 0x14;
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v5 = *((a0 as i64 + 0x11) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x19) as *mut u32) as u64;
              }
              else {
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x11) as *mut u64);
              }
              v8 ^= v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0;
              v5 = a0[6];
              if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(v4 + 0x168,(v5 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a0) != 0 {
                return 1;
              }
            }
            if *((v4 + 0x1a0) as *mut i64) != 0 {
              v5 = a0[5] ^ (a0[4] * 0x517cc1b727220a95 >> 0x3b | a0[4] * 0x2f9836e4e44152a0);
              v5 = *a0 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              v5 = *(&mut a0[1] as *mut u8) as u64 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              if *(&mut a0[1] as *mut u8) != 1 { // branch-flip
                v5 = (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0) ^ 0x14;
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v5 = *((a0 as i64 + 0x11) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x19) as *mut u32) as u64;
              }
              else {
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x11) as *mut u64);
              }
              v8 ^= v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0;
              v5 = a0[6];
              if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents21AutomaticSubagentLoadEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0EB1U_(v4 + 0x188,(v5 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a0) != 0 {
                return 1;
              }
            }
            if *((v4 + 0x1c0) as *mut i64) != 0 {
              v5 = a0[5] ^ (a0[4] * 0x517cc1b727220a95 >> 0x3b | a0[4] * 0x2f9836e4e44152a0);
              v5 = *a0 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              v5 = *(&mut a0[1] as *mut u8) as u64 ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
              if *(&mut a0[1] as *mut u8) != 1 { // branch-flip
                v5 = (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0) ^ 0x14;
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v5 = *((a0 as i64 + 0x11) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x19) as *mut u32) as u64;
              }
              else {
                v5 = *((a0 as i64 + 9) as *mut u64) ^ (v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0);
                v8 = *((a0 as i64 + 0x11) as *mut u64);
              }
              v8 ^= v5 * 0x517cc1b727220a95 >> 0x3b | v5 * 0x2f9836e4e44152a0;
              v5 = a0[6];
              if __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1Q_E0ECsaMBZRxWanwt_11local_turns(v4 + 0x1a8,(v5 ^ (v8 * 0x517cc1b727220a95 >> 0x3b | v8 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,a0) != 0 {
                return 1;
              }
            }
            return __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdINtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtCs8Mbv00yxnRz_4core6result6ResultNtNtCsaMBZRxWanwt_11local_turns9subagents27StopAttachedSubagentOutcomeINtNtB1T_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEINtNtB3f_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EB3Q_(v4 + 0x1c8,a0);
          }
          return 1;
        }
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107d836bd,4,0x107d836f4,0x27,0x109593720); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v5 = v5 - 1 & v5;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bf22c; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents33has_active_attached_subagent_work
// Demangled: local_turns::subagents::has_active_attached_subagent_work
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents33has_active_attached_subagent_work(mut a0: *mut [u8; 16], mut a1: *mut ()) -> u64 // return-dupe x2
{
  let mut v1: u64; // x12
  let mut v2: *mut u32; // x21
  let mut v3: u64; // tmp
  let mut v4: i64; // stack - 0x220 | x8
  let mut v5: i64; // d0 | stack - 0x70 | x0 | x20
  let mut v6: [u8; 16]; // q0 | stack - 0xa8
  let mut v7: i64; // stack - 0x178 | x8
  let mut v8: i64; // stack - 0x70 | x0 | x20 | x8
  let mut v9: u64; // x9
  let mut v10: i64; // d0 | x10
  let mut v11: u64; // x11
  let mut v12: i64; // x13
  let mut v13: [u8; 16]; // q0
  let mut v14: [u8; 16]; // d2 | q2 | x1:x0
  let mut v15: i64; // stack - 0x218 | x9
  let mut v16: *mut i64; // stack - 0x170 | x8
  let mut v17: u64; // stack - 0x168 | x15
  let mut v18: *mut i64; // stack - 0x160 | x10
  let mut v19: i64; // stack - 0x158 | x9
  let mut v20: u64; // stack - 0x150 | x11
  let mut v21: *mut i64; // stack - 0x148 | x12
  let mut v22: u64; // stack - 0x140 | x16
  let mut v23: *mut i64; // stack - 0x138 | x17
  let mut v24: i64; // stack - 0x130 | x13
  let mut v25: u64; // stack - 0x128 | x0
  let mut v26: *mut i64; // stack - 0x120 | x1 | x3
  let mut v27: u64; // stack - 0x118 | x4
  let mut v28: *mut i64; // stack - 0x110 | x3
  let mut v29: i64; // stack - 0x108 | x2
  let mut v30: u64; // stack - 0x100 | x1
  let mut v31: *mut i64; // stack - 0xf8 | x2
  let mut v32: u64; // stack - 0xf0 | x3
  let mut v33: *mut i64; // stack - 0xe8 | x4
  let mut v34: i64; // stack - 0xe0 | x1
  let mut v35: u64; // stack - 0xd8 | x5
  let mut v36: *mut i64; // stack - 0xd0 | x1
  let mut v37: u64; // stack - 0xc8 | x3
  let mut v38: *mut i64; // stack - 0xc0 | x4
  let mut v39: i64; // stack - 0xb8 | x2
  let mut v40: u64; // stack - 0xb0 | x14
  let mut v41: [u8; 16]; // q1 | stack - 0x98
  let mut v42: [u8; 16]; // q2 | stack - 0x88
  let mut v43: u64; // q0 | stack - 0x68
  let mut v44: [u8; 16]; // q1 | stack - 0x60
  let mut v45: [u8; 16]; // q0 | stack - 0x50
  
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
    return 0;
  }
  v8 = 0;
  v9 = *((a1 as i64 + 0x3f8) as *mut u64);
  v10 = *((a1 as i64 + 0x3f0) as *mut i64);
  v13 = ZEXT816(0x1c1c1c1c1c1c1c1c);
  v11 = v9 & 0x38c939153294db83;
  v14._0_8_ = *((v10 + v11) as *mut u64);
  v14._8_8_ = 0;
  v1 = CONCAT17(-((v14._0_8_ >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-((v14._0_8_ >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-((v14._0_8_ >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-((v14._0_8_ >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-((v14._0_8_ >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-((v14._0_8_ >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-((v14._0_8_ >> 8) as u8 == SUB161(v13,1)),-(v14._0_8_ as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v14._0_16_,7) == 0xff),CONCAT16(-(SUB161(v14._0_16_,6) == 0xff),CONCAT15(-(SUB161(v14._0_16_,5) == 0xff),CONCAT14(-(SUB161(v14._0_16_,4) == 0xff),CONCAT13(-(SUB161(v14._0_16_,3) == 0xff),CONCAT12(-(SUB161(v14._0_16_,2) == 0xff),CONCAT11(-(SUB161(v14._0_16_,1) == 0xff),-(SUB161(v14._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v8 += 8;
        v11 = v11 + v8 & v9;
        v14._0_8_ = *((v10 + v11) as *mut u64);
        v14._8_8_ = 0;
        v1 = CONCAT17(-((v14._0_8_ >> 0x38) as u8 == SUB161(v13,7)),CONCAT16(-((v14._0_8_ >> 0x30) as u8 == SUB161(v13,6)),CONCAT15(-((v14._0_8_ >> 0x28) as u8 == SUB161(v13,5)),CONCAT14(-((v14._0_8_ >> 0x20) as u8 == SUB161(v13,4)),CONCAT13(-((v14._0_8_ >> 0x18) as u8 == SUB161(v13,3)),CONCAT12(-((v14._0_8_ >> 0x10) as u8 == SUB161(v13,2)),CONCAT11(-((v14._0_8_ >> 8) as u8 == SUB161(v13,1)),-(v14._0_8_ as u8 == SUB161(v13,0))))))))) & 0x8080808080808080;
        continue;
      }
      return 0;
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v12 = v10 + (v11 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v12 + -0x18) as *mut i64) == 0x38c939153294db83 && *((v12 + -0x20) as *mut i64) == -0x2b18f502dea4e8b6 {
      v2 = *((v12 + -0x10) as *mut *mut u32);
      (**((*((v12 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v4,v2);
      if v15 != 0x38c939153294db83 || v4 != -0x2b18f502dea4e8b6 { // branch-flip
        __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860);
      }
      else {
        v14._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 as i64 + 0x28,*v2,v2[1]);
        v8 = SUB168(v14._0_16_,0);
        if (v8 != 0 && ((**((SUB168(v14._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v4), v15 == -0x48e00c23f6e97fcb && v4 == 0x581cc5c3db726063)) {
          v5 = *(*a0 as *mut i64);
          v43 = *((*a0 as i64 + 8) as *mut u64);
          v44._0_16_ = a0[1];
          v45._0_16_ = a0[2];
          __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator20runtime_ids_for_root(&mut v4,v8,&mut v5);
          v16 = *((v8 + 0x168) as *mut *mut i64);
          v40 = *((v8 + 0x160) as *mut u64);
          v19 = v16 as i64 + *((v8 + 0x170) as *mut i64) + 1;
          v10 = *v16;
          v18 = &mut v16[1];
          v17 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v20 = *((v8 + 0x180) as *mut u64);
          v21 = *((v8 + 0x188) as *mut *mut i64);
          v24 = v21 as i64 + *((v8 + 400) as *mut i64) + 1;
          v10 = *v21;
          v23 = &mut v21[1];
          v22 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v25 = *((v8 + 0x1a0) as *mut u64);
          v26 = *((v8 + 0x1a8) as *mut *mut i64);
          v29 = v26 as i64 + *((v8 + 0x1b0) as *mut i64) + 1;
          v28 = &mut v26[1];
          v10 = *v26;
          v27 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v30 = *((v8 + 0x1c0) as *mut u64);
          v31 = *((v8 + 0x1c8) as *mut *mut i64);
          v34 = v31 as i64 + *((v8 + 0x1d0) as *mut i64) + 1;
          v10 = *v31;
          v33 = &mut v31[1];
          v32 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v35 = *((v8 + 0x1e0) as *mut u64);
          v36 = *((v8 + 0x148) as *mut *mut i64);
          v39 = v36 as i64 + *((v8 + 0x150) as *mut i64) + 1;
          v10 = *v36;
          v38 = &mut v36[1];
          v37 = CONCAT17(-(0 <= v10),CONCAT16(-(b'\0' <= (((v10 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v10 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v10 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v10 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v10 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v10 as u64) >> 8) as u8)),-(b'\0' <= (v10 as u8))))))))) & 0x8080808080808080;
          v7 = 1;
          v6._0_16_ = *a0;
          v41._0_16_ = a0[1];
          v42._0_16_ = a0[2];
          v5 = v8;
          if v4 != -1 {
            if __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chainINtB5_5ChainINtNtB7_6filter6FilterINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdyENCNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB3o_28SubagentExecutionCoordinator20runtime_ids_for_root0EINtNtB7_7flatten7FlattenINtNtBb_6option8IntoIterRINtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque8VecDequeB2e_EEEENtNtNtB9_6traits8iterator8Iterator8try_folduNCINvNtB7_6copied13copy_try_foldB2e_uINtNtNtBb_3ops12control_flow11ControlFlowuEQNCINvNvB74_3any5checkB2e_NCNvMs1_NtCsaMBZRxWanwt_11local_turns9subagentsNtB9C_15SubagentRuntime15has_active_work0E0E0B8n_EB9E_(&mut v4,&mut v5) & 1 != 0 {
              return 1;
            }
            v4 = -1;
            if v7 == -2 {
              return 0;
            }
          }
          return __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters5chainINtB5_5ChainIBP_IBP_IBP_INtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysNtNtCsd3o7nXBhynO_6thread9subagents25AttachedSubagentRuntimeIdNtNtCsaMBZRxWanwt_11local_turns9subagents18ActiveSubagentTurnEIB1d_B24_NtB36_21AutomaticSubagentLoadEEIB1d_B24_INtNtCshe69um9x0vu_9scheduler8executor4TaskuEEEIB1d_B24_INtNtCshxvaOLs88l5_5alloc3vec3VecINtNtCs5IxHEF41lnq_15futures_channel7oneshot6SenderINtNtBb_6result6ResultNtB36_27StopAttachedSubagentOutcomeINtNtB5Q_4sync3ArcNtCs6SvTSpOxgPN_6anyhow5ErrorEEEEEEIB1d_B24_NtB36_17ScheduledSubagentEENtNtNtB9_6traits8iterator8Iterator8try_folduNCINvNtB7_6filter15filter_try_foldRB24_uINtNtNtBb_3ops12control_flow11ControlFlowuENCNvMs1_B36_NtB36_15SubagentRuntime20runtime_ids_for_root0NCINvNtB7_6copied13copy_try_foldB24_uBaP_NCINvNvB9t_3any5checkB24_NCNvBbA_15has_active_work0E0E0E0BaP_EB38_(&mut v7,v6,v5);
        }
      }
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x107d836bd,4,0x107d836f4,0x27,0x109593720); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1013bf568; symbol: __RNvNtCsaMBZRxWanwt_11local_turns9subagents7runtime
// Demangled: local_turns::subagents::runtime
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsaMBZRxWanwt_11local_turns9subagents7runtime(mut a0: *mut u64, mut a1: *mut ()) // return-dupe
{
  let mut v1: u64; // x12
  let mut v2: u64; // x20
  let mut v3: u64; // tmp
  let mut v4: [u8; 32]; // stack - 0x2d0
  let mut v5: i64; // stack - 0x2b0 | x8
  let mut v6: u64; // d1 | stack - 0x70
  let mut v7: [u8; 16]; // d1 | q0 | q1 | ram 0x107d96e70 | stack - 0xa8 | x0
  let mut v8: *mut (); // d0 | stack - 0xb0 | x0 | x20
  let mut v9: u64; // x8
  let mut v10: i64; // x9
  let mut v11: i64; // tmp_ldxn | x10 | x21 | x8
  let mut v12: u64; // x11
  let mut v13: i64; // x13
  let mut v14: u32; // w21
  let mut v15: u32; // w22
  let mut v16: [u8; 16]; // d2 | q0 | q2
  let mut v17: [u8; 16]; // d2 | q0 | q2 | x1:x0
  let mut v18: i64; // stack - 0x2a8 | x9
  let mut v19: [u8; 16]; // q0 | ram 0x109593878 | stack - 0x188
  let mut v20: [u8; 16]; // q1 | ram 0x109593888 | stack - 0x178
  let mut v21: [u8; 16]; // q0 | ram 0x109593878 | stack - 0x168
  let mut v22: [u8; 16]; // q1 | ram 0x109593888 | stack - 0x158
  let mut v23: [u8; 16]; // q0 | ram 0x109593878 | stack - 0x148
  let mut v24: [u8; 16]; // q1 | ram 0x109593888 | stack - 0x138
  let mut v25: [u8; 16]; // q0 | ram 0x109593878 | stack - 0x128
  let mut v26: [u8; 16]; // q1 | ram 0x109593888 | stack - 0x118
  let mut v27: [u8; 16]; // q0 | ram 0x109593878 | stack - 0x108
  let mut v28: [u8; 16]; // q1 | ram 0x109593888 | stack - 0xf8
  let mut v29: [u8; 16]; // q0 | ram 0x109593878 | stack - 0xe8
  let mut v30: [u8; 16]; // q1 | ram 0x109593888 | stack - 0xd8
  let mut v31: u64; // stack - 0xc8
  let mut v32: u64; // stack - 0xc0
  let mut v33: u64; // d0 | q1 | stack - 0x98
  let mut v34: u64; // d1 | stack - 0x70 | stack - 0x90
  let mut v35: u64; // q1 | stack - 0x68 | stack - 0x88
  let mut v36: [u8; 16]; // q2 | stack - 0x60 | stack - 0x80
  let mut v37: u64; // q1 | stack - 0x68
  let mut v38: [u8; 16]; // q2 | stack - 0x60
  
  if *((a1 as i64 + 0x408) as *mut i64) == 0 {
    v14 = 8;
    v15 = 4;
// label_1013bf760:
    *((a1 as i64 + 0x568) as *mut i64) = *((a1 as i64 + 0x568) as *mut i64) + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCsaMBZRxWanwt_11local_turns9subagents15SubagentRuntimeEB1a_(v4,a1 as i64 + 0x28);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v6,v4);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v7,v4);
    v8 = a1;
    __RNvMs0_NtCs9gzNNEMJy83_12delta_runner20subagent_coordinatorNtB5_28SubagentExecutionCoordinator3new(&mut v5,v15,v14);
    v19._0_16_ = dat_109593878;
    v20._0_16_ = dat_109593888;
    v21._0_16_ = dat_109593878;
    v22._0_16_ = dat_109593888;
    v23._0_16_ = dat_109593878;
    v24._0_16_ = dat_109593888;
    v25._0_16_ = dat_109593878;
    v26._0_16_ = dat_109593888;
    v27._0_16_ = dat_109593878;
    v28._0_16_ = dat_109593888;
    v29._0_16_ = dat_109593878;
    v30._0_16_ = dat_109593888;
    v31 = 1;
    v32 = 1;
    if v7._8_8_ != -1 {
      v11 = *((v7._8_8_ + 8) as *mut i64);
      *((v7._8_8_ + 8) as *mut i64) = v11 + -1;
      LORelease();
      if v11 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,0x50,8);
      }
    }
    if *((a1 as i64 + 0x148) as *mut i64) != 0 { // branch-flip
      v33 = *((*((a1 as i64 + 0x140) as *mut i64) + *((a1 as i64 + 0x148) as *mut i64) * 8 + -8) as *mut u64);
    }
    else {
      v33 = 0;
    }
    v34 = v6;
    v35 = v37;
    v36._0_16_ = v38._0_16_;
    v7._0_16_ = dat_107d96e70;
    v8 = CONCAT44(v8._4_4_,5) as *mut ();
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(a1,&mut v8);
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCsaMBZRxWanwt_11local_turns9subagents15SubagentRuntimeEB19_(&mut v8,a1 as i64 + 0x28,v4,&mut v5);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(a1);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v5,&mut v8);
    v17._0_16_ = __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App14observe_globalNtCse8sEpx4w0MC_14delta_settings8SettingsNCNvNtCsaMBZRxWanwt_11local_turns9subagents7runtimes_0EB1F_(a1,&mut v5);
    __RNvMs0_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12Subscription6detach(SUB168(v17._0_16_,0),SUB168(v17._0_16_,8));
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v5,&mut v8);
    __RINvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB6_3App10set_globalNtNtCsaMBZRxWanwt_11local_turns9subagents21GlobalSubagentRuntimeEBU_(a1,&mut v5);
    *a0 = v8 as u64;
    a0[1] = v7._0_8_;
    a0[2] = v7._8_8_;
    a0[3] = v33;
    return;
  }
  v11 = 0;
  v9 = *((a1 as i64 + 0x3f8) as *mut u64);
  v10 = *((a1 as i64 + 0x3f0) as *mut i64);
  v16._0_16_ = ZEXT816(0x1c1c1c1c1c1c1c1c);
  v12 = v9 & 0x38c939153294db83;
  v17._0_8_ = *((v10 + v12) as *mut u64);
  v17._8_8_ = 0;
  v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v16._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v16._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v16._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v16._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v16._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v16._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v16._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v16._0_16_,0))))))))) & 0x8080808080808080;
// label_1013bf5dc:
  if v1 != 0 {
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v13 = v10 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v13 + -0x18) as *mut i64) == 0x38c939153294db83 && *((v13 + -0x20) as *mut i64) == -0x2b18f502dea4e8b6 {
      v2 = *((v13 + -0x10) as *mut u64);
      (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v2);
      if v18 == 0x38c939153294db83 && v5 == -0x2b18f502dea4e8b6 {
        __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v2);
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v1 = v1 - 1 & v1;
    /* kuna: unstructured goto to label_1013bf5dc */ panic!("kuna: unstructured goto to label_1013bf5dc");
  }
  if NEON_umaxv(CONCAT17(-(SUB161(v17._0_16_,7) == 0xff),CONCAT16(-(SUB161(v17._0_16_,6) == 0xff),CONCAT15(-(SUB161(v17._0_16_,5) == 0xff),CONCAT14(-(SUB161(v17._0_16_,4) == 0xff),CONCAT13(-(SUB161(v17._0_16_,3) == 0xff),CONCAT12(-(SUB161(v17._0_16_,2) == 0xff),CONCAT11(-(SUB161(v17._0_16_,1) == 0xff),-(SUB161(v17._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
    v11 += 8;
    v12 = v12 + v11 & v9;
    v17._0_8_ = *((v10 + v12) as *mut u64);
    v17._8_8_ = 0;
    v1 = CONCAT17(-((v17._0_8_ >> 0x38) as u8 == SUB161(v16._0_16_,7)),CONCAT16(-((v17._0_8_ >> 0x30) as u8 == SUB161(v16._0_16_,6)),CONCAT15(-((v17._0_8_ >> 0x28) as u8 == SUB161(v16._0_16_,5)),CONCAT14(-((v17._0_8_ >> 0x20) as u8 == SUB161(v16._0_16_,4)),CONCAT13(-((v17._0_8_ >> 0x18) as u8 == SUB161(v16._0_16_,3)),CONCAT12(-((v17._0_8_ >> 0x10) as u8 == SUB161(v16._0_16_,2)),CONCAT11(-((v17._0_8_ >> 8) as u8 == SUB161(v16._0_16_,1)),-(v17._0_8_ as u8 == SUB161(v16._0_16_,0))))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1013bf5dc */ panic!("kuna: unstructured goto to label_1013bf5dc");
  }
  v11 = 0;
  v17._0_16_ = ZEXT816(0x6363636363636363);
  v14 = 8;
  v15 = 4;
  v12 = v9 & 0xc71ac4e68ddd59f2;
  v16._0_8_ = *((v10 + v12) as *mut u64);
  v16._8_8_ = 0;
  v1 = CONCAT17(-((v16._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v16._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v16._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v16._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v16._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v16._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v16._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v16._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
  loop {
    if v1 == 0 {
      if NEON_umaxv(CONCAT17(-(SUB161(v16._0_16_,7) == 0xff),CONCAT16(-(SUB161(v16._0_16_,6) == 0xff),CONCAT15(-(SUB161(v16._0_16_,5) == 0xff),CONCAT14(-(SUB161(v16._0_16_,4) == 0xff),CONCAT13(-(SUB161(v16._0_16_,3) == 0xff),CONCAT12(-(SUB161(v16._0_16_,2) == 0xff),CONCAT11(-(SUB161(v16._0_16_,1) == 0xff),-(SUB161(v16._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        v11 += 8;
        v12 = v12 + v11 & v9;
        v16._0_8_ = *((v10 + v12) as *mut u64);
        v16._8_8_ = 0;
        v1 = CONCAT17(-((v16._0_8_ >> 0x38) as u8 == SUB161(v17._0_16_,7)),CONCAT16(-((v16._0_8_ >> 0x30) as u8 == SUB161(v17._0_16_,6)),CONCAT15(-((v16._0_8_ >> 0x28) as u8 == SUB161(v17._0_16_,5)),CONCAT14(-((v16._0_8_ >> 0x20) as u8 == SUB161(v17._0_16_,4)),CONCAT13(-((v16._0_8_ >> 0x18) as u8 == SUB161(v17._0_16_,3)),CONCAT12(-((v16._0_8_ >> 0x10) as u8 == SUB161(v17._0_16_,2)),CONCAT11(-((v16._0_8_ >> 8) as u8 == SUB161(v17._0_16_,1)),-(v16._0_8_ as u8 == SUB161(v17._0_16_,0))))))))) & 0x8080808080808080;
        continue;
      }
      /* kuna: unstructured goto to label_1013bf760 */ panic!("kuna: unstructured goto to label_1013bf760");
    }
    v3 = (v1 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v1 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v13 = v10 + (v12 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v9) * -0x20;
    if *((v13 + -0x18) as *mut i64) == -0x38e53b197222a60e && *((v13 + -0x20) as *mut i64) == -0x2d620ed814110a65 {
      v11 = *((v13 + -0x10) as *mut i64);
      (**((*((v13 + -8) as *mut i64) + 0x18) as *mut *mut *const ()))(&mut v5,v11);
      if v18 == -0x38e53b197222a60e && v5 == -0x2d620ed814110a65 {
        v15 = *((v11 + 400) as *mut u32);
        v14 = *((v11 + 0x194) as *mut u32);
        /* kuna: unstructured goto to label_1013bf760 */ panic!("kuna: unstructured goto to label_1013bf760");
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(s_1095aa860);
    }
    v1 = v1 - 1 & v1;
  }
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d7ea4; symbol: __RNvCsaMBZRxWanwt_11local_turns25report_global_rules_error
// Demangled: local_turns::report_global_rules_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns25report_global_rules_error(mut a0: u64, mut a1: *mut [u8; 16], mut a2: u64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x410 | x1 | x8
  let mut v2: [u8; 16]; // q1 | stack - 0x400 | x8 | x9
  let mut v3: *mut *mut *mut u64; // stack - 0x68
  let mut v4: *mut u64; // stack - 0x50 | x8
  let mut v5: *mut *mut *mut *mut u64; // stack - 0x2f0 | x8
  let mut v6: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x1c0
  let mut v7: u8; // stack - 0x41
  let mut v8: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x1c0 | w8 | x22 | x9
  let mut v9: *mut *const (); // stack - 0x198 | stack - 0x2e8 | x21 | x8
  let mut v10: u64; // d0 | ram 0x106fed580 | stack - 0x190
  let mut v11: *mut *mut u64; // stack - 0x2e0 | x8
  let mut v12: i64; // tmp_ldxn | x8
  let mut v13: *mut *mut u64; // x0 | x19
  let mut v14: *mut *const (); // stack - 0x198 | stack - 0x2e8 | x21
  let mut v15: *mut *mut *mut u64; // stack - 0x1a0 | stack - 0x2f0 | x22
  let mut v16: *mut *const (); // stack - 0x2d8
  let mut v17: *mut *const (); // stack - 0x198 | stack - 0x1b8 | x0 | x10
  let mut v18: u64; // d0 | stack - 0x190 | stack - 0x1b0
  let mut v19: u64; // q0 | stack - 0x188 | stack - 0x1a8
  let mut v20: *mut *const (); // stack - 0x198 | x10 | x21 | x8
  let mut v21: u64; // q0 | ram 0x106fed588 | stack - 0x188
  let mut v22: *mut u8; // stack - 0x180
  let mut v23: u64; // d0 | ram 0x107790180 | stack - 0x178
  let mut v24: u64; // q0 | ram 0x107790188 | stack - 0x170
  let mut v25: u64; // stack - 0x168
  let mut v26: u64; // stack - 0x160
  let mut v27: u64; // d0 | ram 0x107d9c4c0 | stack - 0x158
  let mut v28: u64; // stack - 0x150
  let mut v29: *mut *mut *mut *mut u64; // stack - 0x148 | x10
  let mut v30: *mut *mut *mut u64; // stack - 0x140 | x8
  let mut v31: u64; // stack - 0x138
  let mut v32: *mut *mut *mut u64; // stack - 0x60 | x8
  let mut v33: *mut *mut u64; // stack - 0x58 | x8
  
  if *(*a1 as *mut i64) != -1 { // branch-flip
    v1._0_16_ = *a1;
    v2._0_16_ = a1[1];
    if dat_109a3e0f8 != 0 {
      v3 = v1._8_8_ as *mut *mut *mut u64;
      v32 = v2._0_8_ as *mut *mut *mut u64;
      v4 = &mut v2[8] as *mut u64;
      v5 = &mut v3;
      v9 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      v11 = &mut v4;
      v16 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtB8_2io5error5ErrorNtB6_7Display3fmtCsaMBZRxWanwt_11local_turns;
      v6 = core::ptr::null_mut__;
      v25 = 0x107d9c55a;
      v26 = 0xb;
      v29 = &mut v5 as *mut *mut *mut *mut u64;
      v28 = 0x109374573;
      v8 = core::ptr::null_mut__;
      v20 = 0x107d9c55a as *mut *const ();
      v10 = dat_106fed580;
      v21 = dat_106fed588;
      v22 = _crates_local_turns_src_local_turns_rs_;
      v23 = dat_107790180;
      v24 = dat_107790188;
      v27 = dat_107d9c4c0;
      v30 = &mut v6 as *mut *mut *mut u64;
      v31 = 0x1095aa088;
      __RNvXs0_NtCsclKHzy5pq0g_3log13___private_apiNtB5_12GlobalLoggerNtB7_3Log3log(&mut v7,&mut v8);
    }
    __RNvMNtCs9gzNNEMJy83_12delta_runner14read_utf8_fileNtB2_17ReadUtf8FileError12user_message(&mut v5,v1);
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut v8,&mut v5,0x1095a60e0);
    if v1._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1._8_8_,v1._0_8_,1);
    }
    if 2 <= (v2._8_8_ & 3) - 2 && v2._8_8_ & 3 != 0 {
      v9 = (v2._8_8_ - 1) as *mut *const ();
      v5 = CONCAT71(v5._1_7_,3) as *mut *mut *mut *mut u64;
      __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v9);
    }
    v14 = v20;
    v15 = v8;
    memcpy(v1,&mut v10,0x120);
  }
  else {
    v14 = core::ptr::null_mut__;
    v15 = 0x2 as *mut *mut *mut u64;
  }
  v5 = v15 as *mut *mut *mut *mut u64;
  v9 = v14;
  memcpy(&mut v11,v1,0x120);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v8,a0);
  if v8 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v8);
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v8) as *mut *mut u64;
    if v15 != 0x2 as *mut *mut *mut u64 || v14 != core::ptr::null_mut__ {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v5);
    }
    v8 = v13 as *mut *mut *mut u64;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v8);
    return;
  }
  v18 = v10;
  v19 = v21;
  v6 = v8;
  v17 = v20;
  memcpy(&mut v8,&mut v5,0x130);
  v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
  v32 = &mut v6 as *mut *mut *mut u64;
  v33 = &mut v4;
  v3 = &mut v8 as *mut *mut *mut u64;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v6,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a4fc0);
  if v4 as u64 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (v8 as u64 & v20 as u64 != 0xffffffffffffffff && (v8 != 0x2 as *mut *mut *mut u64 || v20 != core::ptr::null_mut__)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v8);
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v6);
  if v17 == 0xffffffffffffffff as *mut *const () {
    return;
  }
  v12 = *(&mut v17[8] as *mut i64);
  *(&mut v17[8] as *mut i64) = v12 + -1;
  LORelease();
  if v12 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d81ac; symbol: __RNvCsaMBZRxWanwt_11local_turns28serialize_feedback_candidate
// Demangled: local_turns::serialize_feedback_candidate
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns28serialize_feedback_candidate(mut a0: *mut i64, mut a1: *mut i64, mut a2: i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: *mut i64) // return-dupe
{
  let mut v1: i64; // x1 | x21
  let mut v2: u64; // stack - 0x1b0
  let mut v3: u64; // stack - 0x108
  let mut v4: *mut u64; // stack - 0x190 | stack - 0xe8 | x8
  let mut v5: i64; // stack - 0xa0 | x1 | x2 | x24 | x8
  let mut v6: u64; // stack - 0x198
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x198 | stack - 0x1a8 | stack - 0x1b0
  let mut v8: [u8; 8]; // q0 | q1 | ram 0x10774e700 | stack - 0xf0 | w8
  let mut v9: i64; // q1 | stack - 0x160 | x0
  let mut v10: *mut i64; // d0 | stack - 0x150 | stack - 0x98 | x0 | x8 | x9
  let mut v11: *mut u64; // stack - 0x190 | x0
  let mut v12: u64; // x0
  let mut v13: *mut [u8; 16]; // x0
  let mut v14: *mut i64; // stack - 0x98 | x0 | x20 | x8
  let mut v15: i64; // x1
  let mut v16: i64; // x1 | x21 | x9
  let mut v17: u64; // x9
  let mut v18: i64; // x20
  let mut v19: *mut [u8; 16]; // x25
  let mut v20: [u8; 16]; // x1:x0
  let mut v21: *mut [u8; 16]; // stack - 0x1a8 | x0
  let mut v22: u64; // stack - 0x1a0 | x8
  let mut v23: *mut u64; // stack - 0x190 | x0
  let mut v24: u64; // stack - 0x188 | x8
  let mut v25: u64; // stack - 0x180
  let mut v26: u64; // d0 | stack - 0x178
  let mut v27: [u8; 16]; // d1 | q0 | q1 | ram 0x1095a4c48 | stack - 0x170
  let mut v28: i64; // stack - 0x158 | x1 | x8
  let mut v29: i64; // d1 | stack - 0x140 | stack - 0x188 | stack - 0x1a0 | stack - 0x88 | stack - 0xf8 | x8
  let mut v30: u64; // q1 | stack - 0x138 | stack - 0x80
  let mut v31: [u8; 16]; // q0 | stack - 0x130 | stack - 0x78
  let mut v32: [u8; 16]; // q1 | stack - 0x120 | stack - 0x68
  let mut v33: u64; // stack - 0x110 | stack - 0x58 | x8
  let mut v34: *mut u64; // stack - 0x100 | x0
  let mut v35: u64; // stack - 0xf8 | x8
  let mut v36: [u8; 16]; // q0 | stack - 0x180 | stack - 0x188 | stack - 0xe0 | x8
  let mut v37: u64; // d0 | stack - 0x178 | stack - 0xd0
  let mut v38: u64; // q0 | stack - 0x170 | stack - 0xc8
  let mut v39: u64; // d1 | stack - 0x168 | stack - 0xc0
  let mut v40: i64; // q1 | stack - 0x160 | stack - 0xb8
  let mut v41: i64; // stack - 0x158 | stack - 0xb0 | x8
  let mut v42: i64; // q0 | stack - 0x148 | stack - 0x90 | x10 | x9
  let mut v43: i64; // d1 | stack - 0x88 | x8
  let mut v44: u64; // q1 | stack - 0x80
  let mut v45: [u8; 16]; // q0 | stack - 0x78
  let mut v46: [u8; 16]; // q1 | stack - 0x68
  let mut v47: u64; // stack - 0x58 | x8
  
  if *a1 < 0 {
    /* kuna: unstructured goto to label_1015d85f0 */ panic!("kuna: unstructured goto to label_1015d85f0");
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(8,1) as *mut u64;
  if v11 != core::ptr::null_mut__ { // branch-flip
    *v11 = 0x736567617373656d;
    v6 = 8;
    v23 = v11;
    v24 = 8;
    if a4 <= a3 { // branch-flip
      if a3 < a5 {
        /* kuna: unstructured goto to label_1015d8634 */ panic!("kuna: unstructured goto to label_1015d8634");
      }
      v19 = &mut v3 as *mut [u8; 16];
      v10 = (a2 + a4 as i64 * 0x48) as *mut i64;
      v42 = a2 + a5 as i64 * 0x48;
      v43 = a2 + a3 as i64 * 0x48;
      v5 = a2;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB23_6cloned6ClonedINtNtB23_5chain5ChainINtNtNtB27_5slice4iter4IterBU_EB3u_EENvYBU_INtNtB27_7convert4IntoBU_E4intoEE9from_iterCsaMBZRxWanwt_11local_turns(&mut v4,&mut v5);
      v8._0_8_ = 0x8000000000000004;
      v12 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut a1[7],&mut v6);
      v7._0_8_ = v6;
      v7._8_8_ = v23 as *mut [u8; 16];
      v29 = v24;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v5,a1,v12,v7,v8);
      v7._8_8_ = v42 as *mut [u8; 16];
      v7._0_8_ = v10 as u64;
      v29 = v43;
      v30 = v44;
      v31._0_16_ = v45._0_16_;
      v32._0_16_ = v46._0_16_;
      v33 = v47;
      if v10 != 0xffffffffffffffff as *mut i64 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v7);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v13 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut [u8; 16];
      if v13 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1015d86a0 */ panic!("kuna: unstructured goto to label_1015d86a0");
      }
      *v13 = dat_107d9c480;
      v2 = 0x10;
      v21 = v13;
      v22 = 0x10;
      a3 = (*dat_1099fcff8)() as *mut i64;
      if *(&mut a3[2] as *mut u8) != 0x1 {
        /* kuna: unstructured goto to label_1015d864c */ panic!("kuna: unstructured goto to label_1015d864c");
      }
      v9 = *a3;
      v28 = a3[1];
    }
    else {
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(0,a4,a3,0x1095a6950);
// label_1015d8634:
      __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(a5,a3,a3,0x1095a6938);
// label_1015d864c:
      v20 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v28 = SUB168(v20,8);
      v9 = SUB168(v20,0);
      a3[1] = v28;
      *(&mut a3[2] as *mut u8) = 1;
    }
    *a3 = v9 + 1;
    v6 = 0;
    v23 = 0x8 as *mut u64;
    v24 = 0;
    v26 = SUB168(dat_1095a4c38,8);
    v25 = SUB168(dat_1095a4c38,0);
    v27._0_16_ = dat_1095a4c48;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v11 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x15,1) as *mut u64;
    if v11 != core::ptr::null_mut__ {
      *v11 = dat_107d9eadc;
      v11[1] = CONCAT35(dat_107d9eae9,dat_107d9eae4);
      *((v11 as i64 + 0xd) as *mut u64) = CONCAT53(dat_107d9eaec,dat_107d9eae9);
      v3 = 0x15;
      v34 = v11;
      v35 = 0x15;
      v8._0_16_ = dat_10774e700;
      v36._0_8_ = a5 as i64 - a4 as i64;
      v12 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut v9,&mut v3);
      v7._0_16_ = *v19;
      v29 = v35;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v5,&mut v6,v12,v7,v8);
      v7._0_16_ = v19[7];
      v29 = *(v19[8] as *mut i64);
      v30 = *((v19[8] as i64 + 8) as *mut u64);
      v31._0_16_ = v19[9];
      v32._0_16_ = v19[10];
      v33 = v47;
      if *(v19[7] as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v7);
      }
      v37 = v26;
      v38 = v27._0_8_;
      v39 = v27._8_8_;
      v40 = v9;
      v41 = v28;
      v36._8_8_ = v25;
      v36._0_8_ = v24;
      v4 = v23;
      v8._0_8_ = v6 as [u8; 8];
      v12 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECsaMBZRxWanwt_11local_turns(&mut a1[7],&mut v2);
      v7._0_8_ = v2;
      v7._8_8_ = v21;
      v29 = v22;
      __RNvMs_NtCsdUSM20XaA0S_8indexmap5innerINtB4_4CoreNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueE11insert_fullCsaMBZRxWanwt_11local_turns(&mut v5,a1,v12,v7,v8);
      v7._0_16_ = v19[7];
      v29 = *(v19[8] as *mut i64);
      v30 = *((v19[8] as i64 + 8) as *mut u64);
      v31._0_16_ = v19[9];
      v32._0_16_ = v19[10];
      v33 = v47;
      if *(v19[7] as *mut i64) != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5value5ValueECsaMBZRxWanwt_11local_turns(v7);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut i64;
      if v14 != core::ptr::null_mut__ {
        v5 = 0x80;
        v10 = v14;
        v7._0_8_ = &mut v5 as u64;
        v16 = a1[6];
        *(v14 as *mut u8) = 0x7b;
        v42 = 1;
        if v16 == 0 {
          *((v14 as i64 + 1) as *mut u8) = 0x7d;
          v42 = 2;
        }
        v8._0_8_ = (CONCAT71(SUB167(v8._0_16_,2),v16 != 0) << 8) as [u8; 8];
        v4 = v7 as *mut u64;
        v18 = a1[2] * 0x68;
        v16 = a1[1];
        loop {
          if v18 == 0 {
            if v8[0] & 1 != 0 { // branch-flip
              __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_code_,0x28,0x1095a7090);
              v14 = core::ptr::null_mut__;
              v16 = v15;
// label_1015d8678:
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECsaMBZRxWanwt_11local_turns(v14,v16,1,1,1);
              v16 = v14[2];
// label_1015d8548:
              *((v14[1] + v16) as *mut u8) = 0x7d;
              v14[2] = v16 + 1;
            }
            else if v8[1] != b'\0' {
              v14 = *v4 as *mut i64;
              v16 = v14[2];
              if *v14 == v16 {
                /* kuna: unstructured goto to label_1015d8678 */ panic!("kuna: unstructured goto to label_1015d8678");
              }
              /* kuna: unstructured goto to label_1015d8548 */ panic!("kuna: unstructured goto to label_1015d8548");
            }
            v14 = v10;
            if v5 != -1 {
              *a0 = v5;
              a0[1] = v10 as i64;
              a0[2] = v42;
              return;
            }
            /* kuna: unstructured goto to label_1015d8578 */ panic!("kuna: unstructured goto to label_1015d8578");
          }
          v1 = v16 + 0x68;
          v14 = __RINvYINtNtCsiplOEWqr4uH_10serde_json3ser8CompoundQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB6_16CompactFormatterENtNtCslyhr8wrNgdB_10serde_core3ser12SerializeMap15serialize_entryNtNtBR_6string6StringNtNtB8_5value5ValueECsaMBZRxWanwt_11local_turns(v8,v16,v16 + 0x18) as *mut i64;
          v18 -= 0x68;
          v16 = v1;
          if !(v14 == core::ptr::null_mut__) {
            break;
          }
        }
        if v5 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v5,1);
        }
// label_1015d8578:
        if *v14 != 1 { // branch-flip
          if (*v14 == 0 && (v14[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14[1],v14[2],1);
          }
        }
        else {
          v17 = v14[1] & 3;
          if 2 <= v17 - 2 && v17 != 0 {
            v10 = (v14[1] - 1) as *mut i64;
            v5 = CONCAT71(v5._1_7_,3);
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v10);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,0x28,8);
// label_1015d85f0:
        *(&mut a0[1] as *mut u8) = 1;
        *a0 = -1;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,8);
// label_1015d86a0:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x15);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d86c4; symbol: __RNvCsaMBZRxWanwt_11local_turns31previous_input_tokens_for_model
// Demangled: local_turns::previous_input_tokens_for_model
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsaMBZRxWanwt_11local_turns31previous_input_tokens_for_model(mut a0: *mut i64, mut a1: u64) -> bool // return-dupe x3
{
  let mut v1: *mut u64; // stack - 0x50 | x21
  let mut v2: *mut *mut u64; // stack - 0x80 | w8 | x8
  let mut v3: u64; // stack - 0x68 | w3 | w8 | x21
  let mut v4: *mut u64; // stack - 0x50 | x21 | x8
  let mut v5: [*mut i64; 2]; // stack - 0x78 | x8
  let mut v6: *mut i64; // stack - 0x48 | x0 | x20 | x8
  let mut v7: *mut i64; // stack - 0x60 | x22 | x8
  let mut v8: u8; // stack - 0x31
  let mut v9: bool; // tmpzr | w22 | zr
  let mut v10: i64; // tmp_ldxn | x8
  let mut v11: *mut (); // x0
  let mut v12: *mut i64; // stack - 0x48 | stack - 0x60 | x0 | x20 | x22
  let mut v13: u64; // stack - 0x68 | x21 | x9
  let mut v14: u64; // stack - 0x58 | x2
  let mut v15: u64; // stack - 0x40 | x2
  
  if *a0 == -1 {
    return 0;
  }
  __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel11provider_id(&mut v2,a1);
  v3 = 0;
  v7 = 0x1 as *mut i64;
  v15 = 0x60000020;
  v4 = &mut v3;
  v14 = 0;
  v6 = 0x1095a70e8 as *mut i64;
  if __RNvXsb_Cs275vtTs9oZI_19language_model_coreNtB5_23LanguageModelProviderIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&mut v2,&mut v4) != 0 { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorDeltaPromptTooLargetokensInvalidEncryptedContentAuthenticationPermissionContentPolicyPaymentRequiredRateLimitOverloadedInvalidRequestTimeoutInternalServerOther_,0x37,&mut v8,0x1095a6b28,0x1095a7118);
  }
  else {
    v12 = v7;
    v13 = v3;
    if (a0[5] != v14 || (v11 = a0[4] as *mut (), memcmp(v11,v7,v14) != 0)) {
      if v13 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
      }
      if 0x19 <= (v2 as u8) {
        v10 = *v5[0];
        *v5[0] = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
          return 0;
        }
        return 0;
      }
      return 0;
    }
    if v13 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13,1);
    }
    if 0x19 <= (v2 as u8) {
      v10 = *v5[0];
      *v5[0] = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
      }
    }
    __RNvMs1_CseVDtDuS7p7U_14language_modelNtB5_13LanguageModel2id(&mut v3,a1);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1) as *mut i64;
    if v12 != core::ptr::null_mut__ {
      v4 = 0x80 as *mut u64;
      v6 = v12;
      v15 = 0;
      v2 = &mut v4;
      v10 = (v3 & 0xff) - 0x17;
      if (v3 as u8) <= 0x17 {
        v10 = 0;
      }
      if v10 != 0 { // branch-flip
        if v10 != 1 { // branch-flip
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
          v1 = v4;
          v12 = v6;
        }
        else {
          __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
          v1 = v4;
          v12 = v6;
        }
      }
      else {
        __RINvNtCsiplOEWqr4uH_10serde_json3ser18format_escaped_strQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB2_16CompactFormatterECsaMBZRxWanwt_11local_turns(&mut v2);
        v1 = v4;
        v12 = v6;
      }
      v4 = v1;
      v6 = v12;
      if v1 != 0xffffffffffffffff as *mut u64 { // branch-flip
        if a0[2] != v15 { // branch-flip
          v9 = 1;
        }
        else {
          v11 = a0[1] as *mut ();
          v9 = memcmp(v11,v12,v15) != 0;
        }
        if v1 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v1,1);
        }
      }
      else {
        if *v12 != 1 { // branch-flip
          if (*v12 == 0 && (v12[2] != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12[1],v12[2],1);
          }
        }
        else {
          v13 = v12[1] & 3;
          if (2 <= v13 - 2 && (v13 != 0)) {
            v6 = (v12[1] - 1) as *mut i64;
            v4 = 0xffffffffffffff03 as *mut u64;
            __RNvXsd_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_11CustomOwnerNtNtNtB9_3ops4drop4Drop4drop(&mut v6);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,0x28,8);
        v9 = 1;
      }
      if 0x19 <= (v3 as u8) {
        v10 = *v7;
        *v7 = v10 + -1;
        LORelease();
        if v10 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v7);
        }
      }
      if !v9 {
        return a0[0x18] + a0[0x1a] + a0[0x19] + a0[0x1b] != 0;
      }
      return 0;
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d8a00; symbol: __RNvMCsaMBZRxWanwt_11local_turnsNtB2_23SystemPromptPreparation7resolve
// Demangled: <local_turns::SystemPromptPreparation>::resolve
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMCsaMBZRxWanwt_11local_turnsNtB2_23SystemPromptPreparation7resolve(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut i32, mut a3: i64)
{
  let mut v1: u64; // d0 | stack - 0xc8
  let mut v2: i64; // tmp_ldxn | x8
  let mut v3: *mut u64; // x0 | x23
  let mut v4: *mut u64; // x0
  let mut v5: u64; // d0 | q0 | x27 | x8
  let mut v6: i64; // x0 | x24
  let mut v7: u64; // q1 | x25
  let mut v8: [u8; 16]; // q0
  let mut v9: u64; // d0 | d1 | q0 | x26
  let mut v10: u64; // d1 | q0 | q1
  let mut v11: u64; // q1
  let mut v12: u64; // q0 | stack - 0xc0
  let mut v13: u64; // d1 | stack - 0xb8
  let mut v14: u64; // q1 | stack - 0xb0
  let mut v15: [u8; 16]; // q1 | stack - 0xa8
  let mut v16: [u8; 16]; // q0 | stack - 0x98
  let mut v17: u64; // d0 | stack - 0x88
  let mut v18: u64; // q0 | stack - 0x80
  let mut v19: u64; // d1 | stack - 0x78
  let mut v20: u64; // q1 | stack - 0x70
  let mut v21: u64; // stack - 0x68 | x9
  
  v6 = a1[0x17];
  if v6 == 0 {
    v5 = a1[0x13];
    v9 = a1[0x14];
    v7 = a1[0x15];
    a0[0x10] = a1[0x12];
    a0[0x11] = v5;
    a0[0x12] = v9;
    a0[0x13] = v7;
    a0[0x14] = a1[0x16];
    v5 = a1[0xb];
    v9 = a1[0xc];
    v7 = a1[0xd];
    a0[8] = a1[10];
    a0[9] = v5;
    a0[10] = v9;
    a0[0xb] = v7;
    v7 = a1[0xf];
    v5 = a1[0x10];
    v9 = a1[0x11];
    a0[0xc] = a1[0xe];
    a0[0xd] = v7;
    a0[0xe] = v5;
    a0[0xf] = v9;
    v5 = a1[3];
    v9 = a1[4];
    v7 = a1[5];
    *a0 = a1[2];
    a0[1] = v5;
    a0[2] = v9;
    a0[3] = v7;
    v8 = *(&mut a1[8] as *mut [u8; 16]);
    *(&mut a0[4] as *mut [u8; 16]) = *(&mut a1[6] as *mut [u8; 16]);
    *(&mut a0[6] as *mut [u8; 16]) = v8;
    if (*a2 != 0 && (v6 = *(&mut a2[2] as *mut i64), v6 != -1)) {
      v2 = *((v6 + 8) as *mut i64);
      *((v6 + 8) as *mut i64) = v2 + -1;
      LORelease();
      if v2 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,0x50,8); // tail-call
        return;
      }
    }
    return;
  }
  v7 = a1[0x18];
  v5 = *a1;
  v9 = a1[1];
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v1,a3,0x1095a6ad0);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x268,8) as *mut u64;
  if v3 != core::ptr::null_mut__ { // branch-flip
    *v3 = v5;
    v3[1] = v9;
    v5 = a1[0x13];
    v9 = a1[0x14];
    v10 = a1[0x15];
    v3[0x12] = a1[0x12];
    v3[0x13] = v5;
    v3[0x14] = v9;
    v3[0x15] = v10;
    v5 = a1[0x16];
    v9 = a1[0xb];
    v10 = a1[0xc];
    v11 = a1[0xd];
    v3[10] = a1[10];
    v3[0xb] = v9;
    v3[0xc] = v10;
    v3[0xd] = v11;
    v11 = a1[0xf];
    v9 = a1[0x10];
    v10 = a1[0x11];
    v3[0xe] = a1[0xe];
    v3[0xf] = v11;
    v3[0x10] = v9;
    v3[0x11] = v10;
    v9 = a1[3];
    v10 = a1[4];
    v11 = a1[5];
    v3[2] = a1[2];
    v3[3] = v9;
    v3[4] = v10;
    v3[5] = v11;
    v11 = a1[7];
    v9 = a1[8];
    v10 = a1[9];
    v3[6] = a1[6];
    v3[7] = v11;
    v3[8] = v9;
    v3[9] = v10;
    v3[0x16] = v5;
    v3[0x17] = v6;
    v3[0x18] = v7;
    v5 = *(&mut a2[2] as *mut u64);
    v9 = *(&mut a2[4] as *mut u64);
    v7 = *(&mut a2[6] as *mut u64);
    v3[0x19] = *(a2 as *mut u64);
    v3[0x1a] = v5;
    v3[0x1b] = v9;
    v3[0x1c] = v7;
    v3[0x25] = v17;
    v3[0x26] = v18;
    v3[0x27] = v19;
    v3[0x28] = v20;
    v3[0x29] = v21;
    v3[0x1d] = v1;
    v3[0x1e] = v12;
    v3[0x1f] = v13;
    v3[0x20] = v14;
    *(&mut v3[0x21] as *mut [u8; 16]) = v15._0_16_;
    *(&mut v3[0x23] as *mut [u8; 16]) = v16._0_16_;
    *(&mut v3[0x4c] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v4 != core::ptr::null_mut__ {
      *v4 = v3 as u64;
      v4[1] = 0x1095a4ab8;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputNtNtCs9gzNNEMJy83_12delta_runner16turn_environment18SystemPromptInputsEL_EEECsaMBZRxWanwt_11local_turns(a0,a3 + 0x298,v4,0x1095a4ad8,0x1095a6ad0);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x268);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d8be4; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost11notify_view
// Demangled: <local_turns::LocalTurnsHost>::notify_view
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost11notify_view(mut a0: i64, mut a1: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x50 | w8 | w9 | x8
  let mut v2: u8; // stack - 0x52
  let mut v3: i32; // stack - 0x50 | stack - 0x78 | w8
  let mut v4: u8; // stack - 0x51 | w8
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: u32; // stack - 0x4c | stack - 0x74 | w9
  let mut v7: i64; // stack - 0x70 | x0
  let mut v8: *mut i32; // stack - 0x48 | x10 | x9
  let mut v9: *mut u8; // stack - 0x40 | x8
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v1,a0 + 0x1450);
  if v1 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v1);
    v1 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v1) as *mut u8;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v1);
    return;
  }
  v3 = v1 as i32;
  v6 = v1._4_4_;
  v7 = v8 as i64;
  v2 = 1;
  v4 = 0;
  v1 = &mut v2;
  v8 = &mut v3;
  v9 = &mut v4;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v3,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v1,0x1095a4fe8);
  if v4 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  if v7 == -1 {
    return;
  }
  v5 = *((v7 + 8) as *mut i64);
  *((v7 + 8) as *mut i64) = v5 + -1;
  LORelease();
  if v5 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d8d00; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost20compaction_threshold
// Demangled: <local_turns::LocalTurnsHost>::compaction_threshold
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost20compaction_threshold(mut a0: i64, mut a1: u64, mut a2: u64) -> u32
{
  let mut v1: [*mut i64; 2]; // stack - 0x50 | x8
  let mut v2: [*mut i64; 2]; // stack - 0x40 | x8
  let mut v3: u32; // w0 | w19
  let mut v4: u64; // x0
  let mut v5: i64; // tmp_ldxn | x8
  let mut v6: *mut *const (); // pc | x9
  let mut v7: i64; // x10
  
  v3 = __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry12capabilities(a0,a2);
  if v3 & 0xff != 2 && v3 & 0x10000 != 0 { // branch-flip
    __RNvXsq_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKeyINtNtCs8Mbv00yxnRz_4core7convert4FromRNtCseVDtDuS7p7U_14language_model13LanguageModelE4from(v1,a1);
    v4 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread23auto_compaction_enabled(a0);
    v3 = v4 as u32 & 0xff;
    if v4 & 0xff != 0 { // branch-flip
      if (v3 != 2 || (v5 = *((a0 + 0x14f8) as *mut i64), v7 = *((*((a0 + 0x1500) as *mut i64) + 0x10) as *mut i64), v6 = *((*((a0 + 0x1500) as *mut i64) + 0xe8) as *mut *mut *const ()), (*v6)(v5 + (v7 - 1 & 0xfffffffffffffff0) + 0x10,v1,a2) != 0)) {
        __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost26compaction_token_threshold(a0,a1,a2);
        v3 = 1;
        v5 = *v1[0];
        *v1[0] = v5 + -1;
        LORelease();
      }
      else {
        v3 = 0;
        v5 = *v1[0];
        *v1[0] = v5 + -1;
        LORelease();
      }
    }
    else {
      v5 = *v1[0];
      *v1[0] = v5 + -1;
      LORelease();
    }
    if v5 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v1);
    }
    v5 = *v2[0];
    *v2[0] = v5 + -1;
    LORelease();
    if v5 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2);
    }
  }
  else {
    v3 = 0;
  }
  return v3;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d8e40; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21attempt_tool_registry
// Demangled: <local_turns::LocalTurnsHost>::attempt_tool_registry
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21attempt_tool_registry(mut a0: *mut u64, mut a1: i64, mut a2: u64)
{
  let mut v1: u64; // d0 | stack - 0x170 | stack - 0xd0
  let mut v2: u64; // d0 | stack - 0xd0
  let mut v3: u64; // d1 | stack - 0xa0
  let mut v4: [u8; 16]; // q1 | stack - 0x70
  let mut v5: i64; // x10 | x8
  let mut v6: *mut *const (); // pc | x9
  let mut v7: i64; // tmp_ldxn | x10 | x22 | x8 | x9
  let mut v8: u64; // q0 | stack - 0x168 | stack - 0xc8
  let mut v9: u64; // d1 | stack - 0x160 | stack - 0xc0
  let mut v10: u64; // q1 | stack - 0x158 | stack - 0xb8
  let mut v11: u64; // d0 | stack - 0x150 | stack - 0xb0
  let mut v12: u64; // q0 | stack - 0x148 | stack - 0xa8
  let mut v13: u64; // d1 | stack - 0x140 | stack - 0xa0
  let mut v14: u64; // q1 | stack - 0x138 | stack - 0x98
  let mut v15: u64; // d0 | d2 | stack - 0x130 | stack - 0x90
  let mut v16: u64; // q0 | q2 | stack - 0x128 | stack - 0x88
  let mut v17: u64; // d0 | d1 | stack - 0x120 | stack - 0x80
  let mut v18: u64; // q0 | q1 | stack - 0x118 | stack - 0x78
  let mut v19: [u8; 16]; // d0 | q0 | q1 | stack - 0x110 | stack - 0x70
  let mut v20: [u8; 16]; // d1 | q0 | q1 | stack - 0x100 | stack - 0x60
  let mut v21: [u8; 16]; // d0 | q0 | q2 | stack - 0x50 | stack - 0xf0
  let mut v22: *mut i64; // stack - 0xe0 | x8
  let mut v23: u64; // q0 | stack - 0xc8
  let mut v24: u64; // d1 | stack - 0xc0
  let mut v25: u64; // q1 | stack - 0xb8
  let mut v26: u64; // d0 | stack - 0xb0
  let mut v27: u64; // q0 | stack - 0xa8
  let mut v28: u64; // q1 | stack - 0x98
  let mut v29: u64; // d2 | stack - 0x90
  let mut v30: u64; // q2 | stack - 0x88
  let mut v31: u64; // d0 | stack - 0x80
  let mut v32: u64; // q0 | stack - 0x78
  let mut v33: [u8; 16]; // q0 | stack - 0x60
  let mut v34: [u8; 16]; // q2 | stack - 0x50
  
  v7 = *((a1 + 0x1518) as *mut i64);
  __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBO_4sync3ArcDNtCsjRfj4QlNGuc_5tools7AnyToolEL_ENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(&mut v2,v7 + 0x10);
  __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBO_4sync3ArcDNtCsjRfj4QlNGuc_5tools7AnyToolEL_ENtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(&mut v3,v7 + 0x40);
  __RNvXNtCs3fRkGY2FHAU_9hashbrown3mapINtB2_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringuNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsaMBZRxWanwt_11local_turns(v4,v7 + 0x70);
  v22 = *((v7 + 0xa0) as *mut *mut i64);
  if (v22 != core::ptr::null_mut__ && (v7 = *v22, *v22 = v7 + 1, v7 < 0)) {
    (*(SoftwareBreakpoint(1,0x1015d8fb8) as *mut *const ()))(); // jump-as-call
    return;
  }
  v1 = v2;
  v8 = v23;
  v9 = v24;
  v10 = v25;
  v11 = v26;
  v12 = v27;
  v13 = v3;
  v14 = v28;
  v15 = v29;
  v16 = v30;
  v17 = v31;
  v18 = v32;
  v20._0_16_ = v33._0_16_;
  v21._0_16_ = v34._0_16_;
  v19._0_16_ = v4._0_16_;
  v5 = *((a1 + 0x1490) as *mut i64);
  v7 = *((*((a1 + 0x1498) as *mut i64) + 0x10) as *mut i64);
  v6 = *((*((a1 + 0x1498) as *mut i64) + 0x18) as *mut *mut *const ());
  if ((*v6)(v5 + (v7 - 1 & 0xfffffffffffffff0) + 0x10) != 0 && (__RNvCse8sEpx4w0MC_14delta_settings29agent_thread_creation_enabled(a2) & 1 != 0)) {
    __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3addNtNtB6_13create_thread16CreateThreadToolECsaMBZRxWanwt_11local_turns(&mut v1);
  }
  v7 = *((a1 + 0x1490) as *mut i64);
  v5 = *((*((a1 + 0x1498) as *mut i64) + 0x10) as *mut i64);
  v6 = *((*((a1 + 0x1498) as *mut i64) + 0x20) as *mut *mut *const ());
  if (*v6)(v7 + (v5 - 1 & 0xfffffffffffffff0) + 0x10) & 1 != 0 {
    __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3addNtNtB6_13create_thread18SpawnSubthreadToolECsaMBZRxWanwt_11local_turns(&mut v1);
  }
  if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17is_welcome_thread(a1) & 1 == 0 {
    (**((*((a1 + 0x1510) as *mut i64) + 0x28) as *mut *mut *const ()))(*((a1 + 0x1508) as *mut i64) + (*((*((a1 + 0x1510) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,&mut v1,a2);
  }
  a0[0xc] = v19._0_8_;
  a0[0xd] = v19._8_8_;
  a0[0xe] = v20._0_8_;
  a0[0xf] = v20._8_8_;
  a0[0x10] = v21._0_8_;
  a0[0x11] = v21._8_8_;
  a0[0x12] = v22 as u64;
  a0[4] = v11;
  a0[5] = v12;
  a0[6] = v13;
  a0[7] = v14;
  a0[8] = v15;
  a0[9] = v16;
  a0[10] = v17;
  a0[0xb] = v18;
  *a0 = v1;
  a0[1] = v8;
  a0[2] = v9;
  a0[3] = v10;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d8fb8; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21build_thread_resolver
// Demangled: <local_turns::LocalTurnsHost>::build_thread_resolver
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21build_thread_resolver(mut a0: i64)
{
  let mut v1: u64; // d0 | stack - 0x50
  let mut v2: *mut u64; // x0
  let mut v3: i64; // tmp_ldxn | x8 | x9
  let mut v4: *mut i64; // x19
  let mut v5: u64; // x20
  let mut v6: *mut i64; // x21
  let mut v7: u64; // q0 | stack - 0x48
  let mut v8: u64; // d1 | stack - 0x40
  let mut v9: u64; // q1 | stack - 0x38
  
  v3 = **((a0 + 0x14a0) as *mut *mut i64);
  **((a0 + 0x14a0) as *mut *mut i64) = v3 + 1;
  if v3 != -1 {
    v5 = *((a0 + 0x14a0) as *mut u64);
    v6 = *((a0 + 0x13f8) as *mut *mut i64);
    v4 = *((a0 + 0x1400) as *mut *mut i64);
    v3 = *v6;
    *v6 = v3 + 1;
    if v3 != -1 {
      if v4 != core::ptr::null_mut__ {
        v3 = *v4;
        *v4 = v3 + 1;
        if v3 < 0 {
          (*(SoftwareBreakpoint(1,0x1015d9088) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
      }
      (**((*((a0 + 0x1500) as *mut i64) + 0x138) as *mut *mut *const ()))(&mut v1,*((a0 + 0x14f8) as *mut i64) + (*((*((a0 + 0x1500) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
      if v2 != core::ptr::null_mut__ {
        *v2 = 1;
        v2[1] = 1;
        v2[2] = v5;
        v2[3] = v6 as u64;
        v2[4] = v4 as u64;
        v2[5] = v1;
        v2[6] = v7;
        v2[7] = v8;
        v2[8] = v9;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  (*(SoftwareBreakpoint(1,0x1015d9088) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9094; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25selected_model_resolution
// Demangled: <local_turns::LocalTurnsHost>::selected_model_resolution
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25selected_model_resolution(mut a0: *mut u64, mut a1: i64, mut a2: i64) // return-dupe
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x1f0 | x8
  let mut v2: [u8; 16]; // q1 | stack - 0x198 | stack - 0x1b8 | stack - 0x1e0 | x8
  let mut v3: u64; // d0 | stack - 0x1b0 | stack - 0x1d0 | x8
  let mut v4: u64; // d0 | stack - 0x1b0 | stack - 0x1d0 | x8
  let mut v5: u64; // d0 | stack - 0x1b0 | stack - 0x1d0 | x8
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: [u8; 16]; // x1:x0
  let mut v8: i64; // q0 | stack - 0x1a8 | stack - 0x1c8
  let mut v9: u64; // d1 | stack - 0x1a0 | stack - 0x1c0
  let mut v10: u64; // q1 | stack - 0x198 | stack - 0x1b8
  let mut v11: i64; // q0 | stack - 0x1a8 | stack - 0x1c8 | x9
  let mut v12: u64; // d1 | stack - 0x1a0 | stack - 0x1c0
  let mut v13: u64; // q1 | stack - 0x198 | stack - 0x1b8
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9model_key(&mut v4,a1);
  if v4 != 0 { // branch-flip
    v5 = v4;
    v8 = v11;
    v9 = v12;
    v10 = v13;
    v3 = v4;
  }
  else {
    __RNvNtCs8IpwkmZUuEM_11thread_view14model_selector17default_model_key(&mut v5,*((a1 + 0x14f8) as *mut i64) + (*((*((a1 + 0x1500) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*((a1 + 0x1500) as *mut i64),a1 + 0x14b8,a2);
    v3 = v5;
  }
  if v3 == 0 {
    *a0 = 2;
    return;
  }
  v1._8_8_ = v8;
  v1._0_8_ = v5;
  v2._8_8_ = v10;
  v2._0_8_ = v9 as *mut i64;
  v7 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,*((a1 + 0x14b8) as *mut u32),*((a1 + 0x14bc) as *mut u32));
  if (SUB168(v7,0) == 0 || ((**((SUB168(v7,8) + 0x18) as *mut *mut *const ()))(&mut v4), v11 != -0x4bf75b26fbd50ca1 || v4 != 0x7e7e69e1564a67fc)) {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x33,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  __RNvMs6_NtCs5yj3heXl1W2_12delta_common14model_registryNtB5_21LanguageModelRegistry13resolve_model(&mut v4,SUB168(v7,0),v1,a2);
  if 2 <= v4 { // branch-flip
    *a0 = 2;
    v6 = *(v1._0_8_ as *mut i64);
    *(v1._0_8_ as *mut i64) = v6 + -1;
    LORelease();
  }
  else {
    memcpy(a0,&mut v4,0x178);
    v6 = *(v1._0_8_ as *mut i64);
    *(v1._0_8_ as *mut i64) = v6 + -1;
    LORelease();
  }
  if v6 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v1);
  }
  v6 = *v2._0_8_;
  *v2._0_8_ = v6 + -1;
  LORelease();
  if v6 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9250; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25system_prompt_preparation
// Demangled: <local_turns::LocalTurnsHost>::system_prompt_preparation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25system_prompt_preparation(mut a0: *mut u64, mut a1: i64, mut a2: i64)
{
  let mut v1: u8; // w23
  let mut v2: u32; // stack - 0xd0 | w1
  let mut v3: u32; // stack - 0x120 | stack - 0xd0 | w1 | w8
  let mut v4: u64; // d0 | stack - 0x148
  let mut v5: u64; // stack - 0xf8 | x21
  let mut v6: u64; // stack - 0xe0 | x8
  let mut v7: i64; // tmp_ldxn | x0 | x22 | x8
  let mut v8: u32; // w0
  let mut v9: *mut (); // x0 | x25
  let mut v10: i64; // tmp_ldxn | x8 | x9
  let mut v11: u64; // stack - 0xf8 | x21 | x23 | x28
  let mut v12: *mut (); // stack - 0x170 | x0 | x22
  let mut v13: i64; // x23
  let mut v14: i64; // x24
  let mut v15: *mut (); // x0 | x25
  let mut v16: *mut (); // x26
  let mut v17: u64; // x27
  let mut v18: u64; // x23 | x27 | x28
  let mut v19: u64; // x23 | x27 | x28
  let mut v20: [u8; 16]; // q0 | stack - 0x160 | x1:x0
  let mut v21: *mut (); // stack - 0x180 | x0 | x9
  let mut v22: u64; // stack - 0x178 | x1 | x23
  let mut v23: *mut (); // stack - 0x170 | x0 | x22 | x8
  let mut v24: u64; // stack - 0x168 | x22 | x8
  let mut v25: u64; // d0 | stack - 0x160
  let mut v26: u64; // q0 | stack - 0x158
  let mut v27: u64; // q0 | stack - 0x140
  let mut v28: u64; // stack - 0x138 | x9
  let mut v29: [u8; 16]; // d0 | q0 | stack - 0x130 | stack - 0xf0
  let mut v30: u32; // stack - 0x11c | stack - 0xcc
  let mut v31: u32; // stack - 0x118 | stack - 0xc8
  let mut v32: u32; // stack - 0x114 | stack - 0xc4
  let mut v33: u32; // stack - 0x110 | stack - 0xc0
  let mut v34: u32; // stack - 0x10c
  let mut v35: u64; // stack - 0x108 | x9
  let mut v36: [u8; 16]; // q0 | stack - 0xf0
  let mut v37: u64; // stack - 0x108 | stack - 0xd8 | x9
  let mut v38: u32; // stack - 0x11c | stack - 0xcc
  let mut v39: u32; // stack - 0xc8
  let mut v40: u32; // stack - 0xc4
  let mut v41: u32; // stack - 0xc0
  let mut v42: [u8; 12]; // stack - 0xbc
  let mut v43: u8; // stack - 0x6f | w23
  
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2,a1 + 0x1450);
  if v2 != 0 { // branch-flip
    v31 = v39;
    v30 = v38;
    v32 = v40;
    v35 = SUB128(v42,4);
    v34 = SUB124(v42,0);
    v33 = v41;
    v3 = v2;
    v20 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,v2,v38);
    v7 = SUB168(v20,0);
    if (v7 == 0 || ((**((SUB168(v20,8) + 0x18) as *mut *mut *const ()))(&mut v2), CONCAT44(v40,v39) != -0x2344e38188eb87cd || CONCAT44(v38,v2) != 0x478b2f588ca61d1f)) {
      __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,s_1095a48e0);
      (*(SoftwareBreakpoint(1,0x1015d960c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView29cached_shared_thread_settings(&mut v2,v7);
    v24 = *((*((v7 + 0x28b8) as *mut i64) + 0x10) as *mut u64);
    if CONCAT44(v38,v2) != -1 { // branch-flip
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8IpwkmZUuEM_11thread_view13share_popover20SharedThreadSettingsECsaMBZRxWanwt_11local_turns(&mut v2);
      v12 = core::ptr::null_mut__;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
      v7 = CONCAT44(v32,v31);
    }
    else {
      v1 = *((v7 + 0x2915) as *mut u8);
      v20 = __RNvMsj_Cs8IpwkmZUuEM_11thread_viewNtB5_10ThreadView27load_shared_thread_settings(v7,a2);
      v22 = SUB168(v20,8);
      v12 = SUB168(v20,0);
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
      v7 = CONCAT44(v32,v31);
      v43 = v1;
    }
    v11 = v43 as u64;
    if v7 != -1 {
      v10 = *((v7 + 8) as *mut i64);
      *((v7 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,0x50,8);
      }
    }
    v18 = 1;
  }
  else {
    v12 = core::ptr::null_mut__;
    v18 = 0;
    v11 = 0xff;
  }
  v7 = **((a1 + 0x14a8) as *mut *mut i64);
  **((a1 + 0x14a8) as *mut *mut i64) = v7 + 1;
  if v7 < 0 {
    (*(SoftwareBreakpoint(1,0x1015d960c) as *mut *const ()))();
    return;
  }
  v20 = *((a1 + 0x14a8) as *mut [u8; 16]);
  (**((*((a1 + 0x1510) as *mut i64) + 0x30) as *mut *mut *const ()))(&mut v4,*((a1 + 0x1508) as *mut i64) + (*((*((a1 + 0x1510) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a2);
  v23 = v12;
  if *((a1 + 0x1420) as *mut i64) != -1 {
    v14 = *((a1 + 0x1430) as *mut u64);
    if 0 <= v14 { // branch-flip
      v19 = v18;
      if v14 == 0 {
        /* kuna: unstructured goto to label_1015d9480 */ panic!("kuna: unstructured goto to label_1015d9480");
      }
      v16 = *((a1 + 0x1428) as *mut *mut ());
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = 1;
      v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v14,1) as *mut ();
      if v9 != core::ptr::null_mut__ {
        memcpy(v9,v16,v14);
        v7 = *((a1 + 0x1438) as *mut i64);
        v15 = v9;
        while  {
          v19 = v11;
          v7 != -1
        } {
          v16 = *((a1 + 0x1448) as *mut *mut ());
          if 0 <= (v16 as i64) { // branch-flip
            if v16 == core::ptr::null_mut__ {
              v21 = 0x1 as *mut ();
              /* kuna: unstructured goto to label_1015d94ec */ panic!("kuna: unstructured goto to label_1015d94ec");
            }
            v12 = *((a1 + 0x1440) as *mut *mut ());
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v11 = 1;
            v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v16,1) as *mut ();
            if v9 != core::ptr::null_mut__ {
              v21 = v9;
              memcpy(v9,v12,v16 as u64);
              /* kuna: unstructured goto to label_1015d94ec */ panic!("kuna: unstructured goto to label_1015d94ec");
            }
          }
          else {
            v11 = 0;
            v12 = v23;
            v19 = v18;
          }
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,v16);
// label_1015d9480:
          v15 = 0x1 as *mut ();
          v7 = *((a1 + 0x1438) as *mut i64);
          v23 = v12;
          v18 = v19;
        }
        v16 = 0xffffffffffffffff as *mut ();
        /* kuna: unstructured goto to label_1015d94ec */ panic!("kuna: unstructured goto to label_1015d94ec");
      }
    }
    else {
      v17 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v17,v14);
  }
  v14 = 0xffffffffffffffff;
  v19 = v11;
// label_1015d94ec:
  v7 = *((a1 + 0x14f8) as *mut i64);
  v13 = *((a1 + 0x1500) as *mut i64);
  v10 = *((v13 + 0x10) as *mut i64);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v2,a1);
  (**((v13 + 0x18) as *mut *mut *const ()))(&mut v3,v7 + (v10 - 1 & 0xfffffffffffffff0) + 0x10,&mut v2,a2);
  if v3 & 1 != 0 { // branch-flip
    v6 = CONCAT44(v34,v33);
    v37 = v35;
    __RNvMNtCs5yj3heXl1W2_12delta_common15cloud_thread_idNtB2_13CloudThreadId7web_url(&mut v5,&mut v6);
    v29._0_16_ = v36._0_16_;
    v11 = v5;
  }
  else {
    v11 = 0xffffffffffffffff;
  }
  v8 = __RNvCse8sEpx4w0MC_14delta_settings19subagent_delegation(a2);
  a0[2] = v4;
  a0[3] = v27;
  a0[4] = v28;
  a0[5] = v14;
  a0[6] = v15 as u64;
  a0[7] = v14;
  a0[8] = v16 as u64;
  a0[9] = v21 as u64;
  a0[10] = v16 as u64;
  a0[0xb] = v11;
  a0[0xc] = v29._0_8_;
  a0[0xd] = v29._8_8_;
  a0[0xe] = 0xfffffffffffffffe;
  v25 = SUB168(v20,0);
  v26 = SUB168(v20,8);
  a0[0x14] = v25;
  a0[0x15] = v26;
  *(&mut a0[0x16] as *mut bool) = v8 & 0xff == 1;
  *((a0 as i64 + 0xb1) as *mut u8) = 0;
  *((a0 as i64 + 0xb2) as *mut u8) = v19 as u8;
  *a0 = v18;
  a0[1] = v24;
  a0[0x17] = v23 as u64;
  a0[0x18] = v22;
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d960c; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost26compaction_token_threshold
// Demangled: <local_turns::LocalTurnsHost>::compaction_token_threshold
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost26compaction_token_threshold(mut a0: i64, mut a1: u64, mut a2: u64) -> u64
{
  let mut v1: [*mut i64; 2]; // stack - 0x60 | x8
  let mut v2: [*mut i64; 2]; // stack - 0x50 | x8
  let mut v3: u64; // x0 | x1 | x22 | x23
  let mut v4: i64; // tmp_ldxn | x8
  let mut v5: i64; // x9
  let mut v6: i64; // x22
  let mut v7: [u8; 16]; // x1:x0
  
  v7 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread17compact_at_tokens();
  v3 = SUB168(v7,8);
  if SUB168(v7,0) != 1 {
    v4 = *((a0 + 0x14f8) as *mut i64);
    v6 = *((a0 + 0x1500) as *mut i64);
    v5 = *((v6 + 0x10) as *mut i64);
    __RNvXsq_Csd3o7nXBhynO_6threadNtB5_16LanguageModelKeyINtNtCs8Mbv00yxnRz_4core7convert4FromRNtCseVDtDuS7p7U_14language_model13LanguageModelE4from(v1,a1);
    v7 = (**((v6 + 0xf8) as *mut *mut *const ()))(v4 + (v5 - 1 & 0xfffffffffffffff0) + 0x10,v1,a2);
    v3 = SUB168(v7,8);
    v4 = *v1[0];
    *v1[0] = v4 + -1;
    LORelease();
    if v4 != 1 { // branch-flip
      v4 = *v2[0];
      *v2[0] = v4 + -1;
      LORelease();
    }
    else {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v1);
      v4 = *v2[0];
      *v2[0] = v4 + -1;
      LORelease();
    }
    if v4 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v2);
    }
    if SUB168(v7,0) != 1 {
      return __RNvCs8IpwkmZUuEM_11thread_view25default_compact_at_tokens(a1);
    }
  }
  return v3;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9738; symbol: __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost9set_error
// Demangled: <local_turns::LocalTurnsHost>::set_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost9set_error(mut a0: i64, mut a1: *mut (), mut a2: u64) // return-dupe x2
{
  let mut v1: i64; // stack - 0x2e0 | x9
  let mut v2: u64; // stack - 0x190 | w8 | w9 | x0 | x19 | x9
  let mut v3: i32; // stack - 0x190 | stack - 0x1b0 | w8
  let mut v4: u8; // stack - 0x59 | w8
  let mut v5: *mut u64; // stack - 0x58 | x22
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: i64; // stack - 0x2d8 | x8
  let mut v8: u32; // stack - 0x18c | stack - 0x1ac | w9
  let mut v9: u64; // stack - 0x188 | stack - 0x1a8 | x0 | x10
  let mut v10: u64; // d0 | stack - 0x180 | stack - 0x1a0
  let mut v11: u64; // q0 | stack - 0x178 | stack - 0x198
  let mut v12: u64; // stack - 0x188 | x10 | x8
  let mut v13: u64; // d0 | stack - 0x180
  let mut v14: u64; // q0 | stack - 0x178
  let mut v15: *mut i32; // stack - 0x50 | x8
  let mut v16: *mut u8; // stack - 0x48 | x8
  
  memcpy(&mut v1,a1,0x130);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2,a0 + 0x1450);
  if v2 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
    v2 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v2);
    if v1 != 2 || v7 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v1);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
    return;
  }
  v10 = v13;
  v11 = v14;
  v3 = v2 as i32;
  v8 = v2._4_4_;
  v9 = v12;
  memcpy(&mut v2,a1,0x130);
  v4 = 0;
  v15 = &mut v3;
  v16 = &mut v4;
  v5 = &mut v2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a2,&mut v3,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v5,0x1095a5010);
  if v4 & 1 == 0 {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (v2 & v12 != 0xffffffffffffffff && (v2 != 2 || v12 != 0)) {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(&mut v2);
  }
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v3);
  if v9 == 0xffffffffffffffff {
    return;
  }
  v6 = *((v9 + 8) as *mut i64);
  *((v9 + 8) as *mut i64) = v6 + -1;
  LORelease();
  if v6 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d98cc; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15finish_shutdown
// Demangled: <local_turns::LocalTurns>::finish_shutdown
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15finish_shutdown(mut a0: *mut i64, mut a1: *mut i64) // return-dupe x2
{
  let mut v1: [u8; 16]; // q0 | stack - 0x108 | stack - 0x110 | stack - 0xb0 | w8 | w9 | x10 | x8 | x9
  let mut v2: [u8; 16]; // q2 | stack - 0xe0
  let mut v3: [u8; 48]; // stack - 0xa0
  let mut v4: *mut u8; // stack - 0x50 | x21
  let mut v5: i32; // stack - 0x110 | stack - 0x70 | w8
  let mut v6: u8; // stack - 0x41 | w8
  let mut v7: [u8; 16]; // q0 | stack - 0x110 | stack - 0xb0 | w8
  let mut v8: bool; // tmpzr | w21 | zr
  let mut v9: i64; // x9
  let mut v10: i64; // tmp_ldxn | x21 | x8
  let mut v11: i64; // x21
  let mut v12: *mut u64; // x22
  let mut v13: u64; // stack - 0x110 | x0 | x22
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: [u8; 16]; // q0 | q1 | stack - 0x100 | x8
  let mut v16: i64; // d1 | stack - 0xf0
  let mut v17: i64; // q1 | stack - 0xe8
  let mut v18: i64; // d1 | stack - 0xd0
  let mut v19: i64; // q1 | stack - 0xc8
  let mut v20: i64; // stack - 0xc0 | x8
  let mut v21: u32; // stack - 0x10c | stack - 0x6c | w9
  let mut v22: i64; // stack - 0x108 | stack - 0x68 | x0 | x10
  let mut v23: [u8; 16]; // q0 | stack - 0x100 | stack - 0x60
  
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(&mut a0[0x16]);
  *(&mut a0[0x16] as *mut u8) = 0xff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(&mut a0[0x12]);
  *(&mut a0[0x12] as *mut u8) = 0xff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(&mut a0[0xe]);
  *(&mut a0[0xe] as *mut u8) = 0xff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(&mut a0[0x10]);
  *(&mut a0[0x10] as *mut u8) = 0xff;
  if *a0 != 0 {
    __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[1]);
    v10 = a0[1];
    if v10 != 0 {
      v12 = a0[2] as *mut u64;
      if *v12 as *mut *const () != core::ptr::null_mut__ {
        (*(*v12 as *mut *const ()))(v10);
      }
      if v12[1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v12[1],v12[2]);
      }
    }
  }
  *a0 = 0;
  v9 = a0[0x18];
  v11 = *a1;
  v10 = *((v9 + 0x1548) as *mut i64);
  v13 = *((v9 + 0x1550) as *mut u64);
  *((v9 + 0x1548) as *mut u64) = 0;
  if v10 == 1 {
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v1,v9 + 0x10);
    __RNvNtCsaMBZRxWanwt_11local_turns9subagents25release_root_registration(v1,v13,v11);
  }
  v1._0_16_ = *(&mut a0[3] as *mut [u8; 16]);
  v16 = a0[7];
  v17 = a0[8];
  v2._0_16_ = *(&mut a0[9] as *mut [u8; 16]);
  v18 = a0[0xb];
  v19 = a0[0xc];
  v20 = a0[0xd];
  v15._0_16_ = *(&mut a0[5] as *mut [u8; 16]);
  a0[3] = 0;
  if v1._0_8_ != core::ptr::null_mut__ { // branch-flip
    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtB8_6string6StringyENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(v2);
    v1._0_16_ = *(&mut a0[0x1d] as *mut [u8; 16]);
    v15._0_8_ = a0[0x1f];
    a0[0x1d] = 0;
    if v1._0_8_ != core::ptr::null_mut__ {
// label_1015d9a18:
      v10 = *v1._0_8_;
      *v1._0_8_ = v10 + -1;
      LORelease();
      if v10 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v1);
      }
      v11 = *a1;
    }
    __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost11notify_view(a0[0x18] + 0x10,v11);
  }
  else {
    v1._0_16_ = *(&mut a0[0x1d] as *mut [u8; 16]);
    v15._0_8_ = a0[0x1f];
    a0[0x1d] = 0;
    if v1._0_8_ != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015d9a18 */ panic!("kuna: unstructured goto to label_1015d9a18");
    }
  }
  v14 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v11 + 0x28,*(&mut a0[0x19] as *mut u32),*((a0 as i64 + 0xcc) as *mut u32));
  if SUB168(v14,0) == 0 {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  (**((SUB168(v14,8) + 0x18) as *mut *mut *const ()))(v1);
  if v1._8_8_ != 0x6cbcca9837f777af || v1._0_8_ != 0x66a0914ba4c57414 as *mut i64 {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0);
  }
  v10 = a0[0x18];
  if *((SUB168(v14,0) + 0x1468) as *mut i64) != 0 { // branch-flip
    v8 = 1;
// label_1015d9bec:
    if *((v10 + 0x1558) as *mut u64) != 0 {
      __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095a5f28);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v7); // return-dupe
      return;
    }
    v7._0_16_ = *((v10 + 0x1560) as *mut [u8; 16]);
    *((v10 + 0x1560) as *mut u8) = 0xff;
    if v7[0] == 0xff {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v7);
      return;
    }
    v1._0_16_ = v7._0_16_;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v1);
    __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns30emit_activity_change_if_needed(a0,v8,a1);
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(v3,a0[0x18] + 0x10);
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v1,a0[0x18] + 0x1460);
    if v1._0_4_ == 0 {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v1);
      v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,v1);
      v1._0_8_ = v13 as *mut i64;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v1);
      return;
    }
    v23._0_16_ = v15._0_16_;
    v5 = v1._0_4_;
    v21 = v1._4_4_;
    v22 = v1._8_8_;
    v6 = 0;
    v1._8_8_ = &mut v5 as u64;
    v1._0_8_ = &mut v4 as *mut i64;
    v15._0_8_ = &mut v6 as u64;
    v4 = v3;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a1,&mut v5,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,v1,0x1095a5038);
    if v6 & 1 != 0 {
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v5);
      if v22 == -1 {
        return;
      }
      v10 = *((v22 + 8) as *mut i64);
      *((v22 + 8) as *mut i64) = v10 + -1;
      LORelease();
      if v10 != 1 {
        return;
      }
      DataMemoryBarrier(2,1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,0x50,8);
      return;
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
  }
  else if *((v10 + 0x1558) as *mut u64) <= 0x7ffffffffffffffe {
    v8 = *((v10 + 0x1560) as *mut u8) != 0xff;
    /* kuna: unstructured goto to label_1015d9bec */ panic!("kuna: unstructured goto to label_1015d9bec");
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095a6c40);
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9c98; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15has_active_work
// Demangled: <local_turns::LocalTurns>::has_active_work
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15has_active_work(mut a0: *mut (), mut a1: i64) -> u64
{
  let mut v1: i64; // stack - 0x60 | x8
  let mut v2: i64; // x9
  let mut v3: [u8; 16]; // x1:x0
  let mut v4: i64; // stack - 0x58 | x9
  
  v3 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 as i64 + 200) as *mut u32),*((a0 as i64 + 0xcc) as *mut u32));
  if (SUB168(v3,0) != 0 && ((**((SUB168(v3,8) + 0x18) as *mut *mut *const ()))(&mut v1), v4 == 0x6cbcca9837f777af && v1 == 0x66a0914ba4c57414)) {
    if *((SUB168(v3,0) + 0x1468) as *mut i64) == 0 {
      v2 = *((a0 as i64 + 0xc0) as *mut i64);
      if 0x7fffffffffffffff <= *((v2 + 0x1558) as *mut u64) {
        __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095a6c40);
        __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
      }
      if (*((v2 + 0x1560) as *mut u8) == 0xff && (*((a0 as i64 + 0xa0) as *mut u8) == 0xff)) {
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v1,v2 + 0x10);
        return __RNvNtCsaMBZRxWanwt_11local_turns9subagents33has_active_attached_subagent_work(&mut v1,a1);
      }
    }
    return 1;
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9db4; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns21has_active_local_work
// Demangled: <local_turns::LocalTurns>::has_active_local_work
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns21has_active_local_work(mut a0: *mut (), mut a1: i64) -> bool
{
  let mut v1: i64; // stack - 0x30 | x8
  let mut v2: [u8; 16]; // x1:x0
  let mut v3: i64; // stack - 0x28 | x9
  
  v2 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 as i64 + 200) as *mut u32),*((a0 as i64 + 0xcc) as *mut u32));
  if (SUB168(v2,0) != 0 && ((**((SUB168(v2,8) + 0x18) as *mut *mut *const ()))(&mut v1), v3 == 0x6cbcca9837f777af && v1 == 0x66a0914ba4c57414)) {
    if *((SUB168(v2,0) + 0x1468) as *mut i64) != 0 {
      return 1;
    }
    if *((*((a0 as i64 + 0xc0) as *mut i64) + 0x1558) as *mut u64) <= 0x7ffffffffffffffe {
      return *((*((a0 as i64 + 0xc0) as *mut i64) + 0x1560) as *mut u8) != 0xff;
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095a6c40);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9e9c; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns22stop_attached_subagent
// Demangled: <local_turns::LocalTurns>::stop_attached_subagent
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns22stop_attached_subagent(mut a0: *mut (), mut a1: u64, mut a2: *mut u64)
{
  __RNvNtCsaMBZRxWanwt_11local_turns9subagents22stop_attached_subagent(*((a0 as i64 + 0xc0) as *mut i64) + 0x10,a1,*a2); // tail-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015d9eac; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns23update_input_projection
// Demangled: <local_turns::LocalTurns>::update_input_projection
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns23update_input_projection(mut a0: *mut (), mut a1: *mut i64, mut a2: u64, mut a3: *mut i64) // return-dupe
{
  let mut v1: [u8; 16]; // q0 | stack - 0x258 | stack - 0x260
  let mut v2: u64; // stack - 0x288 | stack - 0x440 | x9
  let mut v3: u64; // stack - 0x280 | stack - 0x448 | x8
  let mut v4: u8; // stack - 0x248 | w20
  let mut v5: u8; // stack - 0x247 | w28
  let mut v6: *mut u8; // d0 | stack - 0x240 | w8 | w9 | x8
  let mut v7: *mut i64; // stack - 0x438 | stack - 0x450 | x1 | x19 | x9
  let mut v8: [u8; 312]; // stack - 0x3c0
  let mut v9: u8; // stack - 0x89
  let mut v10: i32; // stack - 0x240 | stack - 0xb0 | w8
  let mut v11: i64; // stack - 0x88 | x27
  let mut v12: [u8; 16]; // q1 | stack - 0x428
  let mut v13: u64; // stack - 0xb8 | x0
  let mut v14: i64; // d0 | stack - 0x278 | x8
  let mut v15: i64; // d8 | tmp_ldxn | x8
  let mut v16: i64; // tmp_ldxn | x8
  let mut v17: *mut (); // x0 | x25
  let mut v18: *mut (); // x0 | x24
  let mut v19: *mut u64; // x0 | x25
  let mut v20: *mut u64; // x0
  let mut v21: *mut (); // stack - 0x458 | x0 | x19 | x20
  let mut v22: i64; // tmp_ldxn | x21 | x8
  let mut v23: i64; // stack - 0x88 | x24 | x26 | x27
  let mut v24: u64; // x24
  let mut v25: u64; // stack - 0x430 | x2 | x22
  let mut v26: [u8; 16]; // q2 | stack - 0x418
  let mut v27: [u8; 16]; // q4 | stack - 0x408
  let mut v28: [u8; 16]; // q3 | stack - 0x3f8
  let mut v29: u64; // d1 | stack - 0x3e8
  let mut v30: u64; // q1 | stack - 0x3e0
  let mut v31: u64; // d2 | stack - 0x3d8
  let mut v32: u64; // q2 | stack - 0x3d0
  let mut v33: u64; // stack - 0x3c8 | x8
  let mut v34: u64; // stack - 0x288 | stack - 0x440 | x9
  let mut v35: u64; // stack - 0x280 | stack - 0x448 | x8
  let mut v36: u64; // q0 | stack - 0x270
  let mut v37: u64; // stack - 0x268 | x8
  let mut v38: i64; // stack - 0x260 | x1
  let mut v39: u64; // stack - 0x258
  let mut v40: u64; // stack - 0x250 | x8
  let mut v41: u8; // stack - 0x248 | w20
  let mut v42: u8; // stack - 0x247 | w28
  let mut v43: *mut i32; // q0 | stack - 0x238 | x10 | x9
  let mut v44: *mut i64; // stack - 0x230 | x8
  let mut v45: u64; // stack - 0xc0
  let mut v46: u32; // stack - 0x23c | stack - 0xac | w9
  let mut v47: *mut i32; // stack - 0x238 | stack - 0xa8 | x0 | x10
  let mut v48: u64; // stack - 0x80 | x19 | x26
  
  v22 = *a3;
  v23 = *((a0 as i64 + 0xc0) as *mut i64);
  v7 = a1;
  v25 = a2;
  __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns26request_projection_options(&mut v6,v23,v22);
  if v6 == 0x2 as *mut u8 {
    /* kuna: unstructured goto to label_1015d9f08 */ panic!("kuna: unstructured goto to label_1015d9f08");
  }
  memcpy(v8,&mut v6,0x180);
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v6,v23 + 0x1460);
  if v6 as i32 == 0 {
// label_1015da200:
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v6);
    v13 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v6);
    v45 = 0;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v13);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(v8);
    if (v38 != -1 && (v38 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v14);
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,v14 * 0x78,8);
    }
// label_1015d9f08:
    v22 = *a1;
    *a1 = v22 + -1;
    LORelease();
    if v22 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v7);
    return;
  }
  v10 = v6 as i32;
  v46 = v6._4_4_;
  v47 = v43;
  v9 = 1;
  v11 = 0;
  v6 = &mut v9;
  v43 = &mut v10;
  v44 = &mut v11;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v22,&mut v10,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v6,0x1095a4d00);
  v23 = v11;
  if v11 != 0 { // branch-flip
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v10);
    if v47 != 0xffffffffffffffff as *mut i32 {
      v15 = *(&mut v47[2] as *mut i64);
      *(&mut v47[2] as *mut i64) = v15 + -1;
      LORelease();
      if v15 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47,0x50,8);
      }
    }
    v21 = a0;
    if 0 <= (a2 as i64) {
      /* kuna: unstructured goto to label_1015da00c */ panic!("kuna: unstructured goto to label_1015da00c");
    }
    v24 = 0;
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v24,a2);
      v21 = a0;
// label_1015da00c:
      v5 = v42;
      v4 = v41;
      v3 = v35;
      v2 = v34;
      a0 = (v41 as u64) as *mut ();
      if a2 == 0 {
        v17 = 0x1 as *mut ();
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8) as *mut ();
        /* kuna: unstructured goto to label_1015da1f0 */ panic!("kuna: unstructured goto to label_1015da1f0");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v24 = 1;
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
      if !(v17 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v17,&mut a1[2],a2);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1c0,8) as *mut ();
// label_1015da1f0:
    if v18 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1c0);
      /* kuna: unstructured goto to label_1015da200 */ panic!("kuna: unstructured goto to label_1015da200");
    }
    memcpy(v18,v8,0x138);
    *((v18 as i64 + 0x138) as *mut u64) = v2;
    *((v18 as i64 + 0x140) as *mut u64) = v3;
    *((v18 as i64 + 0x148) as *mut i64) = v14;
    *((v18 as i64 + 0x150) as *mut u64) = v36;
    *((v18 as i64 + 0x158) as *mut u64) = v37;
    v1._8_8_ = v39;
    v1._0_8_ = v38;
    *((v18 as i64 + 0x160) as *mut [u8; 16]) = v1._0_16_;
    *((v18 as i64 + 0x170) as *mut u64) = v40;
    *((v18 as i64 + 0x178) as *mut u64) = a2;
    *((v18 as i64 + 0x180) as *mut *mut ()) = v17;
    *((v18 as i64 + 0x188) as *mut u64) = a2;
    *((v18 as i64 + 400) as *mut u8) = v4;
    *((v18 as i64 + 0x191) as *mut u8) = v5;
    *((v18 as i64 + 0x198) as *mut i64) = v23;
    *((v18 as i64 + 0x1a0) as *mut u64) = v48;
    *((v18 as i64 + 0x1b8) as *mut u8) = 0;
    v15 = a3[1];
    v23 = a3[2];
    if (v23 != -1 && (v16 = *((v23 + 8) as *mut i64), *((v23 + 8) as *mut i64) = v16 + 1, v16 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015da2a4) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v12,v22,0x1095a6b90);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x188,8) as *mut u64;
    if v19 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015da288 */ panic!("kuna: unstructured goto to label_1015da288");
    }
    v19[4] = v15;
    v1._0_16_ = *(&mut a3[3] as *mut [u8; 16]);
    *(&mut v19[0xe] as *mut [u8; 16]) = v28._0_16_;
    v19[0x10] = v29;
    v19[0x11] = v30;
    v19[0x12] = v31;
    v19[0x13] = v32;
    *(&mut v19[6] as *mut [u8; 16]) = v1._0_16_;
    *(&mut v19[8] as *mut [u8; 16]) = v12._0_16_;
    *v19 = v18 as u64;
    v19[1] = 0x1095a6ba8;
    v19[2] = a1 as u64;
    v19[3] = a2;
    v19[5] = v23;
    v19[0x14] = v33;
    *(&mut v19[10] as *mut [u8; 16]) = v26._0_16_;
    *(&mut v19[0xc] as *mut [u8; 16]) = v27._0_16_;
    *(&mut v19[0x30] as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v20 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v20 != core::ptr::null_mut__ {
      *v20 = v19 as u64;
      v20[1] = 0x1095a4938;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&mut v6,v22 + 0x298,v20,0x1095a4918,0x1095a6b90);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v21 as i64 + 0x70);
      *((v21 as i64 + 0x70) as *mut *mut u8) = v6;
      *((v21 as i64 + 0x78) as *mut *mut i32) = v43;
      return;
    }
  }
  else {
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
// label_1015da288:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x188);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x1015da2a4) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015da2a4; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns26request_projection_options
// Demangled: <local_turns::LocalTurns>::request_projection_options
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns26request_projection_options(mut a0: *mut u64, mut a1: i64, mut a2: u64) // return-dupe x2
{
  let mut v1: u64; // tmp
  let mut v2: i32; // tmp
  let mut v3: [u8; 16]; // q0 | stack - 0x138 | stack - 0x140 | x1:x0
  let mut v4: [u64; 39]; // stack - 0x630
  let mut v5: [i64; 47]; // stack - 0x4b8 | x8
  let mut v6: i64; // stack - 0x178 | x22
  let mut v7: i64; // stack - 0x148 | w25 | x8
  let mut v8: [u8; 16]; // q0 | stack - 0x160
  let mut v9: u64; // d0 | q0 | stack - 0x118 | stack - 0x220 | stack - 0x2e8
  let mut v10: *mut i64; // d1 | q0 | stack - 0x1c0 | stack - 0x288 | stack - 0xb8 | x8
  let mut v11: *mut i64; // d0 | stack - 0x340 | stack - 0x4f8 | x8
  let mut v12: *mut i64; // d1 | stack - 0x330 | stack - 0x4e8 | x8
  let mut v13: u64; // stack - 0x140 | stack - 0x310 | x9
  let mut v14: [*mut i64; 2]; // stack - 0x4d8 | x8
  let mut v15: [*mut i64; 2]; // stack - 0x4c8 | x8
  let mut v16: u8; // w0
  let mut v17: u64; // x0 | x22
  let mut v18: u64; // x23
  let mut v19: *mut i64; // stack - 0xe8 | x26 | x27
  let mut v20: *mut i64; // x27
  let mut v21: *mut i64; // x27
  let mut v22: i64; // d0 | stack - 0xd0 | tmp_ldxn | x1 | x25 | x8
  let mut v23: i64; // d0
  let mut v24: *mut i64; // d0 | stack - 0x4f8
  let mut v25: u64; // q0 | stack - 0x4f0
  let mut v26: *mut i64; // d1 | stack - 0x4e8
  let mut v27: u64; // q1 | stack - 0x4e0
  let mut v28: u64; // q0 | stack - 0x338 | stack - 0x4f0
  let mut v29: u64; // q1 | stack - 0x328 | stack - 0x4e0
  let mut v30: i64; // stack - 0x148 | stack - 0x318 | x8
  let mut v31: u64; // stack - 0x138 | stack - 0x308
  let mut v32: u64; // d0 | stack - 0x130 | stack - 0x300
  let mut v33: u64; // d0 | q0 | stack - 0x118 | stack - 0x220 | stack - 0x2e8
  let mut v34: u64; // d0 | q0 | stack - 0x110 | stack - 0x218 | stack - 0x2e0
  let mut v35: u64; // d1 | q0 | stack - 0x108 | stack - 0x210 | stack - 0x2d8
  let mut v36: u64; // d0 | q1 | stack - 0x100 | stack - 0x208 | stack - 0x2d0
  let mut v37: u64; // d1 | q0 | stack - 0x200 | stack - 0x2c8 | stack - 0xf8
  let mut v38: u64; // d0 | q1 | stack - 0x1f8 | stack - 0x2c0 | stack - 0xf0
  let mut v39: *mut i64; // d0 | q0 | stack - 0x1f0 | stack - 0x2b8 | stack - 0xe8
  let mut v40: i64; // d0 | q0 | stack - 0x1e8 | stack - 0x2b0 | stack - 0xe0
  let mut v41: u64; // d0 | q0 | stack - 0x1e0 | stack - 0x2a8 | stack - 0xd8
  let mut v42: i64; // d0 | q0 | stack - 0x1d8 | stack - 0x2a0 | stack - 0xd0
  let mut v43: u64; // d1 | q0 | stack - 0x1d0 | stack - 0x298 | stack - 0xc8
  let mut v44: u64; // d0 | q1 | stack - 0x1c8 | stack - 0x290 | stack - 0xc0
  let mut v45: *mut i64; // d1 | q0 | stack - 0x1c0 | stack - 0x288 | stack - 0xb8
  let mut v46: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x280 | stack - 0xb0
  let mut v47: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x278 | stack - 0xa8
  let mut v48: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x270 | stack - 0xa0
  let mut v49: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x268 | stack - 0x98
  let mut v50: u64; // d0 | q0 | stack - 0x198 | stack - 0x260 | stack - 0x90
  let mut v51: u64; // d1 | q0 | stack - 0x190 | stack - 0x258 | stack - 0x88
  let mut v52: u64; // d0 | q1 | stack - 0x188 | stack - 0x250 | stack - 0x80
  let mut v53: u64; // q0 | stack - 0x180 | stack - 0x248 | stack - 0x78 | x10
  let mut v54: u64; // d0 | q0 | stack - 0x118 | stack - 0x220 | stack - 0x2e8
  let mut v55: u64; // d0 | q0 | stack - 0x110 | stack - 0x218 | stack - 0x2e0
  let mut v56: u64; // d1 | q0 | stack - 0x108 | stack - 0x210 | stack - 0x2d8
  let mut v57: u64; // d0 | q1 | stack - 0x100 | stack - 0x208 | stack - 0x2d0
  let mut v58: u64; // d1 | q0 | stack - 0x200 | stack - 0x2c8 | stack - 0xf8
  let mut v59: u64; // d0 | q1 | stack - 0x1f8 | stack - 0x2c0 | stack - 0xf0
  let mut v60: *mut i64; // d0 | q0 | stack - 0x1f0 | stack - 0x2b8 | stack - 0xe8
  let mut v61: i64; // d0 | q0 | stack - 0x1e8 | stack - 0x2b0 | stack - 0xe0
  let mut v62: u64; // d0 | q0 | stack - 0x1e0 | stack - 0x2a8 | stack - 0xd8
  let mut v63: i64; // d0 | q0 | stack - 0x1d8 | stack - 0x2a0 | stack - 0xd0
  let mut v64: u64; // d1 | q0 | stack - 0x1d0 | stack - 0x298 | stack - 0xc8
  let mut v65: u64; // d0 | q1 | stack - 0x1c8 | stack - 0x290 | stack - 0xc0
  let mut v66: *mut i64; // d1 | q0 | stack - 0x1c0 | stack - 0x288 | stack - 0xb8
  let mut v67: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x280 | stack - 0xb0
  let mut v68: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x278 | stack - 0xa8
  let mut v69: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x270 | stack - 0xa0
  let mut v70: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x268 | stack - 0x98
  let mut v71: u64; // d0 | q0 | stack - 0x198 | stack - 0x260 | stack - 0x90
  let mut v72: u64; // d1 | q0 | stack - 0x190 | stack - 0x258 | stack - 0x88
  let mut v73: u64; // d0 | q1 | stack - 0x188 | stack - 0x250 | stack - 0x80
  let mut v74: u64; // q0 | stack - 0x180 | stack - 0x248 | stack - 0x78 | x10
  let mut v75: u64; // stack - 0x170 | x23
  let mut v76: u64; // stack - 0x168
  let mut v77: u64; // stack - 0x150 | x8
  let mut v78: u64; // stack - 0x140 | stack - 0x310 | x9
  let mut v79: u64; // stack - 0x138 | stack - 0x308
  let mut v80: u64; // d0 | stack - 0x130 | stack - 0x300 | x8
  let mut v81: u64; // d0 | q0 | stack - 0x110 | stack - 0x218 | stack - 0x2e0
  let mut v82: u64; // d1 | q0 | stack - 0x108 | stack - 0x210 | stack - 0x2d8
  let mut v83: u64; // d0 | q1 | stack - 0x100 | stack - 0x208 | stack - 0x2d0
  let mut v84: u64; // d1 | q0 | stack - 0x200 | stack - 0x2c8 | stack - 0xf8
  let mut v85: u64; // d0 | q1 | stack - 0x1f8 | stack - 0x2c0 | stack - 0xf0
  let mut v86: *mut i64; // d0 | q0 | stack - 0x1f0 | stack - 0x2b8 | stack - 0xe8 | x26 | x27 | x9
  let mut v87: i64; // d0 | q0 | stack - 0x1e8 | stack - 0x2b0 | stack - 0xe0 | x22
  let mut v88: u64; // d0 | q0 | stack - 0x1e0 | stack - 0x2a8 | stack - 0xd8
  let mut v89: i64; // d0 | q0 | stack - 0x1d8 | stack - 0x2a0 | stack - 0xd0 | x25
  let mut v90: u64; // d1 | q0 | stack - 0x1d0 | stack - 0x298 | stack - 0xc8
  let mut v91: u64; // d0 | q1 | stack - 0x1c8 | stack - 0x290 | stack - 0xc0
  let mut v92: u64; // d0 | q1 | stack - 0x1b8 | stack - 0x280 | stack - 0xb0
  let mut v93: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x278 | stack - 0xa8
  let mut v94: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x270 | stack - 0xa0
  let mut v95: u64; // d0 | q0 | stack - 0x1a0 | stack - 0x268 | stack - 0x98
  let mut v96: u64; // d0 | q0 | stack - 0x198 | stack - 0x260 | stack - 0x90
  let mut v97: u64; // d1 | q0 | stack - 0x190 | stack - 0x258 | stack - 0x88
  let mut v98: u64; // d0 | q1 | stack - 0x188 | stack - 0x250 | stack - 0x80
  let mut v99: u64; // q0 | stack - 0x180 | stack - 0x248 | stack - 0x78 | x10
  
  v4[0] = 0;
  __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25selected_model_resolution(v5,a1 + 0x10);
  if v5[0] == 2 {
    *a0 = 2;
    return;
  }
  memcpy(v4,v5,0x178);
  v11 = v24;
  v28 = v25;
  v12 = v26;
  v29 = v27;
  memcpy(v5,v4,0x138);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16agent_profile_id(&mut v6,a1 + 0x10);
  if v6 != -1 { // branch-flip
    __RNvCse8sEpx4w0MC_14delta_settings22recorded_agent_profile(&mut v7,v75,v76,a2);
    if v6 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v75,v6,1);
    }
    v70 = v95;
    v71 = v96;
    v72 = v97;
    v73 = v98;
    v74 = v99;
    v62 = v88;
    v63 = v89;
    v64 = v90;
    v65 = v91;
    v68 = v93;
    v69 = v94;
    v66 = v10;
    v67 = v92;
    v54 = v9;
    v55 = v81;
    v56 = v82;
    v57 = v83;
    v60 = v86;
    v61 = v87;
    v58 = v84;
    v59 = v85;
    if v7 != -1 { // branch-flip
      v49 = v95;
      v50 = v96;
      v51 = v97;
      v52 = v98;
      v53 = v99;
      v41 = v88;
      v42 = v89;
      v43 = v90;
      v44 = v91;
      v45 = v10;
      v46 = v92;
      v47 = v93;
      v48 = v94;
      v33 = v9;
      v34 = v81;
      v35 = v82;
      v36 = v83;
      v37 = v84;
      v38 = v85;
      v39 = v86;
      v40 = v87;
      v32 = v80;
      v31 = v79;
      v30 = v7;
      v13 = v78;
      if v7 != -2 {
        v17 = __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools20subagent_tool_access(a1 + 0x10,v99 & 0xffffffff,*((a1 + 0x14a0) as *mut i64) + (*((*((a1 + 0x14a8) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*((a1 + 0x14a8) as *mut i64),a2);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCshTRkAf01xzq_14agent_profiles12AgentProfileECsaMBZRxWanwt_11local_turns(&mut v7);
        /* kuna: unstructured goto to label_1015da504 */ panic!("kuna: unstructured goto to label_1015da504");
      }
    }
    else {
      v30 = -2;
    }
    v13 = v78;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v13);
    *a0 = 2;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(v5);
    v22 = *v11;
    *v11 = v22 + -1;
    LORelease();
    if v22 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v11);
    }
    v22 = *v12;
    *v12 = v22 + -1;
    LORelease();
    if v22 != 1 {
      /* kuna: unstructured goto to label_1015da734 */ panic!("kuna: unstructured goto to label_1015da734");
    }
    DataMemoryBarrier(2,1);
  }
  else {
    v17 = __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools20subagent_tool_access(a1 + 0x10,2,*((a1 + 0x14a0) as *mut i64) + (*((*((a1 + 0x14a8) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,*((a1 + 0x14a8) as *mut i64),a2);
// label_1015da504:
    __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost21attempt_tool_registry(&mut v7,a1 + 0x10,a2);
    __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools21turn_tool_definitions(v8,&mut v7,v5,a1 + 0x10,v17);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBT_4sync3ArcDNtCsjRfj4QlNGuc_5tools7AnyToolEL_EEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v7);
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCshxvaOLs88l5_5alloc6string6StringINtNtBT_4sync3ArcDNtCsjRfj4QlNGuc_5tools7AnyToolEL_EEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v9);
    if v87 != 0 {
      if v89 != 0 {
        v20 = &mut v86[1];
        v22 = *v86;
        v18 = CONCAT17(-(0 <= v22),CONCAT16(-(b'\0' <= (((v22 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v22 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v22 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v22 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v22 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v22 as u64) >> 8) as u8)),-(b'\0' <= (v22 as u8))))))))) & 0x8080808080808080;
        v19 = v86;
        v22 = v89;
        loop {
          while v18 == 0 {
            v21 = &mut v20[1];
            v23 = *v20;
            v19 = &mut v19[-0x18];
            v18 = CONCAT17(-(0 <= v23),CONCAT16(-(b'\0' <= (((v23 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v23 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v23 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v23 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v23 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v23 as u64) >> 8) as u8)),-(b'\0' <= (v23 as u8))))))))) & 0x8080808080808080;
            v20 = v21;
          }
          v1 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
          v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
          v2 = ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32;
          if v19[-v2 as i64 * 3 + -3] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19[-v2 as i64 * 3 + -2],v19[-v2 as i64 * 3 + -3],1);
          }
          v18 = v18 - 1 & v18;
          v22 -= 1;
          if !(v22 != 0) {
            break;
          }
        }
      }
      v22 = v87 * 0x19 + 0x21;
      if v22 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v86[v87 * -3 + -3],v22,8);
      }
    }
    if v10 != core::ptr::null_mut__ {
      v22 = *v10;
      *v10 = v22 + -1;
      LORelease();
      if v22 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCscs23McpvJh7_8language17language_registry16LanguageRegistryE9drop_slowBK_(&mut v10);
      }
    }
    __RNvNtNtCs5yj3heXl1W2_12delta_common11thread_view17thinking_selector35thinking_request_settings_for_model(&mut v7,a1 + 0x10,&mut v11,v5);
    v3._8_8_ = v79;
    v3._0_8_ = v78;
    *(&mut a0[0x2c] as *mut [u8; 16]) = v3._0_16_;
    a0[0x2e] = v80;
    v3._0_16_ = __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost20compaction_threshold(a1 + 0x10,v5,a2);
    memcpy(a0,v5,0x138);
    v16 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread9fast_mode(a1 + 0x10);
    a0[0x27] = SUB168(v3._0_16_,0);
    a0[0x28] = SUB168(v3._0_16_,8);
    *(&mut a0[0x29] as *mut [u8; 16]) = v8._0_16_;
    a0[0x2b] = v77;
    *(&mut a0[0x2f] as *mut u8) = v7 as u8;
    *((a0 as i64 + 0x179) as *mut u8) = v16;
    v22 = *v11;
    *v11 = v22 + -1;
    LORelease();
    if v22 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v11);
    }
    v22 = *v12;
    *v12 = v22 + -1;
    LORelease();
    if v22 != 1 {
      /* kuna: unstructured goto to label_1015da734 */ panic!("kuna: unstructured goto to label_1015da734");
    }
    DataMemoryBarrier(2,1);
  }
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v12);
// label_1015da734:
  v22 = *v14[0];
  *v14[0] = v22 + -1;
  LORelease();
  if v22 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
  }
  v22 = *v15[0];
  *v15[0] = v22 + -1;
  LORelease();
  if v22 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015da794; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns28reconcile_attached_subagents
// Demangled: <local_turns::LocalTurns>::reconcile_attached_subagents
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns28reconcile_attached_subagents(mut a0: *mut (), mut a1: *mut i64)
{
  let mut v1: [u8; 16]; // q0 | stack - 0x138 | stack - 0x140
  let mut v2: [u64; 160]; // stack - 0x1560
  let mut v3: [u8; 16]; // q0 | stack - 0xc8
  let mut v4: u64; // stack - 0x140
  let mut v5: i64; // tmp_ldxn | x21 | x8
  let mut v6: *mut (); // x0 | x22
  let mut v7: *mut u64; // x0
  let mut v8: *mut [u8; 16]; // x20
  let mut v9: i64; // x21 | x24
  let mut v10: i64; // d8 | q0
  let mut v11: u64; // stack - 0x1060
  let mut v12: u64; // stack - 0x138
  let mut v13: [u8; 16]; // q2 | stack - 0xb8
  let mut v14: [u8; 16]; // q1 | stack - 0xa8
  let mut v15: u64; // d0 | stack - 0x98
  let mut v16: u64; // q0 | stack - 0x90
  let mut v17: u64; // d0 | stack - 0x88
  let mut v18: u64; // q0 | stack - 0x80
  let mut v19: u64; // d2 | stack - 0x78
  let mut v20: u64; // q2 | stack - 0x70
  let mut v21: u64; // stack - 0x68 | x8
  
  v11 = 0;
  v2[0] = 0;
  v8 = (a0 as i64 + 0xa0) as *mut [u8; 16];
  if (*v8)[0] != 0xff {
    __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns40reconcile_attached_subagent_registration(a0,a1); // return-dupe
    return;
  }
  v9 = *((a0 as i64 + 0xc0) as *mut i64);
  if __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread32has_preparing_attached_subagents(v9 + 0x10) == 0 {
    __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns40reconcile_attached_subagent_registration(a0,a1);
    return;
  }
  __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v2,v9 + 0x10);
  v10 = a1[1];
  v9 = a1[2];
  if v9 != -1 {
    v5 = *((v9 + 8) as *mut i64);
    *((v9 + 8) as *mut i64) = v5 + 1;
    if v5 < 0 {
      (*(SoftwareBreakpoint(1,0x1015da958) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
  }
  v5 = *a1;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v3,v5,0x1095a6bc8);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4270,8) as *mut ();
  if v6 != core::ptr::null_mut__ { // branch-flip
    memcpy(v6,v2,0x1420);
    *((v6 as i64 + 0x1420) as *mut i64) = v10;
    v10 = a1[4];
    *((v6 as i64 + 0x1430) as *mut i64) = a1[3];
    *((v6 as i64 + 0x1438) as *mut i64) = v10;
    *((v6 as i64 + 0x1470) as *mut u64) = v15;
    *((v6 as i64 + 0x1478) as *mut u64) = v16;
    *((v6 as i64 + 0x1480) as *mut u64) = v17;
    *((v6 as i64 + 0x1488) as *mut u64) = v18;
    *((v6 as i64 + 0x1490) as *mut u64) = v19;
    *((v6 as i64 + 0x1498) as *mut u64) = v20;
    *((v6 as i64 + 0x1440) as *mut [u8; 16]) = v3._0_16_;
    *((v6 as i64 + 0x1450) as *mut [u8; 16]) = v13._0_16_;
    *((v6 as i64 + 0x1428) as *mut i64) = v9;
    *((v6 as i64 + 0x14a0) as *mut u64) = v21;
    *((v6 as i64 + 0x1460) as *mut [u8; 16]) = v14._0_16_;
    *((v6 as i64 + 17000) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v7 != core::ptr::null_mut__ {
      *v7 = v6 as u64;
      v7[1] = 0x1095a4958;
      __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&mut v4,v5 + 0x298,v7,0x1095a4918,0x1095a6bc8);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECsaMBZRxWanwt_11local_turns(v8);
      v1._8_8_ = v12;
      v1._0_8_ = v4;
      *v8 = v1._0_16_;
      v4 = 0xffffffffffffffff;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE4emitNtBV_15LocalTurnsEventEBV_(a1,&mut v4);
      __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns40reconcile_attached_subagent_registration(a0,a1);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4270);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  (*(SoftwareBreakpoint(1,0x1015da958) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015da958; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns30emit_activity_change_if_needed
// Demangled: <local_turns::LocalTurns>::emit_activity_change_if_needed
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns30emit_activity_change_if_needed(mut a0: *mut (), mut a1: u32, mut a2: *mut i64) // return-dupe x2
{
  let mut v1: i64; // stack - 0xb0 | x8
  let mut v2: [u8; 16]; // x1:x0
  let mut v3: i64; // stack - 0xa8 | x9
  
  v2 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(*a2 + 0x28,*((a0 as i64 + 200) as *mut u32),*((a0 as i64 + 0xcc) as *mut u32));
  if SUB168(v2,0) != 0 {
    (**((SUB168(v2,8) + 0x18) as *mut *mut *const ()))(&mut v1);
    if v3 == 0x6cbcca9837f777af && v1 == 0x66a0914ba4c57414 {
      if *((SUB168(v2,0) + 0x1468) as *mut i64) != 0 { // branch-flip
        if a1 & 1 != 0 {
          return;
        }
      }
      else {
        if 0x7fffffffffffffff <= *((*((a0 as i64 + 0xc0) as *mut i64) + 0x1558) as *mut u64) {
          __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095a6c40);
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here, return-dupe
        }
        if a1 == (*((*((a0 as i64 + 0xc0) as *mut i64) + 0x1560) as *mut u8) != 0xff) {
          return;
        }
      }
      v1 = -1;
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE4emitNtBV_15LocalTurnsEventEBV_(a2,&mut v1);
      return;
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,s_1095a48e0);
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015daa60; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns30shutdown_preserving_generation
// Demangled: <local_turns::LocalTurns>::shutdown_preserving_generation
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns30shutdown_preserving_generation(mut a0: i64, mut a1: *mut u64)
{
  let mut v1: u8; // stack - 0x3a
  let mut v2: u8; // stack - 0x39 | w8
  let mut v3: *mut u8; // stack - 0x38 | x9
  let mut v4: i64; // stack - 0x30 | x8
  let mut v5: *mut u8; // stack - 0x28 | x8
  
  v1 = 1;
  v4 = a0 + 200;
  v2 = 0;
  v3 = &mut v1;
  v5 = &mut v2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a1,a0 + 200,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,&mut v3,0x1095a55d8);
  if v2 & 1 != 0 {
    __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15finish_shutdown(a0,a1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015daaec; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns3new
// Demangled: <local_turns::LocalTurns>::new
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns3new(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut u64, mut a3: u64, mut a4: *mut (), mut a5: u64, mut a6: u64, mut a7: u64, mut a8: *mut u64, mut a9: *mut u64, mut a10: *mut [u8; 16], mut a11: u64, mut a12: u64, mut a13: u64, mut a14: u64, mut a15: *mut [u8; 16], mut a16: *mut [u8; 16], mut a17: u64, mut a18: *mut u64)
{
  let mut v1: *mut i64; // x10
  let mut v2: u32; // stack - 0x40cc | w9
  let mut v3: u32; // stack - 0x40d0 | w8
  let mut v4: u8; // stack - 0x40f4 | w8
  let mut v5: [u8; 16]; // q3 | stack - 0x16a8 | stack - 0x16b0
  let mut v6: [u8; 16]; // q2 | stack - 0x1698 | stack - 0x16a0
  let mut v7: [u8; 16]; // q1 | q3 | ram 0x1095a4c48 | stack - 0x1641 | stack - 0x1678 | stack - 0x1680 | x1:x0
  let mut v8: [u8; 16]; // q2 | stack - 0x1651 | stack - 0x1658 | stack - 0x1660
  let mut v9: [u8; 16]; // q0 | stack - 0x1641 | stack - 0x1648 | stack - 0x1649 | stack - 0x1650
  let mut v10: [u8; 16]; // stack - 0x16c8
  let mut v11: [u8; 16]; // stack - 0x16c8
  let mut v12: *mut u64; // stack + 0x0 | x24
  let mut v13: *mut [u8; 16]; // stack + 0x8 | x25
  let mut v14: u64; // stack + 0x10 | x23
  let mut v15: u64; // stack + 0x18 | x19
  let mut v16: u64; // stack + 0x20 | x20
  let mut v17: u64; // stack + 0x28 | stack - 0x4118 | x8
  let mut v18: *mut u64; // stack + 0x48 | stack - 0x40c8 | x19 | x20 | x8
  let mut v19: [u8; 16]; // q0 | stack - 0x40c0
  let mut v20: [u8; 16]; // d0 | q0 | q1 | q2 | stack - 0x16d0 | stack - 0x40c0
  let mut v21: [u8; 16]; // d0 | q0 | stack - 0x2ba0
  let mut v22: *mut i64; // d0 | stack - 0x1758 | x0 | x22 | x26 | x8
  let mut v23: [u8; 4032]; // stack - 0x4020
  let mut v24: u64; // q1 | stack - 0x2b88
  let mut v25: u64; // d0 | stack - 0x2bb0
  let mut v26: *mut u64; // stack - 0x4028 | x0 | x22 | x23 | x8
  let mut v27: [u8; 32]; // stack - 0x16f0
  let mut v28: u64; // d1 | stack - 0xa8
  let mut v29: [u8; 16]; // d1 | q0 | q1 | ram 0x107d9c440 | stack - 0x1750 | x0
  let mut v30: *mut [u8; 16]; // stack - 0x88 | x0 | x24
  let mut v31: [u8; 16]; // q0 | stack - 0x1770
  let mut v32: *mut u64; // x0 | x21
  let mut v33: *mut u64; // stack - 0x4028 | x0 | x22 | x23 | x8
  let mut v34: *mut (); // x0 | x25
  let mut v35: *mut u64; // x0 | x25
  let mut v36: *mut [u8; 16]; // stack + 0x30 | stack - 0x4120 | x0 | x24 | x8
  let mut v37: *mut i64; // x0 | x1 | x26 | x8
  let mut v38: *mut [u8; 16]; // stack + 0x38 | stack - 0x4110 | x0 | x20 | x26 | x8
  let mut v39: i64; // x1
  let mut v40: i64; // tmp_ldxn | x0 | x8
  let mut v41: *mut *const (); // pc | x9
  let mut v42: *mut i64; // stack - 0x1758 | x0 | x22 | x26
  let mut v43: u64; // stack - 0x4108 | x20 | x28 | x9
  let mut v44: [u8; 16]; // d0 | q0
  let mut v45: [u8; 16]; // d0 | q0
  let mut v46: u64; // d0 | q0
  let mut v47: u64; // d1 | q0
  let mut v48: u64; // q0
  let mut v49: u64; // q1
  let mut v50: [u8; 16]; // q1 | stack - 0x40b0
  let mut v51: u64; // d0 | stack - 0x40a0
  let mut v52: u64; // q0 | stack - 0x4098
  let mut v53: u64; // d1 | stack - 0x4090
  let mut v54: u64; // q1 | stack - 0x4088
  let mut v55: u64; // d0 | stack - 0x4080
  let mut v56: u64; // q0 | stack - 0x4078
  let mut v57: u64; // d1 | stack - 0x4070
  let mut v58: u64; // q1 | stack - 0x4068
  let mut v59: u64; // d0 | stack - 0x4060
  let mut v60: u64; // q0 | stack - 0x4058
  let mut v61: u64; // d1 | stack - 0x4050
  let mut v62: u64; // q1 | stack - 0x1658 | stack - 0x4048
  let mut v63: u64; // d0 | stack - 0x1650 | stack - 0x4040
  let mut v64: u64; // q0 | stack - 0x1648 | stack - 0x4038
  let mut v65: u64; // stack - 0x4030 | x8
  let mut v66: u64; // stack - 0x3060
  let mut v67: u64; // d0 | stack - 0x2c00
  let mut v68: u64; // q0 | stack - 0x2bf8
  let mut v69: [u8; 16]; // q1 | stack - 0x2bf0
  let mut v70: [u8; 16]; // q0 | stack - 0x2be0
  let mut v71: u64; // d0 | stack - 0x2bd0
  let mut v72: u64; // q0 | stack - 0x2bc8
  let mut v73: u64; // d1 | stack - 0x2bc0
  let mut v74: u64; // q1 | stack - 0x2bb8
  let mut v75: u64; // q0 | stack - 0x2ba8
  let mut v76: u64; // d1 | stack - 0x2b90 | x8
  let mut v77: [u8; 16]; // q1 | stack - 0x2b80
  let mut v78: [u8; 16]; // q0 | stack - 0x2b70
  let mut v79: u64; // d0 | stack - 0x2b60
  let mut v80: u64; // q0 | stack - 0x2b58
  let mut v81: u64; // d1 | stack - 0x2b50
  let mut v82: u64; // q1 | stack - 0x2b48
  let mut v83: u64; // d0 | stack - 0x2b40
  let mut v84: u64; // q0 | stack - 0x2b38
  let mut v85: u64; // stack - 0x2060
  let mut v86: *mut *mut u64; // stack - 0x1780 | x8
  let mut v87: *mut u64; // stack - 0x1778 | x0 | x21
  let mut v88: u64; // stack - 0x1760 | x8
  let mut v89: u64; // d0 | q1 | stack - 0x1740
  let mut v90: u64; // d1 | stack - 0x1738 | stack - 0xa8
  let mut v91: u64; // q1 | stack - 0x1730 | stack - 0xa0
  let mut v92: [u8; 16]; // q0 | q2 | stack - 0x1728 | stack - 0x98
  let mut v93: u64; // d0 | stack - 0x1718
  let mut v94: u64; // q0 | stack - 0x1710
  let mut v95: u64; // d1 | stack - 0x1708
  let mut v96: u64; // q1 | stack - 0x1700
  let mut v97: u64; // stack - 0x16f8 | x8
  let mut v98: [u8; 16]; // d0 | q0 | q1 | q3 | stack - 0x16c0 | stack - 0x40b0
  let mut v99: u64; // d0 | stack - 0x16b0 | stack - 0x40a0
  let mut v100: u64; // q0 | stack - 0x16a8 | stack - 0x4098
  let mut v101: u64; // d1 | d3 | stack - 0x16a0 | stack - 0x4090
  let mut v102: u64; // q1 | q3 | stack - 0x1698 | stack - 0x4088
  let mut v103: u64; // d0 | d2 | stack - 0x1690 | stack - 0x4080
  let mut v104: u64; // q0 | q2 | stack - 0x1688 | stack - 0x4078
  let mut v105: u64; // d1 | d3 | stack - 0x1680 | stack - 0x4070
  let mut v106: u64; // q1 | q3 | stack - 0x1678 | stack - 0x4068
  let mut v107: u64; // d0 | stack - 0x1670 | stack - 0x4060 | x8
  let mut v108: u64; // q0 | stack - 0x1668 | stack - 0x4058
  let mut v109: u64; // d1 | stack - 0x1660 | stack - 0x4050
  let mut v110: [u8; 7]; // stack - 0x1658
  let mut v111: u8; // stack - 0x1651
  let mut v112: [u8; 7]; // stack - 0x1650
  let mut v113: u8; // stack - 0x1649
  let mut v114: [u8; 7]; // stack - 0x1648
  let mut v115: u8; // stack - 0x1641
  let mut v116: u64; // stack - 0x1640 | stack - 0x4030 | x8
  let mut v117: [u8; 7]; // stack - 0x1638
  let mut v118: *mut i64; // d0 | stack - 0x1540 | stack - 0x1758
  let mut v119: u64; // q0 | stack - 0x1538 | stack - 0x1750
  let mut v120: u64; // d1 | stack - 0x1530 | stack - 0x1748
  let mut v121: u64; // q1 | stack - 0x1528 | stack - 0x1740
  let mut v122: [u8; 16]; // q0 | stack - 0x1510 | stack - 0x1728
  let mut v123: u64; // d0 | stack - 0x1500 | stack - 0x1718
  let mut v124: u64; // q0 | stack - 0x14f8 | stack - 0x1710
  let mut v125: u64; // d1 | stack - 0x14f0 | stack - 0x1708
  let mut v126: u64; // q1 | stack - 0x14e8 | stack - 0x1700
  let mut v127: u64; // stack - 0x14e0 | stack - 0x16f8 | x8
  let mut v128: u64; // stack - 0x1060
  let mut v129: u64; // q1 | stack - 0xa0
  let mut v130: [u8; 16]; // q2 | stack - 0x98
  let mut v131: *mut u64; // stack - 0x80 | x0 | x25
  let mut v132: *mut [u8; 16]; // stack - 0x78 | x0 | x26
  
  v128 = 0;
  v85 = 0;
  v66 = 0;
  v59 = 0;
  __RNvNtCs9gzNNEMJy83_12delta_runner10turn_tools25create_base_tool_registry(v19,a17);
  v40 = *((a4 as i64 + 0x10) as *mut i64);
  v41 = *((a4 as i64 + 0x38) as *mut *mut *const ());
  if (*v41)(a3 + (v40 - 1 & 0xfffffffffffffff0) + 0x10) != 0 {
    __RINvMsd_CsjRfj4QlNGuc_5toolsNtB6_12ToolRegistry3addNtNtB6_14delta_settings17DeltaSettingsToolECsaMBZRxWanwt_11local_turns(v19);
  }
  v107 = v59;
  v108 = v60;
  v109 = v61;
  v111 = ((v62 as u64) >> 0x38) as u8;
  v110 = v62 as [u8; 7];
  v113 = ((v63 as u64) >> 0x38) as u8;
  v112 = v63 as [u8; 7];
  v115 = ((v64 as u64) >> 0x38) as u8;
  v114 = v64 as [u8; 7];
  v116 = v65;
  v99 = v51;
  v100 = v52;
  v101 = v53;
  v102 = v54;
  v103 = v55;
  v104 = v56;
  v105 = v57;
  v106 = v58;
  v20._0_16_ = v19._0_16_;
  v98._0_16_ = v50._0_16_;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut u64;
  if v32 != core::ptr::null_mut__ { // branch-flip
    v18 = a18;
    v32[1] = 1;
    v32[0xe] = v107;
    v32[0xf] = v108;
    v32[0x10] = v109;
    v32[0x11] = CONCAT17(v111,v110);
    v32[0x12] = CONCAT17(v113,v112);
    v32[0x13] = CONCAT17(v115,v114);
    v32[0x14] = v116;
    v32[6] = v99;
    v32[7] = v100;
    v32[8] = v101;
    v32[9] = v102;
    v32[10] = v103;
    v32[0xb] = v104;
    v32[0xc] = v105;
    v32[0xd] = v106;
    *(&mut v32[2] as *mut [u8; 16]) = v20._0_16_;
    *(&mut v32[4] as *mut [u8; 16]) = v98._0_16_;
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v20,a1);
    v38 = a16;
    v36 = a15;
    v2 = *(&mut v18[1] as *mut u32);
    v3 = *((v18 as i64 + 0xc) as *mut u32);
    v43 = v18[2];
    if (v43 != 0xffffffffffffffff && (v40 = *((v43 + 8) as *mut i64), *((v43 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    *v32 = 2;
    __RNvMNtCs5msrwDcjMdD_5watch8snapshotINtB2_5StateNtNtCs3D23YHuNlAj_7deltadb18remote_sync_signal9SyncRoundE9subscribeCsaMBZRxWanwt_11local_turns(v21,a15,*(a15[1] as *mut u64));
    v22 = (*(*v38 as *mut i64) + 0x10) as *mut i64;
    v7._0_16_ = __RINvMs1_NtNtCs1l1avPAxHTj_8arc_swap4debt4listNtB6_9LocalNode4withINtNtNtBa_8strategy6hybrid16HybridProtectionINtNtCshxvaOLs88l5_5alloc4sync3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEEENCNvXs3_B14_INtB14_14HybridStrategyNtB14_13DefaultConfigEINtNtB16_6sealed13InnerStrategyB1J_E4load0ECsaMBZRxWanwt_11local_turns(&mut v22);
    v37 = SUB168(v7._0_16_,8);
    v42 = SUB168(v7._0_16_,0);
    if v37 != core::ptr::null_mut__ {
      v40 = *v42;
      *v42 = v40 + 1;
      if v40 < 0 {
        (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
        return;
      }
      v1 = *v37 as *mut i64;
      if v1 == &mut v42[2] {
        *v37 = 3;
      }
      if v1 != &mut v42[2] {
        v40 = *v42;
        *v42 = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          v22 = v42;
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&mut v22);
        }
      }
    }
    *(v38[1] as *mut i64) = v42[2];
    v4 = *(&mut v42[3] as *mut u8);
    v22 = v42;
    memcpy(v23,v20,0x1420);
    v71 = *a2;
    v72 = a2[1];
    v73 = a2[2];
    v74 = a2[3];
    v67 = *a8;
    v68 = a8[1];
    v69._0_16_ = *(&mut a8[2] as *mut [u8; 16]);
    v70._0_16_ = *(&mut a8[4] as *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v33 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1578,8) as *mut u64;
    if v33 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db330 */ panic!("kuna: unstructured goto to label_1015db330");
    }
    v17 = a14;
    v16 = a13;
    v15 = a12;
    v14 = a11;
    v13 = a10;
    v12 = a9;
    *v33 = 1;
    v33[1] = 1;
    memcpy(&mut v33[2],v23,0x1470);
    *(&mut v33[0x290] as *mut u32) = v2;
    *((v33 as i64 + 0x1484) as *mut u32) = v3;
    v33[0x291] = v43;
    v46 = v18[4];
    v33[0x292] = v18[3];
    v33[0x293] = v46;
    v33[0x294] = a3;
    v33[0x295] = a4 as u64;
    v33[0x296] = a5;
    v33[0x297] = a6;
    v33[0x298] = a7;
    v46 = v12[1];
    v47 = v12[2];
    v49 = v12[3];
    v33[0x299] = *v12;
    v33[0x29a] = v46;
    v33[0x29b] = v47;
    v33[0x29c] = v49;
    v46 = *(v13[1] as *mut u64);
    v47 = *(&mut v13[1][8] as *mut u64);
    *(&mut v33[0x29d] as *mut [u8; 16]) = *v13;
    v33[0x29f] = v46;
    v33[0x2a0] = v47;
    v33[0x2a1] = v14;
    v33[0x2a2] = v15;
    v33[0x2a3] = v16;
    v33[0x2a4] = v17;
    v33[0x2a5] = v32 as u64;
    *(&mut v33[0x2a6] as *mut [u8; 16]) = v21._0_16_;
    v33[0x2a8] = v76;
    v33[0x2a9] = 0;
    v33[0x2ab] = 0;
    *(&mut v33[0x2ac] as *mut u8) = 0xff;
    *(&mut v33[0x2ae] as *mut u8) = v4;
    v26 = v33;
    v40 = *v42;
    *v42 = v40 + -1;
    LORelease();
    if v40 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedbEE9drop_slowCsaMBZRxWanwt_11local_turns(&mut v22);
    }
    __RNvMs2_NtCsd3o7nXBhynO_6thread10generationNtB7_6Thread24generation_state_changes(&mut v24,a1);
    v21._0_16_ = *v38;
    v76 = *(v38[1] as *mut u64);
    if (v43 != 0xffffffffffffffff && (v40 = *((v43 + 8) as *mut i64), *((v43 + 8) as *mut i64) = v40 + 1, v40 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
      return;
    }
    v42 = *v18 as *mut i64;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v22,v42,0x1095a6b78);
    v123 = v93;
    v124 = v94;
    v125 = v95;
    v126 = v96;
    v127 = v97;
    v118 = v22;
    v119 = v29._0_8_;
    v120 = v29._8_8_;
    v121 = v89;
    v122._0_16_ = v92._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x290,8) as *mut ();
    if v34 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db33c */ panic!("kuna: unstructured goto to label_1015db33c");
    }
    memcpy(v34,v20,0x1f8);
    *((v34 as i64 + 0x1f8) as *mut u32) = v2;
    *((v34 as i64 + 0x1fc) as *mut u32) = v3;
    *((v34 as i64 + 0x200) as *mut u64) = v43;
    v48 = v18[4];
    *((v34 as i64 + 0x208) as *mut u64) = v18[3];
    *((v34 as i64 + 0x210) as *mut u64) = v48;
    *((v34 as i64 + 600) as *mut u64) = v79;
    *((v34 as i64 + 0x260) as *mut u64) = v80;
    *((v34 as i64 + 0x268) as *mut u64) = v81;
    *((v34 as i64 + 0x270) as *mut u64) = v82;
    *((v34 as i64 + 0x278) as *mut u64) = v83;
    *((v34 as i64 + 0x280) as *mut u64) = v84;
    *((v34 as i64 + 0x218) as *mut u64) = v21._0_8_;
    *((v34 as i64 + 0x220) as *mut u64) = v21._8_8_;
    *((v34 as i64 + 0x228) as *mut u64) = v76;
    *((v34 as i64 + 0x230) as *mut u64) = v24;
    *((v34 as i64 + 0x238) as *mut [u8; 16]) = v77._0_16_;
    *((v34 as i64 + 0x248) as *mut [u8; 16]) = v78._0_16_;
    *((v34 as i64 + 0x288) as *mut u8) = 0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
    if v35 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db348 */ panic!("kuna: unstructured goto to label_1015db348");
    }
    *v35 = v34 as u64;
    v35[1] = 0x1095a48f8;
    __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECsaMBZRxWanwt_11local_turns(&mut v25,&mut v42[0x53],v35,0x1095a4918,0x1095a6b78);
    memcpy(v21,a1,0x1420);
    v86 = &mut v26;
    v87 = v32;
    v31._0_16_ = *v36;
    v88 = *(v36[1] as *mut u64);
    v42[0xad] = v42[0xad] + 1;
    __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap7reserveNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(v27,&mut v42[5]);
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v28,v27);
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(v29,v27);
    v33 = v26;
    v43 = *v26;
    *v26 = v43 + 1;
    v22 = v42;
    if 0xffffffffffffffff <= v43 {
      (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x70,8) as *mut [u8; 16];
    if v36 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db354 */ panic!("kuna: unstructured goto to label_1015db354");
    }
    __RNvXs_NtCsjRfj4QlNGuc_5tools17diff_highlightingNtB4_20DiffHighlighterCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v20[8]);
    v10._8_8_ = 0;
    v10._0_8_ = v20._8_8_;
    v20._0_16_ = v10._0_16_ << 0x40;
    v7._8_8_ = v106;
    v7._0_8_ = v105;
    *(v36[4] as *mut u64) = v101;
    *(&mut v36[4][8] as *mut u64) = v102;
    *(v36[5] as *mut u64) = v103;
    *(&mut v36[5][8] as *mut u64) = v104;
    v36[6] = v7._0_16_;
    v36[2] = v98._0_16_;
    *(v36[3] as *mut u64) = v99;
    *(&mut v36[3][8] as *mut u64) = v100;
    v44._8_8_ = 1;
    v44._0_8_ = 1;
    *v36 = v44._0_16_;
    v36[1] = v20._0_16_;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(200,8) as *mut u64;
    if v35 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1015db360 */ panic!("kuna: unstructured goto to label_1015db360");
    }
    v37 = (*dat_1099fcff8)() as *mut i64;
    if *(&mut v37[2] as *mut u8) != 0x1 { // branch-flip
      v7._0_16_ = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
      v39 = SUB168(v7._0_16_,8);
      v40 = SUB168(v7._0_16_,0);
      v37[1] = v39;
      *(&mut v37[2] as *mut u8) = 1;
    }
    else {
      v40 = *v37;
      v39 = v37[1];
    }
    v7._0_16_ = dat_1095a4c48;
    v112 = ((dat_1095a4c38 as u64) >> 8) as [u8; 7];
    v111 = dat_1095a4c38 as u8;
    v114 = ((dat_1095a4c40 as u64) >> 8) as [u8; 7];
    v113 = dat_1095a4c40 as u8;
    *v35 = 1;
    v35[1] = 1;
    v8._8_7_ = v110;
    v8._0_8_ = v109;
    v8[0xf] = v111;
    *((v35 as i64 + 0x79) as *mut u64) = v107;
    *((v35 as i64 + 0x81) as *mut u64) = v108;
    *((v35 as i64 + 0x39) as *mut u64) = v99;
    *((v35 as i64 + 0x41) as *mut u64) = v100;
    *((v35 as i64 + 0x49) as *mut u64) = v101;
    *((v35 as i64 + 0x51) as *mut u64) = v102;
    *((v35 as i64 + 0x59) as *mut u64) = v103;
    *((v35 as i64 + 0x61) as *mut u64) = v104;
    *((v35 as i64 + 0x69) as *mut u64) = v105;
    *((v35 as i64 + 0x71) as *mut u64) = v106;
    *((v35 as i64 + 0x19) as *mut u64) = v20._0_8_;
    *((v35 as i64 + 0x21) as *mut u64) = v20._8_8_;
    *((v35 as i64 + 0x29) as *mut [u8; 16]) = v98._0_16_;
    *v37 = v40 + 1;
    v117 = SUB167(v7._0_16_,9);
    v116 = SUB168(v7._0_16_,1);
    v115 = SUB161(v7._0_16_,0);
    v35[2] = 0;
    *(&mut v35[3] as *mut u8) = 0xff;
    *(&mut v35[0x15] as *mut [u8; 16]) = v7._0_16_;
    *((v35 as i64 + 0x89) as *mut [u8; 16]) = v8._0_16_;
    v9[7] = v113;
    v9._0_7_ = v112;
    v9._8_7_ = v114;
    v9[0xf] = v115;
    *((v35 as i64 + 0x99) as *mut [u8; 16]) = v9._0_16_;
    v35[0x17] = v40;
    v35[0x18] = v39;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x78,8) as *mut [u8; 16];
    if v38 != core::ptr::null_mut__ {
      __RNvXs6_CsjRfj4QlNGuc_5toolsNtB5_15ToolOutputCacheNtNtCs8Mbv00yxnRz_4core7default7Default7default(&mut v20[8]);
      v11._8_8_ = 0;
      v11._0_8_ = v20._8_8_;
      v20._0_16_ = v11._0_16_ << 0x40;
      v6._8_8_ = v102;
      v6._0_8_ = v101;
      v5._8_8_ = v100;
      v5._0_8_ = v99;
      v38[4] = v6._0_16_;
      *(v38[5] as *mut u64) = v103;
      *(&mut v38[5][8] as *mut u64) = v104;
      *(v38[6] as *mut u64) = v105;
      *(&mut v38[6][8] as *mut u64) = v106;
      *(v38[2] as *mut u64) = v98._0_8_;
      *(&mut v38[2][8] as *mut u64) = v98._8_8_;
      v38[3] = v5._0_16_;
      v45._8_8_ = 1;
      v45._0_8_ = 1;
      *(v38[7] as *mut u64) = v107;
      *v38 = v45._0_16_;
      v38[1] = v20._0_16_;
      v30 = v36;
      v131 = v35;
      v132 = v38;
      __RNvMs_NtCs9gzNNEMJy83_12delta_runner12thread_turnsNtB4_11ThreadTurns3new(v20,v21,v33,0x1095a61e0,v32,&mut v30,v31,0,0);
      if v29._8_8_ != -1 {
        v40 = *((v29._8_8_ + 8) as *mut i64);
        *((v29._8_8_ + 8) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v29._8_8_,0x50,8);
        }
      }
      if v42[0x29] != 0 { // branch-flip
        v89 = *((v42[0x28] + v42[0x29] * 8 + -8) as *mut u64);
      }
      else {
        v89 = 0;
      }
      v90 = v28;
      v91 = v129;
      v92._0_16_ = v130._0_16_;
      v29._0_16_ = dat_107d9c440;
      v22 = CONCAT44(v22._4_4_,5) as *mut i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App11push_effect(v42,&mut v22);
      __RINvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB6_9EntityMap6insertNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsECsaMBZRxWanwt_11local_turns(&mut v22,&mut v42[5],v27,v20);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13finish_update(v42);
      v7._0_16_ = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE9subscribeNtNtCs9gzNNEMJy83_12delta_runner12thread_turns11ThreadTurnsNtB1L_16ThreadTurnsEventNCNvMs4_BV_BT_3news_0EBV_(v18,&mut v22);
      a0[0x16] = v25;
      a0[0x17] = v75;
      a0[0x19] = v22 as u64;
      a0[0x1a] = v29._0_8_;
      a0[0x18] = v26 as u64;
      a0[0x1b] = v29._8_8_;
      a0[0x1c] = v89;
      *a0 = 0;
      a0[0x1d] = 0;
      a0[3] = 0;
      *(&mut a0[0xe] as *mut u8) = 0xff;
      *(&mut a0[0x10] as *mut u8) = 0xff;
      *(&mut a0[0x12] as *mut u8) = 0xff;
      *(&mut a0[0x14] as *mut u8) = 0xff;
      a0[0x20] = SUB168(v7._0_16_,0);
      a0[0x21] = SUB168(v7._0_16_,8);
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
// label_1015db330:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1578);
// label_1015db33c:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x290);
// label_1015db348:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1015db354:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x70);
// label_1015db360:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,200);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x78);
  (*(SoftwareBreakpoint(1,0x1015db37c) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015db398; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns40reconcile_attached_subagent_registration
// Demangled: <local_turns::LocalTurns>::reconcile_attached_subagent_registration
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns40reconcile_attached_subagent_registration(mut a0: *mut i64, mut a1: *mut u64) // return-dupe x8
{
  let mut v1: *mut i64; // stack - 0x1c0 | x20
  let mut v2: *mut i64; // stack - 0x1d0 | x8
  let mut v3: u8; // stack - 0x368 | w8
  let mut v4: [*mut i64; 2]; // stack - 0x98 | x8
  let mut v5: [*mut i64; 6]; // stack - 0x88 | x8
  let mut v6: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x210
  let mut v7: *mut i64; // stack - 0x1c0 | x1 | x20 | x8
  let mut v8: [*mut i64; 35]; // stack - 0x1b0 | x0 | x8
  let mut v9: u8; // stack - 0x51
  let mut v10: i64; // x9
  let mut v11: u64; // x19 | x20
  let mut v12: i64; // tmp_ldxn | x20 | x22 | x8 | x9
  let mut v13: u64; // x20
  let mut v14: *mut i64; // x21
  let mut v15: *mut u64; // x21 | x23 | x24
  let mut v16: [u8; 16]; // x1:x0
  let mut v17: [u8; 7]; // stack - 0x367
  let mut v18: [u8; 16]; // q0 | stack - 0x1f0 | stack - 0x210
  let mut v19: [u8; 16]; // q1 | stack - 0x1e0 | stack - 0x200
  let mut v20: [u8; 16]; // q1 | stack - 0x1e0 | stack - 0x200
  let mut v21: *mut i64; // stack - 0x1c8 | x0 | x1 | x8
  let mut v22: u64; // stack - 0x1b8 | x2
  
  v14 = &mut a0[0x18];
  v12 = *v14;
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v2,v12 + 0x10);
  if v2 != 0xffffffffffffffff as *mut i64 {
    if v2 == 0x3 as *mut i64 {
      (**((v21 as i64 + 0x20) as *mut *mut *const ()))(v8[0],v7,v22);
    }
    if *a0 != 0 {
      __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[1]);
      v12 = a0[1];
      if v12 != 0 {
        v15 = a0[2] as *mut u64;
        if *v15 as *mut *const () != core::ptr::null_mut__ {
          (*(*v15 as *mut *const ()))(v12);
        }
        if v15[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v15[1],v15[2]);
        }
      }
    }
    *a0 = 0;
    v10 = a0[0x18];
    v11 = *a1;
    v12 = *((v10 + 0x1548) as *mut i64);
    v13 = *((v10 + 0x1550) as *mut u64);
    *((v10 + 0x1548) as *mut u64) = 0;
    if v12 != 1 {
      return;
    }
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v2,v10 + 0x10);
    __RNvNtCsaMBZRxWanwt_11local_turns9subagents25release_root_registration(&mut v2,v13,v11);
    return;
  }
  if *((v12 + 0x10) as *mut i64) != 0 {
    return;
  }
  __RNvMsg_NtCsd3o7nXBhynO_6thread9subagentsNtB7_6Thread21attached_subagent_ids(&mut v2,v12 + 0x10);
  v1 = v7;
  if v2 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,(v2 as i64) << 3,8);
  }
  if v1 != core::ptr::null_mut__ {
    v11 = *a1;
    __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25selected_model_resolution(&mut v3,*v14 + 0x10,v11);
    if CONCAT71(v17,v3) != 2 {
      memcpy(&mut v2,&mut v3,0x178);
      v6._0_16_ = v18._0_16_;
      v20._0_16_ = v19._0_16_;
      v12 = *v4[0];
      *v4[0] = v12 + -1;
      LORelease();
      if v12 != 1 { // branch-flip
        v12 = *v5[0];
        *v5[0] = v12 + -1;
        LORelease();
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v4);
        v12 = *v5[0];
        *v5[0] = v12 + -1;
        LORelease();
      }
      if v12 != 1 { // branch-flip
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(&mut v2);
        v12 = *a0;
      }
      else {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v5);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(&mut v2);
        v12 = *a0;
      }
      if v12 != 0 {
        __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[1]);
        v12 = a0[1];
        if v12 != 0 {
          v15 = a0[2] as *mut u64;
          if *v15 as *mut *const () != core::ptr::null_mut__ {
            (*(*v15 as *mut *const ()))(v12);
          }
          if v15[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v15[1],v15[2]);
          }
        }
      }
      *a0 = 0;
      __RNvNtCsaMBZRxWanwt_11local_turns9subagents18register_root_turn(&mut v2,v14,v6,v11);
      if (v7 != core::ptr::null_mut__ && (v12 = *v7, *v7 = v12 + -1, v12 + -1 == 0)) {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1r_6client7ReplicaNtB1p_8WorktreeENtNtB7_6string6StringQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBN_6result6ResultIBv_NtB1p_13WorktreeMountENtB1p_10MountErrorEEEL_E9drop_slowCsjRfj4QlNGuc_5tools(&mut v7);
      }
      if (v8[0] != core::ptr::null_mut__ && (v12 = *v8[0], *v8[0] = v12 + -1, v12 + -1 == 0)) {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1r_6client7ReplicaNtB1p_8WorktreeENtNtB7_6string6StringQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBN_6result6ResultIBv_NtB1p_13WorktreeMountENtB1p_10MountErrorEEEL_E9drop_slowCsjRfj4QlNGuc_5tools(v8);
      }
      v12 = *v2;
      *v2 = v12 + -1;
      if v12 + -1 == 0 {
        __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDG_INtNtNtCs8Mbv00yxnRz_4core3ops8function2FnTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelINtNtB1r_6client7ReplicaNtB1p_8WorktreeENtNtB7_6string6StringQL0_NtNtNtCsknDSj2gI8Pz_4gpui3app13async_context8AsyncAppEEp6OutputINtNtCshe69um9x0vu_9scheduler8executor4TaskINtNtBN_6result6ResultIBv_NtB1p_13WorktreeMountENtB1p_10MountErrorEEEL_E9drop_slowCsjRfj4QlNGuc_5tools(&mut v2);
      }
      v9 = 1;
      v21 = &mut a0[0x19];
      v3 = 0xff;
      v2 = &mut v9 as *mut i64;
      v7 = &mut v3 as *mut i64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v11,v21,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,&mut v2,0x1095a5560);
      if v3 != 0xff {
        return;
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    if *a0 != 0 {
      return;
    }
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v2,a0[0x18] + 0x14c8);
    v16 = __RINvMs0_NtNtCsknDSj2gI8Pz_4gpui3app7contextINtB6_7ContextNtCsaMBZRxWanwt_11local_turns10LocalTurnsE7observeNtNtCs5yj3heXl1W2_12delta_common14model_registry21LanguageModelRegistryNCNvMs4_BV_BT_40reconcile_attached_subagent_registrations_0EBV_(a1,&mut v2);
    if *a0 != 0 {
      __RNvXs1_NtCsknDSj2gI8Pz_4gpui12subscriptionNtB5_12SubscriptionNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut a0[1]);
      v12 = a0[1];
      if v12 != 0 {
        v15 = a0[2] as *mut u64;
        if *v15 as *mut *const () != core::ptr::null_mut__ {
          (*(*v15 as *mut *const ()))(v12);
        }
        if v15[1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v15[1],v15[2]);
        }
      }
    }
    *a0 = 1;
    a0[1] = SUB168(v16,0);
    a0[2] = SUB168(v16,8);
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
    if v21 == 0xffffffffffffffff as *mut i64 {
      return;
    }
    v12 = *((v21 as i64 + 8) as *mut i64);
    *((v21 as i64 + 8) as *mut i64) = v12 + -1;
    LORelease();
    if v12 != 1 {
      return;
    }
    DataMemoryBarrier(2,1);
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,0x50,8);
    return;
  }
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015db74c; symbol: __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns8shutdown
// Demangled: <local_turns::LocalTurns>::shutdown
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns8shutdown(mut a0: i64, mut a1: *mut u64)
{
  let mut v1: u8; // stack - 0x3a
  let mut v2: u8; // stack - 0x39 | w8
  let mut v3: *mut u8; // stack - 0x38 | x9
  let mut v4: i64; // stack - 0x30 | x8
  let mut v5: *mut u8; // stack - 0x28 | x8
  
  v1 = 1;
  v4 = a0 + 200;
  v2 = 0;
  v3 = &mut v1;
  v5 = &mut v2;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(*a1,a0 + 200,_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,&mut v3,0x1095a5600);
  if v2 & 1 != 0 {
    __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns15finish_shutdown(a0,a1);
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015db7d8; symbol: __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns13system_prompt
// Demangled: <local_turns::LocalTurns>::system_prompt
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns13system_prompt(mut a0: u64, mut a1: i64, mut a2: *mut (), mut a3: i64, mut a4: *mut i64)
{
  let mut v1: u32; // stack - 0xaf90 | w24
  let mut v2: u32; // stack - 0xaf8c | w25
  let mut v3: [u64; 316]; // stack - 0xda50
  let mut v4: u64; // d1 | stack - 0xc630
  let mut v5: [u8; 24]; // stack - 0xc5e8
  let mut v6: [u8; 168]; // stack - 0xb0b8
  let mut v7: u32; // stack - 0xaf90 | w24
  let mut v8: [u8; 5152]; // stack - 0xc520
  let mut v9: [u8; 5416]; // stack - 0x1598
  let mut v10: [u8; 16]; // q0 | stack - 0xaff8
  let mut v11: i64; // tmp_ldxn | x22 | x8
  let mut v12: i64; // stack - 0xc5c8 | tmp_ldxn | x23 | x27 | x8
  let mut v13: i64; // tmp_ldxn | x8
  let mut v14: u8; // w0
  let mut v15: *mut (); // x0 | x23
  let mut v16: *mut u64; // x0 | x27
  let mut v17: *mut i64; // x9
  let mut v18: i64; // stack - 0xaf88 | x26
  let mut v19: bool; // w27
  let mut v20: i64; // d8
  let mut v21: u64; // stack - 0xd070
  let mut v22: u64; // q1 | stack - 0xc628
  let mut v23: u64; // d0 | stack - 0xc620
  let mut v24: u64; // q0 | stack - 0xc618
  let mut v25: [u8; 16]; // q0 | stack - 0xc610
  let mut v26: u64; // d2 | stack - 0xc600
  let mut v27: u64; // q2 | stack - 0xc5f8
  let mut v28: u64; // stack - 0xc5f0 | x8
  let mut v29: i64; // stack - 0xc5d0 | x8
  let mut v30: i64; // stack - 0xc5c8 | x23
  let mut v31: u64; // d1 | stack - 0xb100 | stack - 0xc630
  let mut v32: u64; // q1 | stack - 0xb0f8 | stack - 0xc628
  let mut v33: u64; // d0 | stack - 0xb0f0 | stack - 0xc620
  let mut v34: u64; // q0 | stack - 0xb0e8 | stack - 0xc618
  let mut v35: [u8; 16]; // q0 | stack - 0xb0e0 | stack - 0xc610
  let mut v36: u64; // d2 | stack - 0xb0d0 | stack - 0xc600
  let mut v37: u64; // q2 | stack - 0xb0c8 | stack - 0xc5f8
  let mut v38: u64; // stack - 0xb0c0 | stack - 0xc5f0 | x8
  let mut v39: [u8; 16]; // d0 | q0 | stack - 0xb010
  let mut v40: [u8; 16]; // q2 | stack - 0xafe8
  let mut v41: [u8; 16]; // q1 | stack - 0xafd8
  let mut v42: u64; // d0 | stack - 0xafc8
  let mut v43: u64; // q0 | stack - 0xafc0
  let mut v44: u64; // d0 | stack - 0xafb8
  let mut v45: u64; // q0 | stack - 0xafb0
  let mut v46: u64; // d2 | stack - 0xafa8
  let mut v47: u64; // q2 | stack - 0xafa0
  let mut v48: u64; // stack - 0xaf98 | x9
  let mut v49: u32; // stack - 0xaf8c | w25
  let mut v50: i64; // stack - 0xaf88 | x26
  let mut v51: [u8; 16]; // q0 | stack - 0xaf80 | stack - 0xb010
  let mut v52: [u8; 16]; // q0 | stack - 0x1600 | stack - 0xaff8
  let mut v53: [u8; 16]; // q2 | stack - 0x15f0 | stack - 0xafe8
  let mut v54: [u8; 16]; // q1 | stack - 0x15e0 | stack - 0xafd8
  let mut v55: u64; // d0 | stack - 0x15d0 | stack - 0xafc8
  let mut v56: u64; // q0 | stack - 0x15c8 | stack - 0xafc0
  let mut v57: u64; // d0 | stack - 0x15c0 | stack - 0xafb8
  let mut v58: u64; // q0 | stack - 0x15b8 | stack - 0xafb0
  let mut v59: u64; // d2 | stack - 0x15b0 | stack - 0xafa8
  let mut v60: u64; // q2 | stack - 0x15a8 | stack - 0xafa0
  let mut v61: u64; // stack - 0x15a0 | stack - 0xaf98 | x9
  
  v21 = 0;
  v3[0] = 0;
  v14 = __RNvMNtCsjRfj4QlNGuc_5tools11apply_patchNtB2_14ApplyPatchTool10is_offered(a2,a3);
  if a3 != 0 {
    a3 *= 0x78;
    v17 = (a2 as i64 + 0x10) as *mut i64;
    loop {
      if (*v17 == 0x10 && (*(v17[-1] as *mut i64) == 0x6d5f686372616573 && (v17[-1] as *mut i64)[1] == 0x736c6f6f745f7063)) {
        v19 = 1;
        /* kuna: unstructured goto to label_1015db8a4 */ panic!("kuna: unstructured goto to label_1015db8a4");
      }
      v17 = &mut v17[0xf];
      a3 -= 0x78;
      if !(a3 != 0) {
        break;
      }
    }
  }
  v19 = 0;
// label_1015db8a4:
  v1 = *((a1 + 0x1460) as *mut u32);
  v2 = *((a1 + 0x1464) as *mut u32);
  v39._0_16_ = *((a1 + 0x1470) as *mut [u8; 16]);
  v18 = *((a1 + 0x1468) as *mut i64);
  if (v18 == -1 || (v11 = *((v18 + 8) as *mut i64), *((v18 + 8) as *mut i64) = v11 + 1, 0 <= v11)) {
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v3,a1 + 0x10);
    v11 = *a4;
    (**((*((a1 + 0x14a8) as *mut i64) + 0x48) as *mut *mut *const ()))(&mut v4,*((a1 + 0x14a0) as *mut i64) + (*((*((a1 + 0x14a8) as *mut i64) + 0x10) as *mut i64) - 1 & 0xfffffffffffffff0) + 0x10,a1 + 0x10,v11);
    __RNvMs2_CsaMBZRxWanwt_11local_turnsNtB5_14LocalTurnsHost25system_prompt_preparation(v5,a1 + 0x10,v11);
    if (!v19 && (v12 = v30, v30 = 0, v12 != 0)) {
      v16 = (v29 + 8) as *mut u64;
      loop {
        if v16[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v16,v16[-1],1);
        }
        v16 = &mut v16[3];
        v12 -= 1;
        if !(v12 != 0) {
          break;
        }
      }
    }
    if (v18 == -1 || (v12 = *((v18 + 8) as *mut i64), *((v18 + 8) as *mut i64) = v12 + 1, 0 <= v12)) {
      v51._0_16_ = v39._0_16_;
      v7 = v1;
      v49 = v2;
      v50 = v18;
      __RNvMCsaMBZRxWanwt_11local_turnsNtB2_23SystemPromptPreparation7resolve(v6,v5,&mut v7,v11);
      memcpy(v8,v3,0x1420);
      v33 = v23;
      v34 = v24;
      v35._0_16_ = v25._0_16_;
      v36 = v26;
      v37 = v27;
      v38 = v28;
      v31 = v4;
      v32 = v22;
      v20 = a4[1];
      v12 = a4[2];
      if (v12 == -1 || (v13 = *((v12 + 8) as *mut i64), *((v12 + 8) as *mut i64) = v13 + 1, 0 <= v13)) {
        memcpy(v9,v8,0x1510);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v10,v11,0x1095a6c58);
        v55 = v42;
        v56 = v43;
        v57 = v44;
        v58 = v45;
        v59 = v46;
        v60 = v47;
        v52._0_16_ = v10._0_16_;
        v53._0_16_ = v40._0_16_;
        v61 = v48;
        v54._0_16_ = v41._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v15 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xaf60,0x10) as *mut ();
        if v15 != core::ptr::null_mut__ { // branch-flip
          memcpy(v15,&mut v7,0xaf08);
          *((v15 as i64 + 0xaf08) as *mut u32) = v1;
          *((v15 as i64 + 0xaf0c) as *mut u32) = v2;
          *((v15 as i64 + 0xaf10) as *mut i64) = v18;
          *((v15 as i64 + 0xaf18) as *mut u64) = v39._0_8_;
          *((v15 as i64 + 0xaf20) as *mut u64) = v39._8_8_;
          *((v15 as i64 + 0xaf28) as *mut u8) = v14;
          *((v15 as i64 + 0xaf30) as *mut i64) = v20;
          *((v15 as i64 + 0xaf38) as *mut i64) = v12;
          *((v15 as i64 + 0xaf40) as *mut [u8; 16]) = *(&mut a4[3] as *mut [u8; 16]);
          *((v15 as i64 + 0xaf50) as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v16 != core::ptr::null_mut__ {
            *v16 = v15 as u64;
            v16[1] = 0x1095a49b8;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputNtNtCs9gzNNEMJy83_12delta_runner13system_prompt12SystemPromptEL_EEECsaMBZRxWanwt_11local_turns(a0,v11 + 0x298,v16,0x1095a49d8,0x1095a6c58);
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0xaf60);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
      }
    }
  }
  (*(SoftwareBreakpoint(1,0x1015dbb6c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dbb6c; symbol: __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns17projected_request
// Demangled: <local_turns::LocalTurns>::projected_request
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns17projected_request(mut a0: *mut u64, mut a1: i64, mut a2: *mut i64)
{
  let mut v1: i64; // stack - 0x70 | x23
  let mut v2: u8; // stack - 0x1818 | w25
  let mut v3: i64; // stack - 0x19a0
  let mut v4: i64; // stack - 0x1820 | w10 | w8 | x24 | x8
  let mut v5: [u8; 319]; // stack - 0x1997
  let mut v6: i64; // stack - 0x1818 | w25 | x11 | x9
  let mut v7: i32; // stack - 0x1820 | stack - 0x98 | w8
  let mut v8: u8; // stack - 0x71
  let mut v9: i64; // stack - 0x70 | x23
  let mut v10: [u8; 1216]; // stack - 0x1520
  let mut v11: [u8; 384]; // stack - 0x16a0
  let mut v12: [u8; 16]; // q0 | stack - 0x100
  let mut v13: i64; // stack - 0x1858 | x8
  let mut v14: i64; // tmp_ldxn | x25 | x8
  let mut v15: i64; // tmp_ldxn | x8
  let mut v16: *mut (); // x0 | x22
  let mut v17: *mut u64; // x0
  let mut v18: i64; // x20
  let mut v19: i64; // d8 | q0
  let mut v20: u8; // stack - 0x1818 | stack - 0x1998 | w25
  let mut v21: u64; // stack - 0x1850
  let mut v22: i64; // stack - 0x1840 | x1
  let mut v23: u64; // stack - 0x1838
  let mut v24: *mut i64; // stack - 0x1810 | x8
  let mut v25: u64; // stack - 0x1060
  let mut v26: [u8; 16]; // q2 | stack - 0xf0
  let mut v27: [u8; 16]; // q1 | stack - 0xe0
  let mut v28: u64; // d0 | stack - 0xd0
  let mut v29: u64; // q0 | stack - 0xc8
  let mut v30: u64; // d0 | stack - 0xc0
  let mut v31: u64; // q0 | stack - 0xb8
  let mut v32: u64; // d2 | stack - 0xb0
  let mut v33: u64; // q2 | stack - 0xa8
  let mut v34: u64; // stack - 0xa0 | x8
  let mut v35: u32; // stack - 0x181c | stack - 0x94 | w10
  let mut v36: i64; // stack - 0x90 | x0
  let mut v37: u64; // stack - 0x68 | x24
  
  v25 = 0;
  v3 = 0;
  v18 = *a2;
  __RNvMs4_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns26request_projection_options(&mut v4,a1,v18);
  v1 = v4 as i64;
  if v4 == 0x2 as *mut u8 {
    *(&mut a0[1] as *mut u8) = 0;
    *a0 = 0xfffffffffffffffe;
    return;
  }
  v2 = v6 as u8;
  memcpy(v5,(&mut v6 as i64 + 1) as *mut (),0x177);
  v3 = v1;
  v20 = v2;
  __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v4,a1 + 0x1460);
  if v4 as i32 == 0 {
    __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v4);
    v4 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v4) as *mut u8;
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
    *(&mut a0[1] as *mut u8) = 1;
    *a0 = 0xfffffffffffffffe;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCseVDtDuS7p7U_14language_model13LanguageModelECsaMBZRxWanwt_11local_turns(&mut v3);
    if (v22 != -1 && (v22 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23,v22,1);
    }
    __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtCsdNV5Aq88hmr_5agent14ToolDefinitionENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsaMBZRxWanwt_11local_turns(&mut v13);
    if v13 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v13 * 0x78,8);
    return;
  }
  v7 = v4 as i32;
  v35 = v4._4_4_;
  v36 = v6 as i64;
  v8 = 1;
  v9 = 0;
  v4 = &mut v8;
  v24 = &mut v9;
  v6 = &mut v7;
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v18,&mut v7,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v4,0x1095a4d68);
  v1 = v9;
  if v9 != 0 {
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v7);
    if v36 != -1 {
      v14 = *((v36 + 8) as *mut i64);
      *((v36 + 8) as *mut i64) = v14 + -1;
      LORelease();
      if v14 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v36,0x50,8);
      }
    }
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,a1 + 0x10);
    memcpy(v11,&mut v3,0x180);
    v19 = a2[1];
    v14 = a2[2];
    if (v14 != -1 && (v15 = *((v14 + 8) as *mut i64), *((v14 + 8) as *mut i64) = v15 + 1, v15 < 0)) {
      (*(SoftwareBreakpoint(1,0x1015dbe84) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v12,v18,0x1095a6c70);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x4400,8) as *mut ();
    if v16 != core::ptr::null_mut__ { // branch-flip
      memcpy(v16,v11,0x15a0);
      *((v16 as i64 + 0x15b0) as *mut i64) = v19;
      v19 = a2[4];
      *((v16 as i64 + 0x15c0) as *mut i64) = a2[3];
      *((v16 as i64 + 0x15c8) as *mut i64) = v19;
      *((v16 as i64 + 0x1600) as *mut u64) = v28;
      *((v16 as i64 + 0x1608) as *mut u64) = v29;
      *((v16 as i64 + 0x1610) as *mut u64) = v30;
      *((v16 as i64 + 0x1618) as *mut u64) = v31;
      *((v16 as i64 + 0x1620) as *mut u64) = v32;
      *((v16 as i64 + 0x1628) as *mut u64) = v33;
      *((v16 as i64 + 0x15d0) as *mut [u8; 16]) = v12._0_16_;
      *((v16 as i64 + 0x15e0) as *mut [u8; 16]) = v26._0_16_;
      *((v16 as i64 + 0x15a0) as *mut i64) = v1;
      *((v16 as i64 + 0x15a8) as *mut u64) = v37;
      *((v16 as i64 + 0x15b8) as *mut i64) = v14;
      *((v16 as i64 + 0x1630) as *mut u64) = v34;
      *((v16 as i64 + 0x15f0) as *mut [u8; 16]) = v27._0_16_;
      *((v16 as i64 + 0x43f8) as *mut u8) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v17 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
      if v17 != core::ptr::null_mut__ {
        *v17 = v16 as u64;
        v17[1] = 0x1095a49f8;
        __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtCsaMBZRxWanwt_11local_turns16ProjectedRequestNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEEB3a_(a0,v18 + 0x298,v17,0x1095a4a18,0x1095a6c70);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x4400);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
  (*(SoftwareBreakpoint(1,0x1015dbe84) as *mut *const ()))();
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dbe84; symbol: __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns24require_delta_compaction
// Demangled: <local_turns::LocalTurns>::require_delta_compaction
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns24require_delta_compaction(mut a0: i64, mut a1: u64) -> u32
{
  let mut v1: u32; // w19 | w9
  let mut v2: u64; // stack - 0x60 | w8 | w9 | x8
  let mut v3: u8; // stack - 0x62
  let mut v4: i32; // stack - 0x60 | stack - 0x88 | w8
  let mut v5: u8; // stack - 0x61 | w8
  let mut v6: i64; // tmp_ldxn | x8
  let mut v7: u32; // w0
  let mut v8: u32; // stack - 0x5c | stack - 0x84 | w9
  let mut v9: i64; // stack - 0x80 | x0
  let mut v10: *mut i32; // stack - 0x58 | x10 | x9
  let mut v11: *mut u8; // stack - 0x50 | x8
  
  v7 = __RNvMs0_NtCs9gzNNEMJy83_12delta_runner7harnessNtB5_15HarnessRegistry12capabilities(a0 + 0x10);
  v1 = 0;
  if v7 & 0xff != 2 {
    v1 = v7 >> 0x10 & 1;
  }
  if v1 == 0 {
    __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(&mut v2,a0 + 0x1460);
    if v2 as i32 == 0 {
      __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(&mut v2);
      v2 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,&mut v2) as *mut u8;
      __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v2);
      return 0;
    }
    v4 = v2 as i32;
    v8 = v2._4_4_;
    v9 = v10 as i64;
    v3 = 1;
    v5 = 0;
    v2 = &mut v3;
    v10 = &mut v4;
    v11 = &mut v5;
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a1,&mut v4,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v2,0x1095a5088);
    if v5 & 1 == 0 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
    if v9 != -1 {
      v6 = *((v9 + 8) as *mut i64);
      *((v9 + 8) as *mut i64) = v6 + -1;
      LORelease();
      if v6 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,0x50,8);
      }
    }
  }
  return v1;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dbfd4; symbol: __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns28show_manual_compaction_error
// Demangled: <local_turns::LocalTurns>::show_manual_compaction_error
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs7_CsaMBZRxWanwt_11local_turnsNtB5_10LocalTurns28show_manual_compaction_error(mut a0: i64, mut a1: u64, mut a2: u64, mut a3: u64)
{
  let mut v1: [u8; 16]; // stack - 0x30f
  let mut v2: [u8; 8]; // d0 | q0 | stack - 0x1b0 | stack - 0x310 | w8
  let mut v3: [u8; 16]; // q0 | stack - 0x1b0 | stack - 0x310 | w8 | w9 | x0 | x10 | x19 | x8 | x9
  let mut v4: i32; // stack - 0x1b0 | stack - 0x1d0 | w8
  let mut v5: i64; // stack - 0x100 | x8
  let mut v6: [u8; 304]; // stack - 0x300
  let mut v7: [u8; 16]; // d0 | stack - 0x80
  let mut v8: i64; // tmp_ldxn | x8
  let mut v9: *mut u64; // x0 | x21
  let mut v10: *mut u64; // x8
  let mut v11: i64; // tmp_ldxn | x22 | x8
  let mut v12: u64; // d8 | stack - 0x1b0 | x0 | x19
  let mut v13: u64; // q0 | stack - 0x308
  let mut v14: u32; // stack - 0x1ac | stack - 0x1cc | w9
  let mut v15: i64; // stack - 0x1a8 | stack - 0x1c8 | x0 | x10
  let mut v16: u64; // d0 | stack - 0x1a0 | stack - 0x1c0 | x8
  let mut v17: u64; // q0 | stack - 0x198 | stack - 0x1b8
  let mut v18: u64; // d0 | stack - 0x1a0
  let mut v19: u64; // q0 | stack - 0x198
  let mut v20: i64; // stack - 0xf8 | x8
  let mut v21: i64; // stack - 0xf0 | x22 | x8
  let mut v22: *mut i32; // q0 | stack - 0x78
  let mut v23: *mut u8; // sp | stack - 0x70 | x8 | x9
  
  v12 = *((a0 + 0x1460) as *mut u64);
  v3._0_16_ = *((a0 + 0x1470) as *mut [u8; 16]);
  v11 = *((a0 + 0x1468) as *mut i64);
  if (v11 == -1 || (v8 = *((v11 + 8) as *mut i64), *((v11 + 8) as *mut i64) = v8 + 1, 0 <= v8)) {
    v2._0_16_ = v3._0_16_;
    __RNvMCs5yj3heXl1W2_12delta_commonNtB2_11ErrorReport24with_diagnostic_metadata(v3,a1,_manual_compactionWorktree_Merge_StartedLanguageModelProviderNameReady_polled_after_completionWorktree_Merge_StalledTimelineIdHistoryVersionFileIdworktree_idHistoryIdWorktreeId_,0x11,a2);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v4,_RetrySummarize_the_conversation_into_standalone_context_for_continuing_the_work_in_a_fresh_session__Preserve_the_user_s_goals_and_requirements__decisions_and_their_rationale__constraints_and_preferences__current_progress__unresolved_tasks__and_the_specific_names__files__branches__commands__identifiers__the_continuation_will_need__Output_only_the_summary_The_model_returned_an_empty_summary__Your_conversation_is_unchanged_empty_summaryThe_conversation_changed_while_it_was_being_compacted__Try_again_source_changedDelta_couldn_t_save_the_compacted_context__Your_conversation_is_unchanged_placementwriteerror_classsource_validationapplymanual_compaction_apply_stagerate_limitauthenticationpermissionrequest_item_too_largetransportoverloadedmissing_api_keyotherdecodeprovider_error_categoryhttp_statusopen_ai_compaction_stateDelta_couldn_t_place_the_soft_compaction_event__Your_conversation_is_unchanged_soft_compactionDelta_couldn_t_measure_the_soft_compaction__Your_conversation_is_unchanged_token_estimate_,5);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x30,8) as *mut u64;
    if v9 != core::ptr::null_mut__ { // branch-flip
      *v9 = 1;
      v9[1] = 1;
      v9[2] = v12;
      v9[3] = v11;
      v9[4] = v2._0_8_;
      v9[5] = v13;
      v7 = CONCAT44(v14,v4) as *mut u8;
      v22 = v15 as *mut i32;
      v23 = v16 as *mut u8;
      if v21 == v5 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCs5yj3heXl1W2_12delta_common10SuggestionE8grow_oneBO_(&mut v5);
      }
      v10 = (v20 + v21 * 0x28) as *mut u64;
      *v10 = v7 as u64;
      v10[1] = v22 as u64;
      v10[2] = v23 as u64;
      v10[3] = v9 as u64;
      v10[4] = 0x1095aba00;
      v21 += 1;
      memcpy(v6,v3,0x130);
      __RNvMsp_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_13AnyWeakEntity7upgrade(v3,a0 + 0x1460);
      if v3._0_4_ == 0 {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v3);
        v12 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsaMBZRxWanwt_11local_turns(_entity_released__internal_error__entered_unreachable_code_,0xf,v3);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(v6);
        v3._0_8_ = v12;
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v3);
        return;
      }
      v16 = v18;
      v17 = v19;
      v4 = v3._0_4_;
      v14 = v3._4_4_;
      v15 = v3._8_8_;
      memcpy(v3,v6,0x130);
      v1[0xf] = 0;
      v1._0_15_ = v2._1_15_;
      v2._0_16_ = v1._0_16_ << 8;
      v7 = CONCAT88(&mut v4,v3);
      v23 = v2;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut v4,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v7,0x1095a50b0);
      if v2[0] & 1 != 0 {
        if v3._0_8_ != 2 || v3._8_8_ != 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs5yj3heXl1W2_12delta_common11ErrorReportECsaMBZRxWanwt_11local_turns(v3);
        }
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v4);
        if v15 == -1 {
          return;
        }
        v11 = *((v15 + 8) as *mut i64);
        *((v15 + 8) as *mut i64) = v11 + -1;
        LORelease();
        if v11 != 1 {
          return;
        }
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,0x50,8);
        return;
      }
    }
    else {
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x30);
    }
    __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
  }
  (*(SoftwareBreakpoint(1,0x1015dc24c) as *mut *const ()))(); // jump-as-call
  return;
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dc24c; symbol: __RNvMs8_CsaMBZRxWanwt_11local_turnsNtB5_18TurnsHostLifecycle22has_pending_local_turn
// Demangled: <local_turns::TurnsHostLifecycle>::has_pending_local_turn
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_CsaMBZRxWanwt_11local_turnsNtB5_18TurnsHostLifecycle22has_pending_local_turn(mut a0: *mut u64) -> bool
{
  if *a0 <= 0x7ffffffffffffffe {
    return *(&mut a0[1] as *mut u8) != 0xff;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1095a6d30); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dc280; symbol: __RNvMs8_CsaMBZRxWanwt_11local_turnsNtB5_18TurnsHostLifecycle36clear_pending_local_turn_on_shutdown
// Demangled: <local_turns::TurnsHostLifecycle>::clear_pending_local_turn_on_shutdown
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_CsaMBZRxWanwt_11local_turnsNtB5_18TurnsHostLifecycle36clear_pending_local_turn_on_shutdown(mut a0: *mut i64)
{
  if *a0 == 0 {
    *(&mut a0[1] as *mut u8) = 0xff;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1095a6d90); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

// GENERATED KUNA RUST PSEUDOCODE; NOT ORIGINAL OR COMPILABLE RUST.
// Address: 0x1015dc2a8; symbol: __RNvMs9_CsaMBZRxWanwt_11local_turnsNtB5_21LocalExecutionRuntime6attach
// Demangled: <local_turns::LocalExecutionRuntime>::attach
#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_CsaMBZRxWanwt_11local_turnsNtB5_21LocalExecutionRuntime6attach(mut a0: *mut u64, mut a1: *mut u64, mut a2: *mut u64, mut a3: i64)
{
  let mut v1: [u8; 16]; // q0 | x1:x0
  let mut v2: [u8; 16]; // q1 | stack - 0x58
  let mut v3: *mut *mut u64; // stack - 0x60 | stack - 0x70 | x22 | x8
  let mut v4: *mut u64; // stack - 0x68 | stack - 0x78 | x20 | x8
  let mut v5: u8; // stack - 0x41 | w8
  let mut v6: *mut u64; // x0
  let mut v7: u64; // q0
  let mut v8: u64; // d1
  let mut v9: u64; // q1
  let mut v10: *mut u64; // stack - 0x68 | stack - 0x78 | x1 | x20 | x21 | x8 | x9
  let mut v11: *mut *mut u64; // stack - 0x60 | stack - 0x70 | x22 | x8
  let mut v12: u64; // stack - 0x58
  
  v1._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a3 + 0x28,*(a1 as *mut u32),*((a1 as i64 + 4) as *mut u32));
  if (SUB168(v1._0_16_,0) != 0 && ((**((SUB168(v1._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v3), v10 == 0x6ae3a5e41560c913 as *mut u64 && v3 == 0xa885b255ac387696 as *mut *mut u64)) {
    __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v3,SUB168(v1._0_16_,0) + 200);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v6 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xa8,8) as *mut u64;
    if v6 != core::ptr::null_mut__ {
      *v6 = 1;
      v6[1] = 1;
      v6[2] = 0;
      *(&mut v6[3] as *mut u8) = 0xff;
      *(&mut v6[0x14] as *mut u8) = 0;
      v7 = a1[1];
      v8 = a1[2];
      v9 = a1[3];
      *a0 = *a1;
      a0[1] = v7;
      a0[2] = v8;
      a0[3] = v9;
      v1._8_8_ = v10 as u64;
      v1._0_8_ = v3 as u64;
      v2._8_8_ = v12;
      v2._0_8_ = v11 as u64;
      *(&mut a0[4] as *mut [u8; 16]) = v1._0_16_;
      *(&mut a0[6] as *mut [u8; 16]) = v2._0_16_;
      a0[8] = v6 as u64;
      v5 = 0;
      v4 = a0;
      v3 = &mut v4;
      v10 = a2;
      v11 = &mut v5 as *mut *mut u64;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a2,_thread_view::ThreadViewlocal_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a50d8);
      if v5 & 1 != 0 {
        __RNvNtCs9gzNNEMJy83_12delta_runner12thread_turns20serve_agent_messages(&mut a0[4],a3);
        v5 = 1;
        v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
        v3 = &mut v5 as *mut *mut u64;
        v10 = &mut a0[4];
        v11 = &mut v4;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,&mut a0[4],_delta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x27,&mut v3,0x1095a5628);
        if v4 as u64 & 1 != 0 {
          v5 = 1;
          v4 = (v4 as u64 & 0xffffffffffffff00) as *mut u64;
          v3 = &mut v5 as *mut *mut u64;
          v11 = &mut v4;
          v10 = a0;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(a3,a0,_local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,&mut v3,0x1095a5538);
          if v4 as u64 & 1 != 0 {
            return;
          }
        }
      }
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x1095a4d28);
    }
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0xa8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readusednamespanseedtypemodesizeetagcodeuserplaninitgpustagskindargswaitstubjson_gitHEADETagNoneSome_,4,_local_turns::LocalTurnsdelta_common::model_registry::LanguageModelRegistrydelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCacheacp_client::agent_connections::AgentConnections_,0x17,s_1095a48e0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}

