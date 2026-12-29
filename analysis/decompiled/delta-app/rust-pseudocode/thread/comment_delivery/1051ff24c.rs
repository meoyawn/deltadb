// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::comment_delivery::CommentRouting>::is_pending
// Address: 0x1051ff24c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsd3o7nXBhynO_6thread16comment_deliveryNtB2_14CommentRouting10is_pending(mut a0: *mut (), mut a1: u64, mut a2: *mut ()) -> bool // return-dupe
{
  let mut v1: *mut i64; // tmp
  let mut v2: u64; // x11 | x9
  let mut v3: u32; // w9
  let mut v4: *mut i64; // tmp
  let mut v5: u32; // s0 | w11
  let mut v6: i64; // stack - 0x1f0 | x8
  let mut v7: [u8; 440]; // stack - 0x1d8
  let mut v8: u32; // w8
  let mut v9: *mut i64; // x0 | x10
  let mut v10: i64; // x0 | x10 | x11
  let mut v11: i64; // x11
  let mut v12: u8; // h0
  let mut v13: u8; // s0
  let mut v14: u8; // s0
  let mut v15: u64; // stack - 0x1e8 | x1
  let mut v16: u64; // stack - 0x1e0 | x2
  
  v8 = 0;
  v3 = *((a2 as i64 + 0x474) as *mut u32) ^ (((*((a2 as i64 + 0x470) as *mut i32) * 0x27220a95) as u32) >> 0x1b | *((a2 as i64 + 0x470) as *mut i32) * -0x1bbead60);
  v3 = *((a2 as i64 + 0x478) as *mut u32) ^ (v3 * 0x27220a95 >> 0x1b | v3 * -0x1bbead60);
  v10 = *((a0 as i64 + 0x10) as *mut i64);
  while v10 == 0 {
    v5 = 1 << (((*((a2 as i64 + 0x47c) as *mut u32) ^ (v3 * 0x27220a95 >> 0x1b | v3 * -0x1bbead60)) * 0x27220a95 >> ((v8 & 0x1f) as u64) & 0x1f) as u64);
    if *((a0 as i64 + 0x120) as *mut u32) & v5 == 0 {
      /* kuna: unstructured goto to label_1051ff37c */ panic!("kuna: unstructured goto to label_1051ff37c");
    }
    v5 = *((a0 as i64 + 0x120) as *mut u32) & v5 - 1;
    v12 = POPCOUNT((v5 >> 8) as u8);
    v13 = POPCOUNT((v5 >> 0x10) as u8);
    v14 = POPCOUNT((v5 >> 0x18) as u8);
    a0 = *((a0 as i64 + CONCAT31((CONCAT13(v14,CONCAT12(v13,CONCAT11(v12,POPCOUNT(v5 as u8)))) >> 8) as [u8; 3],POPCOUNT(v5 as u8) + v12 + v13 + v14) as u64 * 8 + 0x20) as *mut *mut ());
    v8 += 5;
    v10 = *((a0 as i64 + 0x10) as *mut i64);
  }
  if v10 != 1 { // branch-flip
    v10 = *((a0 as i64 + 0x20) as *mut i64);
    v11 = *((a0 as i64 + 0x28) as *mut i64) * 0x98;
    while v11 != 0 {
      v9 = (v10 + 0x80) as *mut i64;
      v1 = (v10 + 0x88) as *mut i64;
      v10 += 0x98;
      v11 -= 0x98;
      if *v1 == *((a2 as i64 + 0x478) as *mut i64) && *v9 == *((a2 as i64 + 0x470) as *mut i64) {
        return 0;
      }
    }
  }
  else {
    v2 = *((a0 as i64 + 0x20) as *mut u64);
    v9 = *((a0 as i64 + 0x18) as *mut i64) as *mut i64;
    if *((a0 as i64 + 0x278) as *mut u64) <= 4 {
      v2 = *((a0 as i64 + 0x278) as *mut u64);
      v9 = (a0 as i64 + 0x18) as *mut i64;
    }
    v10 = v2 * 0x98;
    while v10 != 0 {
      v1 = (v9 as i64 + 0x80) as *mut i64;
      v4 = (v9 as i64 + 0x88) as *mut i64;
      v9 = (v9 as i64 + 0x98) as i64;
      v10 -= 0x98;
      if *v4 == *((a2 as i64 + 0x478) as *mut i64) && *v1 == *((a2 as i64 + 0x470) as *mut i64) {
        return 0;
      }
    }
  }
// label_1051ff37c:
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(&mut v6,a1,a2 as i64 + 0x370);
  if v6 != 1 {
    return 0;
  }
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v7,a1,v15,v16,0x1098a9888);
  loop {
    v10 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsd3o7nXBhynO_6thread(v7);
    if v10 == 0 {
      return 0;
    }
    if !(SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsd3o7nXBhynO_6thread(),8) == 0) {
      break;
    }
  }
  return v10 != 0;
}
