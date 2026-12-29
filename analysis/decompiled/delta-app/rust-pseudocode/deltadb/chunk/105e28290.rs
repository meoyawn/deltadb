// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::chunk::ChunkSlice>::new
// Address: 0x105e28290; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs3D23YHuNlAj_7deltadb5chunkNtB5_10ChunkSlice3new(mut a0: *mut u64, mut a1: *mut u8, mut a2: u64)
{
  let mut v1: u64; // x1 | x14 | x15
  let mut v2: u64; // stack - 0x50
  let mut v3: u64; // stack - 0x40
  let mut v4: u64; // stack - 0x30
  let mut v5: u8; // w2
  let mut v6: u32; // w2
  let mut v7: u8; // w3
  let mut v8: u32; // w3
  let mut v9: u8; // w4
  let mut v10: u32; // w4
  let mut v11: u64; // x5
  let mut v12: u64; // d4 | x2 | x6
  let mut v13: i64; // x9
  let mut v14: u64; // x1 | x14
  let mut v15: *mut u8; // x0 | x16 | x17
  let mut v16: *mut u8; // x0 | x16 | x17
  let mut v17: *mut u8; // x17
  let mut v18: u8; // b4 | w19 | w7
  let mut v19: u64; // d4
  let mut v20: u8; // h4
  let mut v21: u8; // s4
  let mut v22: u8; // s4
  let mut v23: u8; // d4
  let mut v24: u8; // d4
  let mut v25: u8; // d4
  let mut v26: u8; // d4
  let mut v27: u64; // d5 | x4
  let mut v28: u64; // d5 | x3
  let mut v29: u64; // stack - 0x48
  let mut v30: u64; // stack - 0x38
  let mut v31: u64; // stack - 0x28
  
  v2 = 0;
  v29 = 0;
  v3 = 0;
  v30 = 0;
  v4 = 0;
  v31 = 0;
  if a2 != 0 {
    v13 = 0;
    v14 = a2;
    v15 = a1;
    loop {
      v1 = v14;
      if 8 <= v14 {
        v1 = 8;
      }
      if 8 <= v14 {
        v11 = v1 & 8;
        v19 = *(v15 as *mut u64);
        v18 = v19 as u8;
        v20 = ((v19 as u64) >> 8) as u8;
        v21 = ((v19 as u64) >> 0x10) as u8;
        v22 = ((v19 as u64) >> 0x18) as u8;
        v23 = ((v19 as u64) >> 0x20) as u8;
        v24 = ((v19 as u64) >> 0x28) as u8;
        v25 = ((v19 as u64) >> 0x30) as u8;
        v26 = ((v19 as u64) >> 0x38) as u8;
        v27 = CONCAT17(-(0xef < v26),CONCAT16(-(0xef < v25),CONCAT15(-(0xef < v24),CONCAT14(-(0xef < v23),CONCAT13(-(0xef < v22),CONCAT12(-(0xef < v21),CONCAT11(-(0xef < v20),-(0xef < v18)))))))) & dat_10914d908;
        v28 = CONCAT17(-(v26 == 10),CONCAT16(-(v25 == 10),CONCAT15(-(v24 == 10),CONCAT14(-(v23 == 10),CONCAT13(-(v22 == 10),CONCAT12(-(v21 == 10),CONCAT11(-(v20 == 10),-(v18 == 10)))))))) & dat_10914d908;
        v12 = CONCAT17(-(0xbf < (v26 as u8)),CONCAT16(-(0xbf < (v25 as u8)),CONCAT15(-(0xbf < (v24 as u8)),CONCAT14(-(0xbf < (v23 as u8)),CONCAT13(-(0xbf < (v22 as u8)),CONCAT12(-(0xbf < (v21 as u8)),CONCAT11(-(0xbf < (v20 as u8)),-(0xbf < (v18 as u8))))))))) & dat_10914d908;
        v12 |= v12 >> 0x20;
        v12 |= v12 >> 0x10;
        v6 = v12 as u32 | (v12 >> 8) as u32;
        v5 = v6 as u8;
        v28 |= v28 >> 0x20;
        v28 |= v28 >> 0x10;
        v8 = v28 as u32 | (v28 >> 8) as u32;
        v7 = v8 as u8;
        v27 |= v27 >> 0x20;
        v27 |= v27 >> 0x10;
        v10 = v27 as u32 | (v27 >> 8) as u32;
        v9 = v10 as u8;
        if v1 != v11 {
          v16 = &mut v15[v11];
          /* kuna: unstructured goto to label_105e2836c */ panic!("kuna: unstructured goto to label_105e2836c");
        }
      }
      else {
        v6 = 0;
        v8 = 0;
        v10 = 0;
        v11 = 0;
        v16 = v15;
// label_105e2836c:
        loop {
          v12 = v11 & 7;
          v11 += 1;
          v17 = &mut v16[1];
          v18 = *v16;
          v6 = ((0xbf < (v18 as u8)) as u32) << v12 | v6;
          v5 = v6 as u8;
          v8 = ((v18 == 10) as u32) << v12 | v8;
          v7 = v8 as u8;
          v10 = ((0xef < v18) as u32) << v12 | v10;
          v9 = v10 as u8;
          v16 = v17;
          if !(v17 != &mut v15[v1]) {
            break;
          }
        }
      }
      if v13 == 0x10 {
        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0x10,0x10,0x10993d6a0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *((&mut v2 as i64 + v13) as *mut u8) = v5;
      *((&mut v3 as i64 + v13) as *mut u8) = v7;
      *((&mut v4 as i64 + v13) as *mut u8) = v9;
      v13 += 1;
      v14 -= v1;
      v15 = &mut v15[v1];
      if !(v14 != 0) {
        break;
      }
    }
  }
  a0[2] = 0;
  a0[3] = 0;
  a0[4] = 0;
  a0[5] = 0;
  a0[6] = 0;
  a0[7] = 0;
  *a0 = a1 as u64;
  a0[1] = a2;
  return;
}
