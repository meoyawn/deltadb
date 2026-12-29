// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105081350
// Symbol: __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector7unindex
// Demangled: <thread::item_projector::ItemProjector>::unindex

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCsd3o7nXBhynO_6thread14item_projectorNtB5_13ItemProjector7unindex(mut a0: i64, mut a1: *mut (), mut a2: *mut ()) // return-dupe x5
{
  let mut v1: *mut u64; // x8
  let mut v2: *mut i64; // x24
  let mut v3: *mut u64; // x9
  let mut v4: i64; // x21
  let mut v5: i64; // x22
  let mut v6: i64; // x19
  let mut v7: u32; // stack - 0x148 | w10 | w8 | w9
  let mut v8: u32; // stack - 0x128 | w9
  let mut v9: u8; // w26
  let mut v10: [u8; 16]; // stack - 0x118
  let mut v11: [u8; 16]; // stack - 0x118
  let mut v12: [u8; 16]; // stack - 0x118
  let mut v13: [u8; 16]; // stack - 0x118
  let mut v14: [u8; 16]; // stack - 0x118
  let mut v15: [u8; 16]; // stack - 0x118
  let mut v16: [u8; 16]; // stack - 0x118
  let mut v17: [u8; 16]; // stack - 0x118
  let mut v18: [u8; 16]; // stack - 0x118
  let mut v19: *mut u8; // stack - 0x128 | x22 | x23 | x28 | x8
  let mut v20: *mut u8; // stack - 0x128 | x22 | x23 | x8
  let mut v21: [u8; 16]; // q0 | stack - 0x118 | stack - 0x120 | w8 | x8 | x9
  let mut v22: [u64; 2]; // stack - 0x80
  let mut v23: i64; // stack - 0x158 | x1 | x10 | x19 | x20 | x21 | x23 | x26 | x27 | x8 | x9
  let mut v24: u8; // b0 | b8 | d0 | d8 | h0 | h8 | s0 | s8 | w12 | w20 | w8 | w9
  let mut v25: u8; // b0 | b8 | d0 | d8 | h0 | h8 | h9 | s0 | s8 | w13 | w9
  let mut v26: u8; // b8 | d8 | h8 | s8 | stack - 0x140 | w10 | w22 | w9
  let mut v27: u64; // d0 | d2 | stack - 0x120 | x10 | x11 | x12 | x13 | x14 | x20 | x23 | x24 | x25 | x26 | x8 | x9
  let mut v28: u64; // x10 | x19 | x20 | x24 | x25 | x28 | x8 | x9
  let mut v29: u8; // w10
  let mut v30: i64; // x10 | x11 | x19 | x21 | x24 | x26 | x8
  let mut v31: u64; // x10 | x27 | x28 | x8
  let mut v32: u64; // x10 | x11 | x12 | x20 | x23 | x24 | x8 | x9
  let mut v33: u64; // x13 | x25 | x26 | x27 | x8
  let mut v34: i64; // stack - 0x160 | x10 | x12 | x20 | x21 | x22
  let mut v35: *mut i64; // x22
  let mut v36: *mut u8; // stack - 0x128 | x22 | x23 | x8
  let mut v37: u64; // x24
  let mut v38: bool; // w27
  let mut v39: *mut u8; // x22 | x28 | x8
  let mut v40: u64; // d0
  let mut v41: [u8; 16]; // d1 | q1
  let mut v42: [u8; 16]; // d1 | q1
  let mut v43: u64; // d0 | d1 | d2 | d9
  let mut v44: u8; // s9
  let mut v45: u8; // s9
  let mut v46: u8; // d9
  let mut v47: u8; // d9
  let mut v48: u8; // d9
  let mut v49: u8; // d9
  let mut v50: [u8; 16]; // q1 | stack - 0x110 | x8
  let mut v51: i64; // stack - 0x100 | x8 | x9
  let mut v52: i64; // stack - 0xf8 | x9
  let mut v53: i64; // stack - 0xa0 | x8
  let mut v54: i64; // stack - 0x98 | x9
  
  if (*((a2 as i64 + 0x68) as *mut i64) != 0 && (*((a0 + 0x1728) as *mut i64) != 0)) {
    v35 = *((a2 as i64 + 0x60) as *mut *mut i64);
    v2 = &mut v35[*((a2 as i64 + 0x68) as *mut i64) * 4];
    v26 = *((a1 as i64 + 0x84) as *mut u8);
    v7 = *((a1 as i64 + 0x80) as *mut u32);
    loop {
      v24 = *(&mut v35[1] as *mut u8);
      if v24 == 2 {
        v23 = 0;
        v27 = *((v35 as i64 + 9) as *mut u64) ^ 0xa230ac173e8d4844;
        v32 = (*((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v28 = *((a0 + 0x1718) as *mut u64);
        v30 = *((a0 + 0x1710) as *mut i64);
        v24 = (v32 >> 0x39) as u8;
        v32 &= v28;
        v41._0_8_ = *((v30 + v32) as *mut u64);
        v41._8_8_ = 0;
        v27 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v24),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v24),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v24),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v24),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v24),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v24),CONCAT11(-((v41._0_8_ >> 8) as u8 == v24),-(v41._0_8_ as u8 == v24)))))))) & 0x8080808080808080;
