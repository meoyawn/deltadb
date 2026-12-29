// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::bm25::Bm25Search>::new
// Address: 0x1038c5724; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search3new(mut a0: u64, mut a1: i64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: u64; // tmp
  let mut v2: i32; // tmp
  let mut v3: u64; // stack - 0xd8 | x22
  let mut v4: [u8; 16]; // q0 | ram 0x1097097e8 | stack - 0xe0 | x22 | x24 | x25 | x9
  let mut v5: u64; // stack - 0xd0 | stack - 0xf8 | x11
  let mut v6: *mut u8; // stack - 0xa8 | x8
  let mut v7: *mut i64; // x0 | x24
  let mut v8: *mut i64; // x25
  let mut v9: *mut i64; // x25
  let mut v10: u64; // x27
  let mut v11: i64; // d0 | stack - 0xc8 | x1 | x23
  let mut v12: i64; // d0
  let mut v13: [u8; 16]; // x1:x0
  let mut v14: i64; // stack - 0xd8 | stack - 0xe0 | stack - 0xf0 | x10
  let mut v15: i64; // stack - 0xe8 | x8
  let mut v16: [u8; 16]; // q1 | ram 0x1097097f8 | stack - 0xc8 | stack - 0xd0 | stack - 0xf8 | x11 | x23 | x8
  let mut v17: i64; // stack - 0xc0 | x0 | x8
  let mut v18: i64; // stack - 0xb8 | x1 | x9
  let mut v19: u64; // stack - 0xa0
  let mut v20: i64; // stack - 0x88 | stack - 0x98 | x1 | x23
  let mut v21: i64; // stack - 0x80 | stack - 0x90 | x0 | x22
  let mut v22: i64; // stack - 0x88 | stack - 0x98 | x1 | x23
  let mut v23: i64; // stack - 0x80 | stack - 0x90 | x0 | x22
  let mut v24: i64; // stack - 0x78 | x8
  let mut v25: u64; // stack - 0x70
  let mut v26: u16; // stack - 0x68
  
  v13 = (*dat_1099fcff8)();
  v20 = SUB168(v13,8);
  v7 = SUB168(v13,0);
  if *(&mut v7[2] as *mut u8) != 0x1 { // branch-flip
    v13 = __RNvNtNtCs82bWklYMk3w_3std3sys6random19hashmap_random_keys();
    v18 = SUB168(v13,8);
    v17 = SUB168(v13,0);
    v7[1] = v18;
    *(&mut v7[2] as *mut u8) = 1;
  }
  else {
    v17 = *v7;
    v18 = v7[1];
  }
  *v7 = v17 + 1;
  v4._0_16_ = dat_1097097e8;
  v16._0_16_ = dat_1097097f8;
  v24 = a1 + v20;
  v25 = 0;
  v26 = 1;
  v6 = v4;
  v19 = 0;
  v21 = a1;
  v22 = v20;
  v23 = a1;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6filter6FilterINtNtB1W_3map3MapIB1S_INtNtNtB20_3str4iter5SplitNCNvNtCs5yj3heXl1W2_12delta_common4bm255words0ENCB3z_s_0ENvMs3_NtB6_3stre12to_lowercaseENCNvB3B_13unique_tokens0EE9from_iterB3D_(&mut v5,&mut v6);
  v3 = v4._8_8_;
  if v4._8_8_ != 0 {
    if v16._8_8_ != 0 {
      v8 = (v4._0_8_ + 8) as *mut i64;
      v11 = *(v4._0_8_ as *mut i64);
      v10 = CONCAT17(-(0 <= v11),CONCAT16(-(b'\0' <= (((v11 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v11 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v11 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v11 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v11 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v11 as u64) >> 8) as u8)),-(b'\0' <= (v11 as u8))))))))) & 0x8080808080808080;
      v7 = v4._0_8_ as *mut i64;
      v11 = v16._8_8_;
      loop {
        while v10 == 0 {
          v9 = &mut v8[1];
          v12 = *v8;
          v7 = &mut v7[-0x18];
          v10 = CONCAT17(-(0 <= v12),CONCAT16(-(b'\0' <= (((v12 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v12 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v12 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v12 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v12 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v12 as u64) >> 8) as u8)),-(b'\0' <= (v12 as u8))))))))) & 0x8080808080808080;
          v8 = v9;
        }
        v1 = (v10 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v10 >> 7 & 0xff00ff00ff00ff) << 8;
        v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
        v2 = ((LZCOUNT(v1 >> 0x20 | v1 << 0x20) as u64) >> 3) as i32;
        if v7[-v2 as i64 * 3 + -3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7[-v2 as i64 * 3 + -2],v7[-v2 as i64 * 3 + -3],1);
        }
        v10 = v10 - 1 & v10;
        v11 -= 1;
        if !(v11 != 0) {
          break;
        }
      }
    }
    v11 = v3 * 0x19 + 0x21;
    if v11 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._0_8_ + v3 * -0x18 + -0x18,v11,8);
    }
  }
  v16._8_8_ = v14 + v15 * 0x18;
  v16._0_8_ = v5;
  __RINvXs1c_NtNtNtCs82bWklYMk3w_3std11collections4hash3mapINtB7_7HashMapNtNtCshxvaOLs88l5_5alloc6string6StringfEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTB15_fEE9from_iterINtNtNtB1Q_8adapters3map3MapINtNtNtB19_3vec9into_iter8IntoIterB15_ENCNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4d_10Bm25Search3new0EEB4f_(&mut v6,v4);
  __RNvMs_NtCs5yj3heXl1W2_12delta_common4bm25NtB4_10Bm25Search16from_query_terms(a0,&mut v6,a3,a4);
  return;
}
