// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git_attributes::AttributeIndex>::conversion
// Address: 0x105e2b7d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14AttributeIndex10conversion(mut a0: *mut ()) -> u64 // early-return
{
  let mut v1: i64; // x8
  let mut v2: u64; // x27
  let mut v3: u64; // tmp
  let mut v4: *mut (); // stack - 0xa0 | x22
  let mut v5: i64; // stack - 0x90 | stack - 0xa8 | x19 | x8
  let mut v6: *mut (); // stack - 0xa0 | x22
  let mut v7: [*mut (); 2]; // stack - 0x88
  let mut v8: u64; // x0 | x28
  let mut v9: *mut (); // x1
  let mut v10: u8; // b8 | d8 | h8 | s8 | w8
  let mut v11: *mut *mut (); // x8
  let mut v12: i64; // x24
  let mut v13: u64; // x25
  let mut v14: i64; // x26
  let mut v15: u64; // d9 | x0 | x20
  let mut v16: u64; // stack - 0x98 | x21
  let mut v17: i64; // stack - 0x90 | x19 | x8
  let mut v18: u8; // stack - 0x78 | w8
  
  __RNvMs2_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14AttributeIndex10attributes(&mut v5);
  if (v5 != -1 && (*((a0 as i64 + 0x370) as *mut i64) != 0)) {
    v8 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb(a0 as i64 + 0x378,&mut v5);
    v4 = v6;
    v12 = 0;
    v13 = *((a0 as i64 + 0x360) as *mut u64);
    v14 = *((a0 as i64 + 0x358) as *mut i64);
    v10 = (v8 >> 0x39) as u8;
    v8 &= v13;
    v15 = *((v14 + v8) as *mut u64);
    v2 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v15 as u64) >> 8) as u8 == v10),-(v15 as u8 == v10)))))))) & 0x8080808080808080;
// label_105e2b85c:
    if v2 == 0 {
      if NEON_umaxv(CONCAT17(-(((v15 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v15 as u64) >> 8) as u8 == 0xff),-(v15 as u8 == 0xff)))))))),1) & 1 != 0 {
        /* kuna: unstructured goto to label_105e2b8e0 */ panic!("kuna: unstructured goto to label_105e2b8e0");
      }
      v12 += 8;
      v8 = v8 + v12 & v13;
      v15 = *((v14 + v8) as *mut u64);
      v2 = CONCAT17(-(((v15 as u64) >> 0x38) as u8 == v10),CONCAT16(-(((v15 as u64) >> 0x30) as u8 == v10),CONCAT15(-(((v15 as u64) >> 0x28) as u8 == v10),CONCAT14(-(((v15 as u64) >> 0x20) as u8 == v10),CONCAT13(-(((v15 as u64) >> 0x18) as u8 == v10),CONCAT12(-(((v15 as u64) >> 0x10) as u8 == v10),CONCAT11(-(((v15 as u64) >> 8) as u8 == v10),-(v15 as u8 == v10)))))))) & 0x8080808080808080;
      /* kuna: unstructured goto to label_105e2b85c */ panic!("kuna: unstructured goto to label_105e2b85c");
    }
    v3 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v1 = v14 + (v8 + ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) & v13) * -0x18;
    if (v16 != *((v1 + -8) as *mut u64) || (v9 = *((v1 + -0x10) as *mut *mut ()), memcmp(v4,v9,v16) != 0)) {
      v2 = v2 - 1 & v2;
      /* kuna: unstructured goto to label_105e2b85c */ panic!("kuna: unstructured goto to label_105e2b85c");
    }
  }
  else {
// label_105e2b8e0:
    if (v17 == -1 && (v18 & 1 == 0)) {
      v15 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14PathAttributes15conversion_mode(&mut v5,*((a0 as i64 + 0x38a) as *mut u8),*((a0 as i64 + 0x389) as *mut u8));
      if 0xfffffffffffffffd < ((v5 - 1) as u64) {
        return v15;
      }
      v11 = &mut v6;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v5,1); // return-dupe
      return v15;
    }
  }
  if v5 != -1 && v5 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
  }
  v5 = v17;
  if 0xfffffffffffffffe <= ((v5 - 1) as u64) {
    return 0xff;
  }
  v15 = 0xff;
  v11 = v7;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v5,1);
  return v15;
}
