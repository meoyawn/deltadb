// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::image_count_in_request
// Address: 0x1035615f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsdNV5Aq88hmr_5agent22image_count_in_request(mut a0: *mut ()) -> i64 // early-return
{
  let mut v1: [u8; 6]; // d29 | d5 | tmpd1
  let mut v2: [u8; 6]; // d0 | d8 | tmpd1
  let mut v3: [u8; 3]; // s0 | s11
  let mut v4: [u8; 6]; // d12 | tmpd1
  let mut v5: [u8; 6]; // d11 | tmpd1
  let mut v6: [u8; 6]; // d15 | tmpd1
  let mut v7: i64; // x0
  let mut v8: i64; // x1
  let mut v9: i64; // x2
  let mut v10: i64; // q2 | x3 | x6
  let mut v11: *mut u64; // x4
  let mut v12: *mut u8; // x4 | x7
  let mut v13: *mut u8; // tmp_ldxn | x4 | x7
  let mut v14: u64; // x3 | x5
  let mut v15: u64; // x5
  let mut v16: i64; // d0 | d1 | d2 | x7
  let mut v17: i64; // x10
  let mut v18: i64; // x17
  let mut v19: u64; // x19 | x5 | x8
  let mut v20: i64; // d3 | q1
  let mut v21: i64; // d2 | q3
  let mut v22: i64; // d4 | q2
  let mut v23: i64; // d3 | q4
  let mut v24: i64; // d5 | q3
  let mut v25: i64; // d4 | q5
  let mut v26: i64; // d6 | q4
  let mut v27: i64; // q6
  let mut v28: i64; // d7
  let mut v29: i64; // q7
  let mut v30: i64; // d16
  let mut v31: i64; // q16
  let mut v32: i64; // d17
  let mut v33: i64; // q17
  let mut v34: i64; // d18
  let mut v35: i64; // q18
  let mut v36: i64; // d19
  let mut v37: i64; // q19
  let mut v38: i64; // d20
  let mut v39: i64; // q20
  let mut v40: i64; // d21
  let mut v41: i64; // q21
  let mut v42: i64; // d22
  let mut v43: i64; // q22
  let mut v44: i64; // d23
  let mut v45: i64; // q23
  let mut v46: i64; // d24
  let mut v47: i64; // q24
  let mut v48: i64; // d25 | stack - 0xb0
  let mut v49: i64; // q25 | stack - 0xa8
  
  if *((a0 as i64 + 0x30) as *mut i64) == 0 {
    return 0;
  }
  v17 = 0;
  v7 = 0;
  loop {
    v9 = *((a0 as i64 + 0x28) as *mut i64) + v17 * 0x28;
    v18 = *((v9 + 0x10) as *mut i64);
    if v18 != 0 {
      v8 = 0;
      loop {
        v11 = (*((v9 + 8) as *mut i64) + v8 * 0xa0) as *mut u64;
        v14 = *v11 ^ 0x8000000000000000;
        if 0 <= (*v11 as i64) {
          v14 = 4;
        }
        v16 = 0;
        if 1 << (v14 & 0x3f) & 0x57 == 0 {
          if v14 != 3 { // branch-flip
            v14 = v11[3];
            if v14 != 0 { // branch-flip
              v12 = v11[2] as *mut u8;
              if 8 <= v14 { // branch-flip
                if 0x20 <= v14 { // branch-flip
                  v48 = 0;
                  v49 = 0;
                  v16 = 0;
                  v10 = 0;
                  v15 = v14 & 0xffffffffffffffe0;
                  v20 = 0;
                  v21 = 0;
                  v22 = 0;
                  v23 = 0;
                  v19 = v14 & 0xffffffffffffffe0;
                  v32 = 0;
                  v33 = 0;
                  v24 = 0;
                  v25 = 0;
                  v28 = 0;
                  v29 = 0;
                  v26 = 0;
                  v27 = 0;
                  v36 = 0;
                  v37 = 0;
                  v30 = 0;
                  v31 = 0;
                  v38 = 0;
                  v39 = 0;
                  v44 = 0;
                  v45 = 0;
                  v34 = 0;
                  v35 = 0;
                  v42 = 0;
                  v43 = 0;
                  v40 = 0;
                  v41 = 0;
                  v46 = 0;
                  v47 = 0;
                  v13 = v12;
                  loop {
                    v1 = CONCAT14(!-(v13[0x18] == 0xff),CONCAT12(!-(v13[0x18] == 0xff),(!-(*v13 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v2 = CONCAT14(!-(v13[0xd8] == 0xff),CONCAT12(!-(v13[0xd8] == 0xff),(!-(v13[0xc0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v3 = CONCAT12(!-(v13[0x198] == 0xff),CONCAT11(!-(v13[0x198] == 0xff),!-(v13[0x180] == 0xff))) & 0xff00ff;
                    v4 = CONCAT14((v3 >> 0x10) as u8,v3 as u32) as [u8; 6] & 0xffff0000ffff;
                    v5 = CONCAT14(!-(v13[0x1f8] == 0xff),CONCAT12(!-(v13[0x1f8] == 0xff),(!-(v13[0x1e0] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v6 = CONCAT14(!-(v13[600] == 0xff),CONCAT12(!-(v13[600] == 0xff),(!-(v13[0x240] == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                    v36 += (!-(v13[0x150] == 0xff) & 1) as u64;
                    v37 += (!-(v13[0x168] == 0xff) & 1) as u64;
                    v26 += (!-(v13[0x120] == 0xff) & 1) as u64;
                    v27 += (!-(v13[0x138] == 0xff) & 1) as u64;
                    v28 += (!-(v13[0xf0] == 0xff) & 1) as u64;
                    v29 += (!-(v13[0x108] == 0xff) & 1) as u64;
                    v32 += (!-(v13[0x90] == 0xff) & 1) as u64;
                    v33 += (!-(v13[0xa8] == 0xff) & 1) as u64;
                    v24 += (v2 as u8 & 1) as u64;
                    v25 += ((v2 >> 0x20) as u8 & 1) as u64;
                    v22 += (!-(v13[0x60] == 0xff) & 1) as u64;
                    v23 += (!-(v13[0x78] == 0xff) & 1) as u64;
                    v20 += (!-(v13[0x30] == 0xff) & 1) as u64;
                    v21 += (!-(v13[0x48] == 0xff) & 1) as u64;
                    v16 += (v1 as u8 & 1) as u64;
                    v10 += ((v1 >> 0x20) as u8 & 1) as u64;
                    v46 += (!-(v13[0x2d0] == 0xff) & 1) as u64;
                    v47 += (!-(v13[0x2e8] == 0xff) & 1) as u64;
                    v40 += (!-(v13[0x2a0] == 0xff) & 1) as u64;
                    v41 += (!-(v13[0x2b8] == 0xff) & 1) as u64;
                    v42 += (!-(v13[0x270] == 0xff) & 1) as u64;
                    v43 += (!-(v13[0x288] == 0xff) & 1) as u64;
                    v44 += (!-(v13[0x210] == 0xff) & 1) as u64;
                    v45 += (!-(v13[0x228] == 0xff) & 1) as u64;
                    v34 += (v6 as u8 & 1) as u64;
                    v35 += ((v6 >> 0x20) as u8 & 1) as u64;
                    v38 += (v5 as u8 & 1) as u64;
                    v39 += ((v5 >> 0x20) as u8 & 1) as u64;
                    v48 += (!-(v13[0x1b0] == 0xff) & 1) as u64;
                    v49 += (!-(v13[0x1c8] == 0xff) & 1) as u64;
                    v30 += (v4 as u8 & 1) as u64;
                    v31 += ((v4 >> 0x20) as u8 & 1) as u64;
                    v13 = &mut v13[0x300];
                    v19 -= 0x20;
                    if !(v19 != 0) {
                      break;
                    }
                  }
                  v16 = v30 + v16 + v34 + v24 + v38 + v22 + v40 + v26 + v48 + v20 + v42 + v28 + v44 + v32 + v46 + v36 + v31 + v10 + v35 + v25 + v39 + v23 + v41 + v27 + v49 + v21 + v43 + v29 + v45 + v33 + v47 + v37;
                  if v14 == v15 {
                    /* kuna: unstructured goto to label_103561688 */ panic!("kuna: unstructured goto to label_103561688");
                  }
                  v19 = v15;
                  if v14 & 0x18 == 0 {
                    /* kuna: unstructured goto to label_103561aa0 */ panic!("kuna: unstructured goto to label_103561aa0");
                  }
                }
                else {
                  v16 = 0;
                  v19 = 0;
                }
                v15 = v14 & 0xfffffffffffffff8;
                v20 = 0;
                v21 = 0;
                v22 = 0;
                v10 = v19 - v15;
                v13 = &mut v12[v19 * 0x18 + 0x60];
                v23 = 0;
                v24 = 0;
                v25 = 0;
                v26 = 0;
                loop {
                  v3 = CONCAT12(!-(v13[-0x48] == 0xff),CONCAT11(!-(v13[-0x48] == 0xff),!-(v13[-0x60] == 0xff))) & 0xff00ff;
                  v1 = CONCAT14((v3 >> 0x10) as u8,v3 as u32) as [u8; 6] & 0xffff0000ffff;
                  v2 = CONCAT14(!-(v13[0x18] == 0xff),CONCAT12(!-(v13[0x18] == 0xff),(!-(*v13 == 0xff) as u8) as u16) as u32) as [u8; 6] & 0xffff0000ffff;
                  v25 += (!-(v13[0x30] == 0xff) & 1) as u64;
                  v26 += (!-(v13[0x48] == 0xff) & 1) as u64;
                  v21 += (v2 as u8 & 1) as u64;
                  v22 += ((v2 >> 0x20) as u8 & 1) as u64;
                  v23 += (!-(v13[-0x30] == 0xff) & 1) as u64;
                  v24 += (!-(v13[-0x18] == 0xff) & 1) as u64;
                  v16 += (v1 as u8 & 1) as u64;
                  v20 += ((v1 >> 0x20) as u8 & 1) as u64;
                  v13 = &mut v13[0xc0];
                  v10 += 8;
                  if !(v10 != 0) {
                    break;
                  }
                }
                v16 = v16 + v21 + v23 + v25 + v20 + v22 + v24 + v26;
                if v14 == v15 {
                  /* kuna: unstructured goto to label_103561688 */ panic!("kuna: unstructured goto to label_103561688");
                }
              }
              else {
                v15 = 0;
                v16 = 0;
              }
// label_103561aa0:
              v10 = v14 - v15;
              v12 = &mut v12[v15 * 0x18];
              loop {
                v13 = &mut v12[0x18];
                if *v12 != 0xff {
                  v16 += 1;
                }
                v10 -= 1;
                v12 = v13;
                if !(v10 != 0) {
                  break;
                }
              }
            }
            else {
              v16 = 0;
            }
          }
          else {
            v16 = 1;
          }
        }
// label_103561688:
        v7 = v16 + v7;
        v8 += 1;
        if !(v8 != v18) {
          break;
        }
      }
    }
    v17 += 1;
    if v17 == *((a0 as i64 + 0x30) as *mut i64) {
      return v7;
    }
  }
}