// label_105081420:
        if v27 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v41._0_16_,7) == 0xff),CONCAT16(-(SUB161(v41._0_16_,6) == 0xff),CONCAT15(-(SUB161(v41._0_16_,5) == 0xff),CONCAT14(-(SUB161(v41._0_16_,4) == 0xff),CONCAT13(-(SUB161(v41._0_16_,3) == 0xff),CONCAT12(-(SUB161(v41._0_16_,2) == 0xff),CONCAT11(-(SUB161(v41._0_16_,1) == 0xff),-(SUB161(v41._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
            /* kuna: unstructured goto to label_105081878 */ panic!("kuna: unstructured goto to label_105081878");
          }
          v23 += 8;
          v32 = v32 + v23 & v28;
          v41._0_8_ = *((v30 + v32) as *mut u64);
          v41._8_8_ = 0;
          v27 = CONCAT17(-((v41._0_8_ >> 0x38) as u8 == v24),CONCAT16(-((v41._0_8_ >> 0x30) as u8 == v24),CONCAT15(-((v41._0_8_ >> 0x28) as u8 == v24),CONCAT14(-((v41._0_8_ >> 0x20) as u8 == v24),CONCAT13(-((v41._0_8_ >> 0x18) as u8 == v24),CONCAT12(-((v41._0_8_ >> 0x10) as u8 == v24),CONCAT11(-((v41._0_8_ >> 8) as u8 == v24),-(v41._0_8_ as u8 == v24)))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_105081420 */ panic!("kuna: unstructured goto to label_105081420");
        }
        v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
        if (*((v34 + -0x38) as *mut u8) != 0x2 || (!(*((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64) && *((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64)))) {
          v27 = v27 - 1 & v27;
          /* kuna: unstructured goto to label_105081420 */ panic!("kuna: unstructured goto to label_105081420");
        }
// label_10508162c:
        v10._8_8_ = 0;
        v10._0_8_ = v21._8_8_;
        v21._0_16_ = v10._0_16_ << 0x40;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a1,v21);
        v23 = 0;
        v27 = v26 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
        v28 = (v7 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v30 = *((v34 + -0x20) as *mut i64);
        v32 = *((v34 + -0x18) as *mut u64);
        v24 = (v28 >> 0x39) as u8;
        v28 &= v32;
        v43 = *((v30 + v28) as *mut u64);
        v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
        loop {
          if v27 == 0 {
            if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 == 0 {
              v23 += 8;
              v28 = v28 + v23 & v32;
              v43 = *((v30 + v28) as *mut u64);
              v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
              continue;
            }
            v23 = *((v34 + -8) as *mut i64);
// label_105081760:
            if v23 == 0 {
              v24 = *(&mut v35[1] as *mut u8);
              if v24 != 2 { // branch-flip
                v27 = v24 as u64 ^ (((*v35 * 0x517cc1b727220a95) as u64) >> 0x3b | *v35 * 0x2f9836e4e44152a0);
                if v24 & 1 != 0 {
                  v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                  /* kuna: unstructured goto to label_1050817e8 */ panic!("kuna: unstructured goto to label_1050817e8");
                }
                v27 = (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0) ^ 0x14;
                v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                v27 = *((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                v32 = *((v35 as i64 + 0x19) as *mut u32) as u64;
              }
              else {
                v27 = *((v35 as i64 + 9) as *mut u64) ^ 0xa230ac173e8d4844;
// label_1050817e8:
                v32 = *((v35 as i64 + 0x11) as *mut u64);
              }
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1A_E0EB2z_(v21,a0 + 0x1710,(v32 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,v35);
              if ((v21[8] != 0xff && (v51 != 0)) && ((v52 != 0 && (v23 = v52 * 0x89 + 0x91, v23 != 0)))) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51 + v52 * -0x88 + -0x88,v23,8);
              }
            }
            /* kuna: unstructured goto to label_105081878 */ panic!("kuna: unstructured goto to label_105081878");
          }
          v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v33 = v28 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v32;
          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a1,v30 + v33 * -0x88 + -0x88) & 1 != 0 {
            v23 = (((v33 * 0x88) as i64) >> 3) * -0xf0f0f0f0f0f0f0f;
            v3 = (v30 + (v23 - 8 & v32)) as *mut u64;
            v43 = *v3;
            v40 = *((v30 + v23) as *mut u64);
            v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
            v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
            v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
            v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
            v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
            v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
            if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
              v29 = 0x80;
            }
            else {
              *((v34 + -0x10) as *mut i64) = *((v34 + -0x10) as *mut i64) + 1;
              v29 = 0xff;
            }
            *((v30 + v23) as *mut u8) = v29;
            *(&mut v3[1] as *mut u8) = v29;
            v23 = *((v34 + -8) as *mut i64) + -1;
            *((v34 + -8) as *mut i64) = v23;
            /* kuna: unstructured goto to label_105081760 */ panic!("kuna: unstructured goto to label_105081760");
          }
          v27 = v27 - 1 & v27;
        }
      }
      v27 = v24 as u64 ^ (((*v35 * 0x517cc1b727220a95) as u64) >> 0x3b | *v35 * 0x2f9836e4e44152a0);
      if v24 & 1 != 0 { // branch-flip
        v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v32 = *((v35 as i64 + 0x11) as *mut u64);
      }
      else {
        v27 = (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0) ^ 0x14;
        v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v27 = *((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v32 = *((v35 as i64 + 0x19) as *mut u32) as u64;
      }
      v23 = 0;
      v32 = (v32 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v28 = *((a0 + 0x1718) as *mut u64);
      v30 = *((a0 + 0x1710) as *mut i64);
      v25 = (v32 >> 0x39) as u8;
      v32 &= v28;
      v43 = *((v30 + v32) as *mut u64);
      v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
      loop {
        v27 &= 0x8080808080808080;
        if v27 != 0 {
          if v24 & 1 != 0 { // branch-flip
            loop {
              v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
              v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
              v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
              if ((*((v34 + -0x38) as *mut u8) != 2 && (*v35 == *((v34 + -0x40) as *mut i64) && v24 == *((v34 + -0x38) as *mut u8))) && (*((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64) && *((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64))) {
                /* kuna: unstructured goto to label_10508162c */ panic!("kuna: unstructured goto to label_10508162c");
              }
              v27 = v27 - 1 & v27;
              if !(v27 != 0) {
                break;
              }
            }
          }
          else {
            loop {
              v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
              v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
              v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
              if ((*((v34 + -0x38) as *mut u8) != 2 && (*v35 == *((v34 + -0x40) as *mut i64) && v24 == *((v34 + -0x38) as *mut u8))) && ((*((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64) && *((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64)) && *((v35 as i64 + 0x19) as *mut i32) == *((v34 + -0x27) as *mut i32))) {
                /* kuna: unstructured goto to label_10508162c */ panic!("kuna: unstructured goto to label_10508162c");
              }
              v27 = v27 - 1 & v27;
              if !(v27 != 0) {
                break;
              }
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v23 += 8;
        v32 = v32 + v23 & v28;
        v43 = *((v30 + v32) as *mut u64);
        v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
      }
// label_105081878:
      loop {
        v35 = &mut v35[4];
        if v35 == v2 {
          /* kuna: unstructured goto to label_105081890 */ panic!("kuna: unstructured goto to label_105081890");
        }
        if !(*((a0 + 0x1728) as *mut i64) == 0) {
          break;
        }
      }
    }
  }
// label_105081890:
  if (*((a2 as i64 + 0x80) as *mut i64) != 0 && (*((a0 + 0x1748) as *mut i64) != 0)) {
    v35 = *((a2 as i64 + 0x78) as *mut *mut i64);
    v2 = &mut v35[*((a2 as i64 + 0x80) as *mut i64) * 4];
    v26 = *((a1 as i64 + 0x84) as *mut u8);
    v7 = *((a1 as i64 + 0x80) as *mut u32);
    loop {
      v24 = *(&mut v35[1] as *mut u8);
      if v24 == 2 {
        v23 = 0;
        v27 = *((v35 as i64 + 9) as *mut u64) ^ 0xa230ac173e8d4844;
        v32 = (*((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v28 = *((a0 + 0x1738) as *mut u64);
        v30 = *((a0 + 0x1730) as *mut i64);
        v24 = (v32 >> 0x39) as u8;
        v32 &= v28;
        v42._0_8_ = *((v30 + v32) as *mut u64);
        v42._8_8_ = 0;
        v27 = CONCAT17(-((v42._0_8_ >> 0x38) as u8 == v24),CONCAT16(-((v42._0_8_ >> 0x30) as u8 == v24),CONCAT15(-((v42._0_8_ >> 0x28) as u8 == v24),CONCAT14(-((v42._0_8_ >> 0x20) as u8 == v24),CONCAT13(-((v42._0_8_ >> 0x18) as u8 == v24),CONCAT12(-((v42._0_8_ >> 0x10) as u8 == v24),CONCAT11(-((v42._0_8_ >> 8) as u8 == v24),-(v42._0_8_ as u8 == v24)))))))) & 0x8080808080808080;
// label_105081924:
        if v27 == 0 {
          if NEON_umaxv(CONCAT17(-(SUB161(v42._0_16_,7) == 0xff),CONCAT16(-(SUB161(v42._0_16_,6) == 0xff),CONCAT15(-(SUB161(v42._0_16_,5) == 0xff),CONCAT14(-(SUB161(v42._0_16_,4) == 0xff),CONCAT13(-(SUB161(v42._0_16_,3) == 0xff),CONCAT12(-(SUB161(v42._0_16_,2) == 0xff),CONCAT11(-(SUB161(v42._0_16_,1) == 0xff),-(SUB161(v42._0_16_,0) == 0xff)))))))),1) & 1 != 0 {
            /* kuna: unstructured goto to label_105081d7c */ panic!("kuna: unstructured goto to label_105081d7c");
          }
          v23 += 8;
          v32 = v32 + v23 & v28;
          v42._0_8_ = *((v30 + v32) as *mut u64);
          v42._8_8_ = 0;
          v27 = CONCAT17(-((v42._0_8_ >> 0x38) as u8 == v24),CONCAT16(-((v42._0_8_ >> 0x30) as u8 == v24),CONCAT15(-((v42._0_8_ >> 0x28) as u8 == v24),CONCAT14(-((v42._0_8_ >> 0x20) as u8 == v24),CONCAT13(-((v42._0_8_ >> 0x18) as u8 == v24),CONCAT12(-((v42._0_8_ >> 0x10) as u8 == v24),CONCAT11(-((v42._0_8_ >> 8) as u8 == v24),-(v42._0_8_ as u8 == v24)))))))) & 0x8080808080808080;
          /* kuna: unstructured goto to label_105081924 */ panic!("kuna: unstructured goto to label_105081924");
        }
        v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
        v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
        v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
        if (*((v34 + -0x38) as *mut u8) != 0x2 || (!(*((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64) && *((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64)))) {
          v27 = v27 - 1 & v27;
          /* kuna: unstructured goto to label_105081924 */ panic!("kuna: unstructured goto to label_105081924");
        }
// label_105081b30:
        v11._8_8_ = 0;
        v11._0_8_ = v21._8_8_;
        v21._0_16_ = v11._0_16_ << 0x40;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a1,v21);
        v23 = 0;
        v27 = v26 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
        v28 = (v7 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v30 = *((v34 + -0x20) as *mut i64);
        v32 = *((v34 + -0x18) as *mut u64);
        v24 = (v28 >> 0x39) as u8;
        v28 &= v32;
        v43 = *((v30 + v28) as *mut u64);
        v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
        loop {
          if v27 == 0 {
            if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 == 0 {
              v23 += 8;
              v28 = v28 + v23 & v32;
              v43 = *((v30 + v28) as *mut u64);
              v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
              continue;
            }
            v23 = *((v34 + -8) as *mut i64);
// label_105081c64:
            if v23 == 0 {
              v24 = *(&mut v35[1] as *mut u8);
              if v24 != 2 { // branch-flip
                v27 = v24 as u64 ^ (((*v35 * 0x517cc1b727220a95) as u64) >> 0x3b | *v35 * 0x2f9836e4e44152a0);
                if v24 & 1 != 0 {
                  v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                  /* kuna: unstructured goto to label_105081cec */ panic!("kuna: unstructured goto to label_105081cec");
                }
                v27 = (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0) ^ 0x14;
                v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                v27 = *((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
                v32 = *((v35 as i64 + 0x19) as *mut u32) as u64;
              }
              else {
                v27 = *((v35 as i64 + 9) as *mut u64) ^ 0xa230ac173e8d4844;
// label_105081cec:
                v32 = *((v35 as i64 + 0x11) as *mut u64);
              }
              __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1A_E0EB2z_(v21,a0 + 0x1730,(v32 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95,v35);
              if ((v21[8] != 0xff && (v51 != 0)) && ((v52 != 0 && (v23 = v52 * 0x89 + 0x91, v23 != 0)))) {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51 + v52 * -0x88 + -0x88,v23,8);
              }
            }
            /* kuna: unstructured goto to label_105081d7c */ panic!("kuna: unstructured goto to label_105081d7c");
          }
          v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v33 = v28 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v32;
          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a1,v30 + v33 * -0x88 + -0x88) & 1 != 0 {
            v23 = (((v33 * 0x88) as i64) >> 3) * -0xf0f0f0f0f0f0f0f;
            v3 = (v30 + (v23 - 8 & v32)) as *mut u64;
            v43 = *v3;
            v40 = *((v30 + v23) as *mut u64);
            v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
            v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
            v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
            v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
            v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
            v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
            if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
              v29 = 0x80;
            }
            else {
              *((v34 + -0x10) as *mut i64) = *((v34 + -0x10) as *mut i64) + 1;
              v29 = 0xff;
            }
            *((v30 + v23) as *mut u8) = v29;
            *(&mut v3[1] as *mut u8) = v29;
            v23 = *((v34 + -8) as *mut i64) + -1;
            *((v34 + -8) as *mut i64) = v23;
            /* kuna: unstructured goto to label_105081c64 */ panic!("kuna: unstructured goto to label_105081c64");
          }
          v27 = v27 - 1 & v27;
        }
      }
      v27 = v24 as u64 ^ (((*v35 * 0x517cc1b727220a95) as u64) >> 0x3b | *v35 * 0x2f9836e4e44152a0);
      if v24 & 1 != 0 { // branch-flip
        v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v32 = *((v35 as i64 + 0x11) as *mut u64);
      }
      else {
        v27 = (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0) ^ 0x14;
        v27 = *((v35 as i64 + 9) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v27 = *((v35 as i64 + 0x11) as *mut u64) ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
        v32 = *((v35 as i64 + 0x19) as *mut u32) as u64;
      }
      v23 = 0;
      v32 = (v32 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v28 = *((a0 + 0x1738) as *mut u64);
      v30 = *((a0 + 0x1730) as *mut i64);
      v25 = (v32 >> 0x39) as u8;
      v32 &= v28;
      v43 = *((v30 + v32) as *mut u64);
      v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
      loop {
        v27 &= 0x8080808080808080;
        if v27 != 0 {
          if v24 & 1 != 0 { // branch-flip
            loop {
              v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
              v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
              v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
              if ((*((v34 + -0x38) as *mut u8) != 2 && (*v35 == *((v34 + -0x40) as *mut i64) && v24 == *((v34 + -0x38) as *mut u8))) && (*((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64) && *((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64))) {
                /* kuna: unstructured goto to label_105081b30 */ panic!("kuna: unstructured goto to label_105081b30");
              }
              v27 = v27 - 1 & v27;
              if !(v27 != 0) {
                break;
              }
            }
          }
          else {
            loop {
              v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
              v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
              v34 = v30 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x40;
              if ((*((v34 + -0x38) as *mut u8) != 2 && (*v35 == *((v34 + -0x40) as *mut i64) && v24 == *((v34 + -0x38) as *mut u8))) && ((*((v35 as i64 + 9) as *mut i64) == *((v34 + -0x37) as *mut i64) && *((v35 as i64 + 0x11) as *mut i64) == *((v34 + -0x2f) as *mut i64)) && *((v35 as i64 + 0x19) as *mut i32) == *((v34 + -0x27) as *mut i32))) {
                /* kuna: unstructured goto to label_105081b30 */ panic!("kuna: unstructured goto to label_105081b30");
              }
              v27 = v27 - 1 & v27;
              if !(v27 != 0) {
                break;
              }
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v23 += 8;
        v32 = v32 + v23 & v28;
        v43 = *((v30 + v32) as *mut u64);
        v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
      }
// label_105081d7c:
      loop {
        v35 = &mut v35[4];
        if v35 == v2 {
          /* kuna: unstructured goto to label_105081d94 */ panic!("kuna: unstructured goto to label_105081d94");
        }
        if !(*((a0 + 0x1748) as *mut i64) == 0) {
          break;
        }
      }
    }
  }
// label_105081d94:
  v26 = *((a2 as i64 + 0x33b) as *mut u8);
  if (v26 != 2 && (*((a0 + 0x1768) as *mut i64) != 0)) {
    v1 = (a2 as i64 + 0x33c) as *mut u64;
    if v26 & 1 != 0 { // branch-flip
      v27 = *((a2 as i64 + 0x344) as *mut u64) ^ ((*v1 ^ 0x2f9836e4e44152aa) * 0x517cc1b727220a95 >> 0x3b | (*v1 ^ 0x2f9836e4e44152aa) * 0x2f9836e4e44152a0);
    }
    else {
      v27 = *((a2 as i64 + 0x344) as *mut u64) ^ ((*v1 ^ 0xb7e449e1d51a748b) * 0x517cc1b727220a95 >> 0x3b | (*v1 ^ 0xb7e449e1d51a748b) * 0x2f9836e4e44152a0);
      v27 = *((a2 as i64 + 0x34c) as *mut u32) as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0);
    }
    v23 = 0;
    v31 = *((a0 + 0x1758) as *mut u64);
    v30 = *((a0 + 0x1750) as *mut i64);
    v24 = (v27 * 0x517cc1b727220a95 >> 0x39) as u8;
    v32 = *v1;
    v28 = *((a2 as i64 + 0x344) as *mut u64);
    v33 = v27 * 0x517cc1b727220a95 & v31;
    v43 = *((v30 + v33) as *mut u64);
    v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24))))))));
    loop {
      v27 &= 0x8080808080808080;
      if v27 != 0 {
        if v26 & 1 != 0 { // branch-flip
          loop {
            v37 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
            v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
            v34 = v30 + (v33 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v31) * -0x38;
            if (*((v34 + -0x38) as *mut u8) != b'\0' && (v28 == *((v34 + -0x2f) as *mut u64) && v32 == *((v34 + -0x37) as *mut u64))) {
              /* kuna: unstructured goto to label_105081f18 */ panic!("kuna: unstructured goto to label_105081f18");
            }
            v27 = v27 - 1 & v27;
            if !(v27 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v37 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
            v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
            v34 = v30 + (v33 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v31) * -0x38;
            if (*((v34 + -0x38) as *mut u8) & 1 == 0 && ((*v1 == *((v34 + -0x37) as *mut u64) && *((a2 as i64 + 0x344) as *mut i64) == *((v34 + -0x2f) as *mut i64)) && *((a2 as i64 + 0x34c) as *mut i32) == *((v34 + -0x27) as *mut i32))) {
              /* kuna: unstructured goto to label_105081f18 */ panic!("kuna: unstructured goto to label_105081f18");
            }
            v27 = v27 - 1 & v27;
            if !(v27 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v23 += 8;
      v33 = v33 + v23 & v31;
      v43 = *((v30 + v33) as *mut u64);
      v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24))))))));
    }
  }
// label_105082164:
  v36 = core::ptr::null_mut__;
  if *((a2 as i64 + 0x228) as *mut u8) != 0xff {
    v36 = (a2 as i64 + 0x228) as *mut u8;
  }
  v39 = core::ptr::null_mut__;
  if *((a2 as i64 + 0x2a8) as *mut u8) != 0xff {
    v39 = (a2 as i64 + 0x2a8) as *mut u8;
  }
  v26 = *((a1 as i64 + 0x84) as *mut u8);
  v7 = *((a1 as i64 + 0x80) as *mut u32);
  v38 = 1;
// label_105082444:
  if (!v38 || (v36 == core::ptr::null_mut__)) {
    if v39 == core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105082558 */ panic!("kuna: unstructured goto to label_105082558");
    }
    v38 = 0;
    v23 = *((a0 + 0x1788) as *mut i64);
    v20 = v36;
    v19 = v39;
    v39 = core::ptr::null_mut__;
  }
  else {
    v38 = 1;
    v23 = *((a0 + 0x1788) as *mut i64);
    v20 = core::ptr::null_mut__;
    v19 = v36;
  }
  v36 = v20;
  if v23 != 0 {
    v14._8_8_ = 0;
    v14._0_8_ = v21._8_8_;
    v21._0_16_ = v14._0_16_ << 0x40;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v19,v21);
    v23 = 0;
    v32 = *((a0 + 0x1778) as *mut u64);
    v30 = *((a0 + 6000) as *mut i64);
    v24 = SUB161(v21._0_16_,7) >> 1;
    v27 = v21._0_8_;
    loop {
      v27 &= v32;
      v43 = *((v30 + v27) as *mut u64);
      v25 = ((v43 as u64) >> 8) as u8;
      v44 = ((v43 as u64) >> 0x10) as u8;
      v45 = ((v43 as u64) >> 0x18) as u8;
      v46 = ((v43 as u64) >> 0x20) as u8;
      v47 = ((v43 as u64) >> 0x28) as u8;
      v48 = ((v43 as u64) >> 0x30) as u8;
      v49 = ((v43 as u64) >> 0x38) as u8;
      v28 = CONCAT17(-(v49 == v24),CONCAT16(-(v48 == v24),CONCAT15(-(v47 == v24),CONCAT14(-(v46 == v24),CONCAT13(-(v45 == v24),CONCAT12(-(v44 == v24),CONCAT11(-(v25 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
      if v28 != 0 {
        v9 = *v19;
        if v9 != 0x2 { // branch-flip
          loop {
            v33 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
            v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
            v34 = v30 + (v27 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v32) * -0xa0;
            if (v9 == *((v34 + -0xa0) as *mut u8) && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v19[8],v34 + -0x98) & 1 != 0)) {
              /* kuna: unstructured goto to label_105082310 */ panic!("kuna: unstructured goto to label_105082310");
            }
            v28 = v28 - 1 & v28;
            if !(v28 != 0) {
              break;
            }
          }
        }
        else {
          loop {
            v33 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
            v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
            v34 = v30 + (v27 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v32) * -0xa0;
            if ((*((v34 + -0xa0) as *mut u8) == 0x2 && (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v19[8],v34 + -0x98) != 0)) && ((v19[0x78] == *((v34 + -0x28) as *mut u8) && ((*(&mut v19[0x58] as *mut i64) == *((v34 + -0x48) as *mut i64) && (v19[0x60] == *((v34 + -0x40) as *mut u8))))))) {
              if v19[0x60] != b'\0' { // branch-flip
                if *(&mut v19[0x69] as *mut i64) == *((v34 + -0x37) as *mut i64) && *(&mut v19[0x61] as *mut i64) == *((v34 + -0x3f) as *mut i64) {
// label_105082274:
                  if (*(&mut v19[0x50] as *mut i64) == *((v34 + -0x50) as *mut i64) && (v19[1] == *((v34 + -0x9f) as *mut u8))) {
                    /* kuna: unstructured goto to label_105082310 */ panic!("kuna: unstructured goto to label_105082310");
                  }
                }
              }
              else if (*(&mut v19[0x61] as *mut i64) == *((v34 + -0x3f) as *mut i64) && *(&mut v19[0x69] as *mut i64) == *((v34 + -0x37) as *mut i64)) && *(&mut v19[0x71] as *mut i32) == *((v34 + -0x2f) as *mut i32) {
                /* kuna: unstructured goto to label_105082274 */ panic!("kuna: unstructured goto to label_105082274");
              }
            }
            v28 = v28 - 1 & v28;
            if !(v28 != 0) {
              break;
            }
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(v49 == 0xff),CONCAT16(-(v48 == 0xff),CONCAT15(-(v47 == 0xff),CONCAT14(-(v46 == 0xff),CONCAT13(-(v45 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v25 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v23 += 8;
      v27 += v23;
    }
  }
  /* kuna: unstructured goto to label_105082444 */ panic!("kuna: unstructured goto to label_105082444");
// label_105081f18:
  v12._8_8_ = 0;
  v12._0_8_ = v21._8_8_;
  v21._0_16_ = v12._0_16_ << 0x40;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a1,v21);
  v23 = 0;
  v27 = *((a1 as i64 + 0x84) as *mut u8) as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
  v31 = (*((a1 as i64 + 0x80) as *mut u32) as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v30 = *((v34 + -0x20) as *mut i64);
  v33 = *((v34 + -0x18) as *mut u64);
  v24 = (v31 >> 0x39) as u8;
  v31 &= v33;
  v43 = *((v30 + v31) as *mut u64);
  v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
  loop {
    if v27 == 0 {
      if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 == 0 {
        v23 += 8;
        v31 = v31 + v23 & v33;
        v43 = *((v30 + v31) as *mut u64);
        v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
        continue;
      }
      v23 = *((v34 + -8) as *mut i64);
// label_105082078:
      if v23 == 0 {
        if v26 & 1 != 0 { // branch-flip
          v28 ^= (v32 ^ 0x2f9836e4e44152aa) * 0x517cc1b727220a95 >> 0x3b | (v32 ^ 0x2f9836e4e44152aa) * 0x2f9836e4e44152a0;
        }
        else {
          v28 ^= (v32 ^ 0xb7e449e1d51a748b) * 0x517cc1b727220a95 >> 0x3b | (v32 ^ 0xb7e449e1d51a748b) * 0x2f9836e4e44152a0;
          v28 = *((a2 as i64 + 0x34c) as *mut u32) as u64 ^ (v28 * 0x517cc1b727220a95 >> 0x3b | v28 * 0x2f9836e4e44152a0);
        }
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1u_E0EB2t_(v21,a0 + 0x1750,v28 * 0x517cc1b727220a95,a2 as i64 + 0x33b);
        if (((v21[0] != 0x2 && (v50._8_8_ != 0)) && (v51 != 0)) && (v23 = v51 * 0x89 + 0x91, v23 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50._8_8_ + v51 * -0x88 + -0x88,v23,8);
        }
      }
      /* kuna: unstructured goto to label_105082164 */ panic!("kuna: unstructured goto to label_105082164");
    }
    v37 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
    v37 = (v37 & 0xffff0000ffff0000) >> 0x10 | (v37 & 0xffff0000ffff) << 0x10;
    v37 = v31 + ((LZCOUNT(v37 >> 0x20 | v37 << 0x20) as u64) >> 3) & v33;
    if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a1,v30 + v37 * -0x88 + -0x88) & 1 != 0 {
      v23 = (((v37 * 0x88) as i64) >> 3) * -0xf0f0f0f0f0f0f0f;
      v3 = (v30 + (v23 - 8 & v33)) as *mut u64;
      v43 = *v3;
      v40 = *((v30 + v23) as *mut u64);
      v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
      v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
      v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
      v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
      v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
      v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
      if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
        v29 = 0x80;
      }
      else {
        *((v34 + -0x10) as *mut i64) = *((v34 + -0x10) as *mut i64) + 1;
        v29 = 0xff;
      }
      *((v30 + v23) as *mut u8) = v29;
      *(&mut v3[1] as *mut u8) = v29;
      v23 = *((v34 + -8) as *mut i64) + -1;
      *((v34 + -8) as *mut i64) = v23;
      /* kuna: unstructured goto to label_105082078 */ panic!("kuna: unstructured goto to label_105082078");
    }
    v27 = v27 - 1 & v27;
  }
// label_105082558:
  v24 = *((a2 as i64 + 0x10c) as *mut u8);
  if v24 != 2 {
    v23 = *((a0 + 0x17a8) as *mut i64);
    if v23 == 0 {
      return;
    }
    v15._8_8_ = 0;
    v15._0_8_ = v21._8_8_;
    v21._0_16_ = v15._0_16_ << 0x40;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a2 as i64 + 0x88,v21);
    v30 = 0;
    v27 = v24 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
    v8 = *((a2 as i64 + 0x108) as *mut u32);
    v32 = (v8 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
    v28 = *((a0 + 0x1798) as *mut u64);
    v34 = *((a0 + 0x1790) as *mut i64);
    v25 = (v32 >> 0x39) as u8;
    v32 &= v28;
    v43 = *((v34 + v32) as *mut u64);
    v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
    loop {
      v27 &= 0x8080808080808080;
      if v27 != 0 {
        loop {
          v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
          v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
          v4 = v34 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0xa8;
          if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a2 as i64 + 0x88,v4 + -0xa8) & 1 != 0 {
            v16._8_8_ = 0;
            v16._0_8_ = v21._8_8_;
            v21._0_16_ = v16._0_16_ << 0x40;
            __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a1,v21);
            v30 = 0;
            v27 = v26 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
            v33 = (v7 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
            v6 = *((v4 + -0x20) as *mut i64);
            v32 = *((v4 + -0x18) as *mut u64);
            v26 = (v33 >> 0x39) as u8;
            v33 &= v32;
            v43 = *((v6 + v33) as *mut u64);
            v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v43 as u64) >> 8) as u8 == v26),-(v43 as u8 == v26)))))))) & 0x8080808080808080;
            /* kuna: unstructured goto to label_1050826c8 */ panic!("kuna: unstructured goto to label_1050826c8");
          }
          v27 = v27 - 1 & v27;
          if !(v27 != 0) {
            break;
          }
        }
      }
      if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
        return;
      }
      v30 += 8;
      v32 = v32 + v30 & v28;
      v43 = *((v34 + v32) as *mut u64);
      v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v25),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v25),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v25),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v25),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v25),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v25),CONCAT11(-(((v43 as u64) >> 8) as u8 == v25),-(v43 as u8 == v25))))))));
    }
  }
  v23 = 0x17d8;
  /* kuna: unstructured goto to label_10508256c */ panic!("kuna: unstructured goto to label_10508256c");
// label_105082310:
  v13._8_8_ = 0;
  v13._0_8_ = v21._8_8_;
  v21._0_16_ = v13._0_16_ << 0x40;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a1,v21);
  v23 = 0;
  v27 = v26 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
  v28 = (v7 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v30 = *((v34 + -0x20) as *mut i64);
  v32 = *((v34 + -0x18) as *mut u64);
  v24 = (v28 >> 0x39) as u8;
  v28 &= v32;
  v43 = *((v30 + v28) as *mut u64);
  v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
  /* kuna: unstructured goto to label_10508236c */ panic!("kuna: unstructured goto to label_10508236c");
// label_10508236c:
  if v27 == 0 {
    if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
      v23 = *((v34 + -8) as *mut i64);
      /* kuna: unstructured goto to label_1050824b4 */ panic!("kuna: unstructured goto to label_1050824b4");
    }
    v23 += 8;
    v28 = v28 + v23 & v32;
    v43 = *((v30 + v28) as *mut u64);
    v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v24),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v24),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v24),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v24),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v24),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v24),CONCAT11(-(((v43 as u64) >> 8) as u8 == v24),-(v43 as u8 == v24)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_10508236c */ panic!("kuna: unstructured goto to label_10508236c");
  }
  v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
  v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
  v33 = v28 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v32;
  if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a1,v30 + v33 * -0x88 + -0x88) & 1 == 0 {
    v27 = v27 - 1 & v27;
    /* kuna: unstructured goto to label_10508236c */ panic!("kuna: unstructured goto to label_10508236c");
  }
  v23 = (((v33 * 0x88) as i64) >> 3) * -0xf0f0f0f0f0f0f0f;
  v3 = (v30 + (v23 - 8 & v32)) as *mut u64;
  v43 = *v3;
  v40 = *((v30 + v23) as *mut u64);
  v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
  v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
  v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
  v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
  v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
  v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
  if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
    v29 = 0x80;
  }
  else {
    *((v34 + -0x10) as *mut i64) = *((v34 + -0x10) as *mut i64) + 1;
    v29 = 0xff;
  }
  *((v30 + v23) as *mut u8) = v29;
  *(&mut v3[1] as *mut u8) = v29;
  v23 = *((v34 + -8) as *mut i64) + -1;
  *((v34 + -8) as *mut i64) = v23;
