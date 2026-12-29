// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::MountRequestGuard>::is_current
// Address: 0x102f2f890; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs5_Cs22YO9kUvf1T_14worktree_mountNtB5_17MountRequestGuard10is_current(mut a0: *mut ()) -> bool
{
  let mut v1: *mut i64; // x23
  let mut v2: i64; // x27
  let mut v3: i64; // stack - 0x88 | x14
  let mut v4: i64; // stack - 0xa0 | x12 | x23
  let mut v5: u64; // stack - 0x98 | x15 | x28
  let mut v6: u64; // x26
  let mut v7: i64; // x28
  let mut v8: u8; // w20
  let mut v9: *mut (); // x0 | x19
  let mut v10: bool; // tmpzr | w0 | zr
  let mut v11: i32; // w0
  let mut v12: u64; // stack - 0x98 | stack - 0xa8 | x1 | x3 | x8
  let mut v13: u8; // b8 | d8 | h8 | s8 | w8
  let mut v14: i64; // x25 | x8
  let mut v15: i64; // stack - 0x90 | x1 | x10
  let mut v16: i64; // stack - 0x80 | x16
  let mut v17: i64; // x21
  let mut v18: u64; // x22
  let mut v19: u64; // x23 | x27
  let mut v20: u64; // x24
  let mut v21: i64; // stack - 0x78 | x10 | x27
  let mut v22: u64; // d9
  
  v9 = a0;
  v17 = *((a0 as i64 + 200) as *mut i64);
  v18 = *((v17 + 0x10) as *mut u64);
  if 0x7fffffffffffffff <= v18 {
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10967fb80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v21 = *((a0 as i64 + 0x1b0) as *mut i64);
  *((v17 + 0x10) as *mut u64) = v18 + 1;
  if *((v17 + 0x30) as *mut i64) != 0 {
    v1 = (a0 as i64 + 0x139) as *mut i64;
    a0 = __RINvYINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherENtB6_11BuildHasher8hash_oneRNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyEB1R_(v17 + 0x38,a0 as i64 + 0x130) as u64;
    v14 = *((v17 + 0x18) as *mut i64);
    v5 = *((v17 + 0x20) as *mut u64);
    v13 = ((a0 as u64) >> 0x39) as u8;
    v3 = *((v9 as i64 + 0x150) as *mut i64);
    v6 = *((v9 as i64 + 0x158) as *mut u64);
    v16 = *((v9 as i64 + 0x130) as *mut i64);
    v8 = *((v9 as i64 + 0x138) as *mut u8);
    if v8 & 1 != 0 { // branch-flip
      v15 = 0;
      v4 = *v1;
      v7 = *((v9 as i64 + 0x141) as *mut i64);
      v20 = a0 as u64 & v5;
      v22 = *((v14 + v20) as *mut u64);
      v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      loop {
        v12 &= 0x8080808080808080;
        if v12 != 0 {
          loop {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v5;
            v2 = v14 + v19 * -0x90;
            if ((v3 == *((v2 + -0x70) as *mut i64) && v6 == *((v2 + -0x68) as *mut u64) || ((v6 == *((v2 + -0x68) as *mut u64) && (v11 = memcmp((v3 + 0x10) as *mut (),(*((v2 + -0x70) as *mut i64) + 0x10) as *mut (),v6), v11 == 0)))) && ((v16 == *((v2 + -0x90) as *mut i64) && ((*((v2 + -0x88) as *mut u8) == v8 && (v7 == *((v2 + -0x7f) as *mut i64) && v4 == *((v2 + -0x87) as *mut i64))))))) {
              /* kuna: unstructured goto to label_102f2fb2c */ panic!("kuna: unstructured goto to label_102f2fb2c");
            }
            v12 = v12 - 1 & v12;
            if !(v12 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v22 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v22 as u64) >> 8) as u8 == 0xff),-(v22 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *((v14 + v20) as *mut u64);
        v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      }
    }
    else {
      v15 = 0;
      v20 = a0 as u64 & v5;
      v22 = *((v14 + v20) as *mut u64);
      v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      loop {
        v12 &= 0x8080808080808080;
        if v12 != 0 {
          loop {
            v19 = (v12 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v12 >> 7 & 0xff00ff00ff00ff) << 8;
            v19 = (v19 & 0xffff0000ffff0000) >> 0x10 | (v19 & 0xffff0000ffff) << 0x10;
            v19 = v20 + ((LZCOUNT(v19 >> 0x20 | v19 << 0x20) as u64) >> 3) & v5;
            v4 = v14 + v19 * -0x90;
            if (((v3 == *((v4 + -0x70) as *mut i64) && v6 == *((v4 + -0x68) as *mut u64) || ((v6 == *((v4 + -0x68) as *mut u64) && (v11 = memcmp((v3 + 0x10) as *mut (),(*((v4 + -0x70) as *mut i64) + 0x10) as *mut (),v6), v11 == 0)))) && (v16 == *((v4 + -0x90) as *mut i64))) && ((*((v4 + -0x88) as *mut u8) == v8 && ((*((v9 as i64 + 0x139) as *mut i64) == *((v4 + -0x87) as *mut i64) && *((v9 as i64 + 0x141) as *mut i64) == *((v4 + -0x7f) as *mut i64)) && *((v9 as i64 + 0x149) as *mut i32) == *((v4 + -0x77) as *mut i32))))) {
              /* kuna: unstructured goto to label_102f2fb2c */ panic!("kuna: unstructured goto to label_102f2fb2c");
            }
            v12 = v12 - 1 & v12;
            if !(v12 != 0) {
              break;
            }
          }
        }
        if NEON_umaxv(CONCAT17(-(((v22 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v22 as u64) >> 8) as u8 == 0xff),-(v22 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v15 += 8;
        v20 = v20 + v15 & v5;
        v22 = *((v14 + v20) as *mut u64);
        v12 = CONCAT17(-(((v22 as u64) >> 0x38) as u8 == v13),CONCAT16(-(((v22 as u64) >> 0x30) as u8 == v13),CONCAT15(-(((v22 as u64) >> 0x28) as u8 == v13),CONCAT14(-(((v22 as u64) >> 0x20) as u8 == v13),CONCAT13(-(((v22 as u64) >> 0x18) as u8 == v13),CONCAT12(-(((v22 as u64) >> 0x10) as u8 == v13),CONCAT11(-(((v22 as u64) >> 8) as u8 == v13),-(v22 as u8 == v13))))))));
      }
    }
  }
// label_102f2fbfc:
  v10 = 0;
// label_102f2fc00:
  *((v17 + 0x10) as *mut u64) = v18;
  return v10;
// label_102f2fb2c:
  v14 += v19 * -0x90;
  if (*((v14 + -0x10) as *mut i64) == v21 && ((*((v14 + -0x60) as *mut i64) == *((v9 as i64 + 0x160) as *mut i64) && (*((v14 + -0x58) as *mut u8) == *((v9 as i64 + 0x168) as *mut u8))))) {
    if *((v14 + -0x58) as *mut u8) != b'\0' { // branch-flip
      if *((v14 + -0x4f) as *mut i64) == *((v9 as i64 + 0x171) as *mut i64) && *((v14 + -0x57) as *mut i64) == *((v9 as i64 + 0x169) as *mut i64) {
// label_102f2fbac:
        if ((*((v14 + -0x18) as *mut i64) == *((v9 as i64 + 0x1a8) as *mut i64) && *((v14 + -0x20) as *mut i64) == *((v9 as i64 + 0x1a0) as *mut i64) && (*((v14 + -0x40) as *mut i64) == *((v9 as i64 + 0x180) as *mut i64))) && (*((v14 + -0x38) as *mut u8) == *((v9 as i64 + 0x188) as *mut u8))) {
          if *((v14 + -0x38) as *mut u8) != b'\0' { // branch-flip
            v10 = *((v14 + -0x37) as *mut i64) == *((v9 as i64 + 0x189) as *mut i64) && *((v14 + -0x2f) as *mut i64) == *((v9 as i64 + 0x191) as *mut i64);
          }
          else {
            v10 = 0;
            if *((v14 + -0x37) as *mut i64) == *((v9 as i64 + 0x189) as *mut i64) && *((v14 + -0x2f) as *mut i64) == *((v9 as i64 + 0x191) as *mut i64) {
              v10 = *((v14 + -0x27) as *mut i32) == *((v9 as i64 + 0x199) as *mut i32);
            }
          }
          /* kuna: unstructured goto to label_102f2fc00 */ panic!("kuna: unstructured goto to label_102f2fc00");
        }
      }
    }
    else if (*((v14 + -0x57) as *mut i64) == *((v9 as i64 + 0x169) as *mut i64) && *((v14 + -0x4f) as *mut i64) == *((v9 as i64 + 0x171) as *mut i64)) && *((v14 + -0x47) as *mut i32) == *((v9 as i64 + 0x179) as *mut i32) {
      /* kuna: unstructured goto to label_102f2fbac */ panic!("kuna: unstructured goto to label_102f2fbac");
    }
  }
  /* kuna: unstructured goto to label_102f2fbfc */ panic!("kuna: unstructured goto to label_102f2fbfc");
}
