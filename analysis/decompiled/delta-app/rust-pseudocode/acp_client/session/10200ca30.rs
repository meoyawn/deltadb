// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::session::Entry<acp_client::agent_connections::ForegroundWork>>::deliver
// Address: 0x10200ca30; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs1_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_5EntryNtNtB7_17agent_connections14ForegroundWorkE7deliverCskBvt0J3yUNa_11acp_harness(mut a0: *mut i64, mut a1: *mut i64, mut a2: u64)
{
  let mut v1: i64; // x24 | x9
  let mut v2: i64; // x19 | x23 | x24
  let mut v3: u64; // tmp
  let mut v4: i64; // d0 | stack - 0x768
  let mut v5: [u8; 512]; // stack - 0x968
  let mut v6: [u8; 648]; // stack - 0x2e8
  let mut v7: u64; // stack - 0x310 | x8
  let mut v8: *mut u64; // x0
  let mut v9: i64; // stack - 0x980 | x10 | x8 | x9
  let mut v10: *mut i64; // x28 | x8
  let mut v11: i64; // stack - 0x2f8 | x21
  let mut v12: i64; // stack - 0x2f0 | x22
  let mut v13: *mut i64; // x25 | x28
  let mut v14: u64; // x26
  let mut v15: i64; // x1 | x27
  let mut v16: *mut i64; // x28
  let mut v17: i64; // d0 | tmp_ldxn | x8
  let mut v18: i64; // q0 | stack - 0x760
  let mut v19: i64; // d1 | stack - 0x758
  let mut v20: i64; // q1 | stack - 0x750
  let mut v21: i64; // d0 | stack - 0x748
  let mut v22: i64; // q0 | stack - 0x740
  let mut v23: i64; // stack - 0x308 | x23 | x24
  let mut v24: i64; // stack - 0x300 | x23 | x24
  let mut v25: i64; // stack - 0x2f8 | x21
  let mut v26: i64; // stack - 0x2f0 | x22
  
  v1 = *a1;
  v2 = a1[1];
  if v1 != -1 { // branch-flip
    v11 = a1[2];
    v12 = a1[3];
    if v1 == 0xd {
      __RNvNtCslNuI3ivjBNK_10acp_client7session10config_ids(&mut v4,v11,v12);
      v9 = a0[3];
      if v9 != 0 {
        v15 = a0[5];
        if v15 != 0 {
          v13 = a0[2] as *mut i64;
          v16 = &mut v13[1];
          v17 = *v13;
          v14 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
          loop {
            while v14 == 0 {
              v10 = &mut v16[1];
              v17 = *v16;
              v13 = &mut v13[-0x10];
              v14 = CONCAT17(-(0 <= v17),CONCAT16(-(b'\0' <= (((v17 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v17 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v17 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v17 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v17 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v17 as u64) >> 8) as u8)),-(b'\0' <= (v17 as u8))))))))) & 0x8080808080808080;
              v16 = v10;
            }
            v3 = (v14 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v14 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v8 = (v13 as i64 + (LZCOUNT(v3 >> 0x20 | v3 << 0x20) & 0x78) * -2 + -0x10) as *mut u64;
            v10 = *v8 as *mut i64;
            v17 = *v10;
            *v10 = v17 + -1;
            LORelease();
            if v17 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v8);
            }
            v14 = v14 - 1 & v14;
            v15 -= 1;
            if !(v15 != 0) {
              break;
            }
          }
        }
        v15 = v9 * 0x11 + 0x19;
        if v15 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a0[2] + v9 * -0x10 + -0x10,v15,8);
        }
      }
      a0[2] = v4;
      a0[3] = v18;
      a0[4] = v19;
      a0[5] = v20;
      a0[6] = v21;
      a0[7] = v22;
    }
    memcpy(v5,&mut a1[4],0x200);
    v7 = 0x8000000000000000;
    v24 = v2;
    v23 = v1;
  }
  else {
    v24 = a1[2];
    v11 = a1[3];
    v12 = a1[4];
    v7 = 0x8000000000000001;
    v23 = v2;
  }
  v1 = *a0;
  v2 = a0[1];
  v9 = *((v2 + 0x10) as *mut i64);
  v25 = v11;
  v26 = v12;
  memcpy(v6,v5,0x200);
  (**((v2 + 0x28) as *mut *mut *const ()))(&mut v4,v1 + (v9 - 1 & 0xfffffffffffffff0) + 0x10,&mut v7);
  __RNvMs2_NtCslNuI3ivjBNK_10acp_client14dispatch_queueINtB5_14DispatchSenderNtNtB7_17agent_connections14ForegroundWorkE4sendCskBvt0J3yUNa_11acp_harness(a2,&mut v4);
  return;
}