// label_1050824b4:
  if v23 == 0 {
    v22[0] = 0;
    __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(v19,v22);
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0EB2I_(v21,a0 + 6000,v22[0],v19);
    if (((v21[0] != 0xff && (v53 != 0)) && (v54 != 0)) && (v23 = v54 * 0x89 + 0x91, v23 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53 + v54 * -0x88 + -0x88,v23,8);
    }
  }
  /* kuna: unstructured goto to label_105082444 */ panic!("kuna: unstructured goto to label_105082444");
// label_1050826c8:
  if v27 == 0 {
    if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
      return;
    }
    v30 += 8;
    v33 = v33 + v30 & v32;
    v43 = *((v6 + v33) as *mut u64);
    v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v43 as u64) >> 8) as u8 == v26),-(v43 as u8 == v26)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1050826c8 */ panic!("kuna: unstructured goto to label_1050826c8");
  }
  v31 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
  v31 = (v31 & 0xffff0000ffff0000) >> 0x10 | (v31 & 0xffff0000ffff) << 0x10;
  v31 = v33 + ((LZCOUNT(v31 >> 0x20 | v31 << 0x20) as u64) >> 3) & v32;
  v5 = v6 + v31 * -0x88;
  if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a1,v5 + -0x88) & 1 == 0 {
    v27 = v27 - 1 & v27;
    /* kuna: unstructured goto to label_1050826c8 */ panic!("kuna: unstructured goto to label_1050826c8");
  }
  v30 = (((v31 * 0x88) as i64) >> 3) * -0xf0f0f0f0f0f0f0f;
  v3 = (v6 + (v30 - 8 & v32)) as *mut u64;
  v43 = *v3;
  v40 = *((v6 + v30) as *mut u64);
  v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
  v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
  v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
  v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
  v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
  v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
  if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
    v29 = 0x80;
  }
  else {
    *((v4 + -0x10) as *mut i64) = *((v4 + -0x10) as *mut i64) + 1;
    v29 = 0xff;
  }
  *((v6 + v30) as *mut u8) = v29;
  *(&mut v3[1] as *mut u8) = v29;
  v30 = *((v4 + -8) as *mut i64) + -1;
  *((v4 + -8) as *mut i64) = v30;
  if *((v5 + -4) as *mut u8) == 0x2 {
    return;
  }
  if v30 != 0 {
    v23 = 0x17e0;
    /* kuna: unstructured goto to label_10508256c */ panic!("kuna: unstructured goto to label_10508256c");
  }
  v17._8_8_ = 0;
  v17._0_8_ = v21._8_8_;
  v21._0_16_ = v17._0_16_ << 0x40;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a2 as i64 + 0x88,v21);
  v30 = 0;
  v27 = v24 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
  v27 = (v8 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v26 = (v27 >> 0x39) as u8;
  loop {
    v27 &= v28;
    v43 = *((v34 + v27) as *mut u64);
    v25 = ((v43 as u64) >> 8) as u8;
    v44 = ((v43 as u64) >> 0x10) as u8;
    v45 = ((v43 as u64) >> 0x18) as u8;
    v46 = ((v43 as u64) >> 0x20) as u8;
    v47 = ((v43 as u64) >> 0x28) as u8;
    v48 = ((v43 as u64) >> 0x30) as u8;
    v49 = ((v43 as u64) >> 0x38) as u8;
    v32 = CONCAT17(-(v49 == v26),CONCAT16(-(v48 == v26),CONCAT15(-(v47 == v26),CONCAT14(-(v46 == v26),CONCAT13(-(v45 == v26),CONCAT12(-(v44 == v26),CONCAT11(-(v25 == v26),-(v43 as u8 == v26)))))))) & 0x8080808080808080;
    while v32 != 0 {
      v33 = (v32 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v32 >> 7 & 0xff00ff00ff00ff) << 8;
      v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
      v33 = v27 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28;
      v4 = v34 + v33 * -0xa8;
      if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a2 as i64 + 0x88,v4 + -0xa8) & 1 != 0 {
        v30 = (((v33 * 0xa8) as i64) >> 3) * -0x30c30c30c30c30c3;
        v3 = (v34 + (v30 - 8 & v28)) as *mut u64;
        v43 = *v3;
        v40 = *((v34 + v30) as *mut u64);
        v27 = CONCAT17(-(((v40 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v40 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v40 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v40 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v40 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v40 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v40 as u64) >> 8) as u8 == 0xff),-(v40 as u8 == 0xff))))))));
        v27 = (v27 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v27 & 0x5555555555555555) << 1;
        v27 = (v27 & 0xcccccccccccccccc) >> 2 | (v27 & 0x3333333333333333) << 2;
        v27 = (v27 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v27 & 0xf0f0f0f0f0f0f0f) << 4;
        v27 = (v27 & 0xff00ff00ff00ff00) >> 8 | (v27 & 0xff00ff00ff00ff) << 8;
        v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v29 = 0x80;
        }
        else {
          *((a0 + 0x17a0) as *mut i64) = *((a0 + 0x17a0) as *mut i64) + 1;
          v29 = 0xff;
        }
        *((v34 + v30) as *mut u8) = v29;
        *(&mut v3[1] as *mut u8) = v29;
        *((a0 + 0x17a8) as *mut i64) = v23 + -1;
        if *((v4 + -0x24) as *mut u8) != 0x2 {
          v21._0_16_ = *((v4 + -0x20) as *mut [u8; 16]);
          v50._0_16_ = *((v4 + -0x10) as *mut [u8; 16]);
          if v21._0_8_ != 0 {
            __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNtCsd3o7nXBhynO_6thread20HistoryActorLocationEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1x_(v21);
          }
        }
        /* kuna: unstructured goto to label_105082984 */ panic!("kuna: unstructured goto to label_105082984");
      }
      v32 = v32 - 1 & v32;
    }
    if NEON_umaxv(CONCAT17(-(v49 == 0xff),CONCAT16(-(v48 == 0xff),CONCAT15(-(v47 == 0xff),CONCAT14(-(v46 == 0xff),CONCAT13(-(v45 == 0xff),CONCAT12(-(v44 == 0xff),CONCAT11(-(v25 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 != 0 {
      break;
    }
    v30 += 8;
    v27 += v30;
  }
// label_105082984:
  if *((a0 + 0x16c8) as *mut i64) == 0 {
    v23 = 0x17e8;
    /* kuna: unstructured goto to label_10508256c */ panic!("kuna: unstructured goto to label_10508256c");
  }
  v18._8_8_ = 0;
  v18._0_8_ = v21._8_8_;
  v21._0_16_ = v18._0_16_ << 0x40;
  __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECsd3o7nXBhynO_6thread(a2 as i64 + 0x88,v21);
  v30 = 0;
  v27 = v24 as u64 ^ ((v21._0_8_ as u64) >> 0x3b | v21._0_8_ << 5);
  v32 = (v8 as u64 ^ (v27 * 0x517cc1b727220a95 >> 0x3b | v27 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v28 = *((a0 + 0x16b8) as *mut u64);
  v34 = *((a0 + 0x16b0) as *mut i64);
  v26 = (v32 >> 0x39) as u8;
  v23 = 0x17e8;
  v32 &= v28;
  v43 = *((v34 + v32) as *mut u64);
  v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v43 as u64) >> 8) as u8 == v26),-(v43 as u8 == v26)))))))) & 0x8080808080808080;
