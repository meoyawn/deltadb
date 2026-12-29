// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::PreparedTrailingUserMessageSeal>::new_ending_after
// Address: 0x105217b40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs9_Csd3o7nXBhynO_6threadNtB5_31PreparedTrailingUserMessageSeal16new_ending_after(mut a0: *mut struct_96, mut a1: u64, mut a2: *mut struct_97, mut a3: i64)
{
  let mut v1: i64; // x8
  let mut v2: u8; // w8
  let mut v3: u64; // d0 | d2 | stack - 0x65a0
  let mut v4: [u32; 6]; // stack - 0x6498 | w8
  let mut v5: u8; // stack - 0x3278 | w8
  let mut v6: [u64; 63]; // stack - 0x6798
  let mut v7: *mut i64; // x8
  let mut v8: u8; // w9
  let mut v9: *mut u64; // x21
  let mut v10: u64; // x23
  let mut v11: *mut u32; // x24
  let mut v12: u64; // q0 | q2 | stack - 0x3270 | stack - 0x6598
  let mut v13: u64; // d0 | d1 | stack - 0x3268 | stack - 0x6590
  let mut v14: u64; // q0 | q1 | stack - 0x3260 | stack - 0x6588
  let mut v15: [u8; 16]; // d1 | q0 | q1 | stack - 0x3258 | stack - 0x6580
  let mut v16: u64; // d0 | d1 | stack - 0x3248 | stack - 0x6570
  let mut v17: u64; // q0 | q1 | stack - 0x3240 | stack - 0x6568
  let mut v18: u64; // d0 | d2 | stack - 0x3238 | stack - 0x6560
  let mut v19: u64; // q0 | q2 | stack - 0x3230 | stack - 0x6558
  let mut v20: u64; // d0 | d1 | stack - 0x3228 | stack - 0x6550
  let mut v21: u64; // q0 | q1 | stack - 0x3220 | stack - 0x6548
  let mut v22: u64; // d0 | d1 | stack - 0x3218 | stack - 0x6540
  let mut v23: u64; // q0 | q1 | stack - 0x3210 | stack - 0x6538
  let mut v24: u64; // d0 | d1 | stack - 0x3208 | stack - 0x6530
  let mut v25: u64; // q0 | q1 | stack - 0x3200 | stack - 0x6528
  let mut v26: u64; // d0 | stack - 0x6520
  let mut v27: u64; // q0 | stack - 0x6518
  let mut v28: u64; // d1 | stack - 0x6510
  let mut v29: u64; // q1 | stack - 0x6508
  let mut v30: u64; // d0 | d2 | stack - 0x6500
  let mut v31: u64; // q0 | q2 | stack - 0x64f8
  let mut v32: u64; // d1 | d3 | stack - 0x64f0
  let mut v33: u64; // q1 | q3 | stack - 0x64e8
  let mut v34: u64; // d0 | stack - 0x64e0
  let mut v35: u64; // q0 | stack - 0x64d8
  let mut v36: u64; // d1 | stack - 0x64d0
  let mut v37: u64; // q1 | stack - 0x64c8
  let mut v38: u64; // d0 | d2 | stack - 0x64c0
  let mut v39: [u8; 6]; // stack - 0x64b8
  let mut v40: u16; // stack - 0x64b2
  let mut v41: [u8; 6]; // stack - 0x64b0
  let mut v42: u64; // q0 | q3 | stack - 0x64aa
  let mut v43: u32; // stack - 0x6480 | w23
  let mut v44: u64; // stack - 0x6468
  let mut v45: u64; // stack - 0x6050
  let mut v46: [u8; 7]; // stack - 0x3277
  let mut v47: u64; // q0 | stack - 0x3270
  let mut v48: u64; // d1 | stack - 0x3268
  let mut v49: u64; // q1 | stack - 0x3260
  let mut v50: [u8; 16]; // q0 | stack - 0x3258
  let mut v51: u64; // d1 | stack - 0x3248
  let mut v52: u64; // q1 | stack - 0x3240
  let mut v53: u64; // d0 | stack - 0x3238
  let mut v54: u64; // q0 | stack - 0x3230
  let mut v55: u64; // d1 | stack - 0x3228
  let mut v56: u64; // q1 | stack - 0x3220
  let mut v57: u64; // d0 | stack - 0x3218
  let mut v58: u64; // q0 | stack - 0x3210
  let mut v59: u64; // d1 | stack - 0x3208
  let mut v60: u64; // q1 | stack - 0x3200
  
  v45 = 0;
  v3 = 0;
  if ((a3 != 0 && (__RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(v4,a1,a3), v4[0] & 1 != 0)) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(&mut v5,a1,v44,0), v5 != 0xff)) {
    v18 = v53;
    v19 = v54;
    v20 = v55;
    v21 = v56;
    v22 = v57;
    v23 = v58;
    v24 = v59;
    v25 = v60;
    v3 = CONCAT71(v46,v5);
    v12 = v47;
    v13 = v48;
    v14 = v49;
    v15._0_16_ = v50._0_16_;
    v16 = v51;
    v17 = v52;
  }
  else {
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10end_anchor(&mut v3,a1);
  }
  __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v5,a1,a2);
  if CONCAT71(v46,v5) != -1 {
    memcpy(v4,&mut v5,0x3220);
    v10 = v43 as u64;
    if v43 != 0 {
      v7 = v6[v43 as u64 * 100 + 1] as *mut i64;
      if (*v7 != 1 || ((*(&mut v7[2] as *mut u32) as u64) <= v6[v43 as u64 * 100])) {
        v9 = core::ptr::null_mut__;
      }
      else {
        v9 = &mut v7[v6[v43 as u64 * 100] * 0xfe + 4] as *mut u64;
      }
      v11 = v4;
      loop {
        if *(&mut v11[0xc] as *mut u8) != 0xff {
          (**((*(&mut v11[0x2c] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v11[0x32] as *mut u64),*(&mut v11[0x2e] as *mut u64),*(&mut v11[0x30] as *mut u64));
        }
        if *(&mut v11[0xc6] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v11[0xc6] as *mut u64) {
          (**((*(&mut v11[200] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v11[0xce] as *mut u64),*(&mut v11[0xca] as *mut u64),*(&mut v11[0xcc] as *mut u64));
        }
        v11 = &mut v11[200];
        v10 -= 1;
        if !(v10 != 0) {
          break;
        }
      }
      if v9 != core::ptr::null_mut__ {
        v1 = 0xf;
        if 0xf <= *v9 {
          v1 = *v9 - 0xf;
        }
        if v1 != 0 { // branch-flip
          if v1 == 0xd {
            v9 = &mut v9[1];
            v2 = *(v9 as *mut u8);
// label_105217dd0:
            v8 = *((v9 as i64 + 1) as *mut u8);
            v26 = *((v9 as i64 + 2) as *mut u64);
            v27 = *((v9 as i64 + 10) as *mut u64);
            v28 = *((v9 as i64 + 0x12) as *mut u64);
            v29 = *((v9 as i64 + 0x1a) as *mut u64);
            v30 = *((v9 as i64 + 0x22) as *mut u64);
            v31 = *((v9 as i64 + 0x2a) as *mut u64);
            v32 = *((v9 as i64 + 0x32) as *mut u64);
            v33 = *((v9 as i64 + 0x3a) as *mut u64);
            v34 = *((v9 as i64 + 0x42) as *mut u64);
            v35 = *((v9 as i64 + 0x4a) as *mut u64);
            v36 = *((v9 as i64 + 0x52) as *mut u64);
            v37 = *((v9 as i64 + 0x5a) as *mut u64);
            v38 = *((v9 as i64 + 0x62) as *mut u64);
            v42 = v9[0xf];
            v41 = (v9[0xe] >> 0x10) as [u8; 6];
            v40 = ((*((v9 as i64 + 0x6a) as *mut u64) as u64) >> 0x30) as u16;
            v39 = *((v9 as i64 + 0x6a) as *mut u64) as [u8; 6];
            /* kuna: unstructured goto to label_105217d50 */ panic!("kuna: unstructured goto to label_105217d50");
          }
        }
        else {
          v2 = *(&mut v9[0x35] as *mut u8);
          if v2 != 0xff {
            v9 = &mut v9[0x35];
            /* kuna: unstructured goto to label_105217dd0 */ panic!("kuna: unstructured goto to label_105217dd0");
          }
        }
      }
    }
  }
  v2 = (*a2).field_0x0;
  v8 = (*a2).field_0x1;
  v34 = *(&mut (*a2).field_0x2[0x40] as *mut u64);
  v35 = *(&mut (*a2).field_0x2[0x48] as *mut u64);
  v36 = *(&mut (*a2).field_0x2[0x50] as *mut u64);
  v37 = *(&mut (*a2).field_0x2[0x58] as *mut u64);
  v38 = *(&mut (*a2).field_0x2[0x60] as *mut u64);
  v39 = *(&mut (*a2).field_0x2[0x68] as *mut u64) as [u8; 6];
  v42 = (*a2).field_0x78;
  v41 = (((*a2).field_0x70 as u64) >> 0x10) as [u8; 6];
  v40 = (*a2).field_0x70 as u16;
  v26 = *((*a2).field_0x2 as *mut u64);
  v27 = *(&mut (*a2).field_0x2[8] as *mut u64);
  v28 = *(&mut (*a2).field_0x2[0x10] as *mut u64);
  v29 = *(&mut (*a2).field_0x2[0x18] as *mut u64);
  v30 = *(&mut (*a2).field_0x2[0x20] as *mut u64);
  v31 = *(&mut (*a2).field_0x2[0x28] as *mut u64);
  v32 = *(&mut (*a2).field_0x2[0x30] as *mut u64);
  v33 = *(&mut (*a2).field_0x2[0x38] as *mut u64);
  if v2 == 0x2 {
    v8 = 0x1;
  }
// label_105217d50:
  (*a0).field_0x0 = v2;
  (*a0).field_0x1 = v8;
  *(&mut (*a0).field_0x2[0x40] as *mut u64) = v34;
  *(&mut (*a0).field_0x2[0x48] as *mut u64) = v35;
  *(&mut (*a0).field_0x2[0x50] as *mut u64) = v36;
  *(&mut (*a0).field_0x2[0x58] as *mut u64) = v37;
  *(&mut (*a0).field_0x2[0x60] as *mut u64) = v38;
  *(&mut (*a0).field_0x2[0x68] as *mut u64) = CONCAT26(v40,v39);
  *((*a0).field_0x2 as *mut u64) = v26;
  *(&mut (*a0).field_0x2[8] as *mut u64) = v27;
  *(&mut (*a0).field_0x2[0x10] as *mut u64) = v28;
  *(&mut (*a0).field_0x2[0x18] as *mut u64) = v29;
  *(&mut (*a0).field_0x2[0x20] as *mut u64) = v30;
  *(&mut (*a0).field_0x2[0x28] as *mut u64) = v31;
  *(&mut (*a0).field_0x2[0x30] as *mut u64) = v32;
  *(&mut (*a0).field_0x2[0x38] as *mut u64) = v33;
  (*a0).field_0xe0 = v22;
  (*a0).field_0xe8 = v23;
  (*a0).field_0xf0 = v24;
  (*a0).field_0xf8 = v25;
  (*a0).field_0xc0 = v18;
  (*a0).field_0xc8 = v19;
  (*a0).field_0xd0 = v20;
  (*a0).field_0xd8 = v21;
  (*a0).field_0xa0 = v15._0_8_;
  (*a0).field_0xa8 = v15._8_8_;
  (*a0).field_0xb0 = v16;
  (*a0).field_0xb8 = v17;
  (*a0).field_0x80 = v3;
  (*a0).field_0x88 = v12;
  (*a0).field_0x90 = v13;
  (*a0).field_0x98 = v14;
  (*a0).field_0x70 = CONCAT62(v41,v40);
  (*a0).field_0x78 = v42;
  return;
}