// label_1050829f0:
  if v27 != 0 {
    v33 = (v27 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v27 >> 7 & 0xff00ff00ff00ff) << 8;
    v33 = (v33 & 0xffff0000ffff0000) >> 0x10 | (v33 & 0xffff0000ffff) << 0x10;
    if __RNvXCs3fRkGY2FHAU_9hashbrownNtNtCsd3o7nXBhynO_6thread14item_projector7ItemKeyINtB2_10EquivalentBq_E10equivalentBu_(a2 as i64 + 0x88,v34 + (v32 + ((LZCOUNT(v33 >> 0x20 | v33 << 0x20) as u64) >> 3) & v28) * -0x3d8 + -0x3d8) & 1 != 0 {
      return;
    }
    v27 = v27 - 1 & v27;
    /* kuna: unstructured goto to label_1050829f0 */ panic!("kuna: unstructured goto to label_1050829f0");
  }
  if NEON_umaxv(CONCAT17(-(((v43 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v43 as u64) >> 8) as u8 == 0xff),-(v43 as u8 == 0xff)))))))),1) & 1 == 0 {
    v30 += 8;
    v32 = v32 + v30 & v28;
    v43 = *((v34 + v32) as *mut u64);
    v27 = CONCAT17(-(((v43 as u64) >> 0x38) as u8 == v26),CONCAT16(-(((v43 as u64) >> 0x30) as u8 == v26),CONCAT15(-(((v43 as u64) >> 0x28) as u8 == v26),CONCAT14(-(((v43 as u64) >> 0x20) as u8 == v26),CONCAT13(-(((v43 as u64) >> 0x18) as u8 == v26),CONCAT12(-(((v43 as u64) >> 0x10) as u8 == v26),CONCAT11(-(((v43 as u64) >> 8) as u8 == v26),-(v43 as u8 == v26)))))))) & 0x8080808080808080;
    /* kuna: unstructured goto to label_1050829f0 */ panic!("kuna: unstructured goto to label_1050829f0");
  }
// label_10508256c:
  *((a0 + v23) as *mut i64) = *((a0 + v23) as *mut i64) + -1;
  return;
}